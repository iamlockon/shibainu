use crate::config::{Config, ProviderType};
use crate::providers::{AnthropicProvider, Message, Mood, OpenAIProvider, ProviderClient, Role};
use crate::stream_processor::process_stream;
use crate::tui::provider_menu::ProviderMenuState;
use crate::tui::{draw, DrawState};
use anyhow::Result;
use crossterm::event::{Event, EventStream, KeyCode, KeyEvent, KeyModifiers};
use futures::StreamExt;
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io::Stdout;
use tokio::time::{interval, Duration};

pub struct AppState {
    pub messages: Vec<Message>,
    pub streaming_token: String,
    pub chat_scrollback: u16,
    pub mood: Mood,
    pub input: String,
    pub cursor: usize,
    pub is_streaming: bool,
    pub show_provider_menu: bool,
    pub provider_menu: ProviderMenuState,
    pub provider: ProviderClient,
}

impl AppState {
    pub fn new(config: &Config) -> Result<Self> {
        let provider = build_provider(config)?;
        Ok(Self {
            messages: Vec::new(),
            streaming_token: String::new(),
            chat_scrollback: 0,
            mood: Mood::Idle,
            input: String::new(),
            cursor: 0,
            is_streaming: false,
            show_provider_menu: false,
            provider_menu: ProviderMenuState::default(),
            provider,
        })
    }
}

fn build_provider(config: &Config) -> Result<ProviderClient> {
    match config.default.provider {
        ProviderType::Anthropic => {
            let key = config
                .anthropic_api_key()
                .ok_or_else(|| anyhow::anyhow!("ANTHROPIC_API_KEY not set"))?;
            Ok(ProviderClient::Anthropic(AnthropicProvider::new(
                key,
                config.default.model.clone(),
            )))
        }
        ProviderType::OpenAI => {
            let key = config
                .openai_api_key()
                .ok_or_else(|| anyhow::anyhow!("OPENAI_API_KEY not set"))?;
            Ok(ProviderClient::OpenAI(OpenAIProvider::new(
                key,
                config.default.model.clone(),
            )))
        }
    }
}

fn apply_provider_selection(state: &mut AppState, config: &mut Config) -> Result<()> {
    let provider_name = state.provider_menu.current_provider();
    let model = state.provider_menu.current_model().to_string();

    config.default.model = model.clone();
    config.default.provider = match provider_name {
        "openai" => ProviderType::OpenAI,
        _ => ProviderType::Anthropic,
    };

    state.provider = build_provider(config)?;
    state.messages.clear();
    state.streaming_token.clear();
    state.chat_scrollback = 0;
    state.mood = Mood::Idle;
    state.is_streaming = false;
    state.input.clear();
    state.cursor = 0;
    state.show_provider_menu = false;

    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
enum SubmitAction {
    Exit,
    OpenProviderMenu,
    Send(String),
}

fn should_exit(key: KeyEvent) -> bool {
    matches!(key, KeyEvent { code: KeyCode::Char('c'), modifiers, .. } if modifiers.contains(KeyModifiers::CONTROL))
}

fn submit_action(input: &str, is_streaming: bool) -> Option<SubmitAction> {
    if is_streaming {
        return None;
    }

    let text = input.trim();
    if text.is_empty() {
        return None;
    }

    match text {
        "/exit" => Some(SubmitAction::Exit),
        "/provider" => Some(SubmitAction::OpenProviderMenu),
        _ => Some(SubmitAction::Send(text.to_string())),
    }
}

pub async fn run(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    mut config: Config,
) -> Result<()> {
    let mut state = match AppState::new(&config) {
        Ok(state) => state,
        Err(_) => AppState {
            messages: Vec::new(),
            streaming_token: String::new(),
            chat_scrollback: 0,
            mood: Mood::Idle,
            input: String::new(),
            cursor: 0,
            is_streaming: false,
            show_provider_menu: true,
            provider_menu: ProviderMenuState::default(),
            provider: ProviderClient::Anthropic(AnthropicProvider::new(
                String::new(),
                config.default.model.clone(),
            )),
        },
    };

    let mut tick = interval(Duration::from_millis(100));
    let mut event_stream = EventStream::new();
    let mut animation_tick = 0u64;
    let (tx, mut rx) = tokio::sync::mpsc::channel::<Option<String>>(64);

    loop {
        let draw_state = DrawState {
            messages: &state.messages,
            streaming_token: &state.streaming_token,
            chat_scrollback: state.chat_scrollback,
            mood: &state.mood,
            animation_tick,
            input: &state.input,
            cursor: state.cursor,
            provider_name: state.provider.name(),
            model_name: state.provider.current_model(),
            show_provider_menu: state.show_provider_menu,
            provider_menu: &state.provider_menu,
        };
        terminal.draw(|f| draw(f, &draw_state))?;

        tokio::select! {
            _ = tick.tick() => {
                animation_tick = animation_tick.wrapping_add(1);
            }
            token = rx.recv() => {
                match token {
                    Some(Some(token)) => {
                        state.streaming_token.push_str(&token);
                        state.mood = Mood::Responding;
                    }
                    Some(None) => {
                        if !state.streaming_token.is_empty() {
                            state.messages.push(Message {
                                role: Role::Assistant,
                                content: state.streaming_token.clone(),
                            });
                            state.streaming_token.clear();
                        }
                        state.mood = Mood::Smug;
                        state.is_streaming = false;
                    }
                    None => {}
                }
            }
            event = event_stream.next() => {
                let Some(Ok(Event::Key(key))) = event else {
                    continue;
                };

                if state.show_provider_menu {
                    match key.code {
                        KeyCode::Esc => state.show_provider_menu = false,
                        KeyCode::Up => state.provider_menu.prev_provider(),
                        KeyCode::Down => state.provider_menu.next_provider(),
                        KeyCode::Left => state.provider_menu.prev_model(),
                        KeyCode::Right => state.provider_menu.next_model(),
                        KeyCode::Enter => {
                            apply_provider_selection(&mut state, &mut config)?;
                            let _ = config.save();
                        }
                        _ => {}
                    }
                    continue;
                }

                if should_exit(key) {
                    return Ok(());
                }

                match key.code {
                    KeyCode::Up => {
                        state.chat_scrollback = state.chat_scrollback.saturating_add(1);
                    }
                    KeyCode::Down => {
                        state.chat_scrollback = state.chat_scrollback.saturating_sub(1);
                    }
                    KeyCode::PageUp => {
                        state.chat_scrollback = state.chat_scrollback.saturating_add(8);
                    }
                    KeyCode::PageDown => {
                        state.chat_scrollback = state.chat_scrollback.saturating_sub(8);
                    }
                    KeyCode::End => {
                        state.chat_scrollback = 0;
                    }
                    KeyCode::Char(c) if key.modifiers == KeyModifiers::NONE || key.modifiers == KeyModifiers::SHIFT => {
                        crate::tui::input::handle_char(&mut state.input, &mut state.cursor, c);
                    }
                    KeyCode::Backspace => {
                        crate::tui::input::handle_backspace(&mut state.input, &mut state.cursor);
                    }
                    KeyCode::Left => {
                        crate::tui::input::handle_left(&state.input, &mut state.cursor);
                    }
                    KeyCode::Right => {
                        crate::tui::input::handle_right(&state.input, &mut state.cursor);
                    }
                    KeyCode::Enter => {
                        match submit_action(&state.input, state.is_streaming) {
                            Some(SubmitAction::Exit) => {
                                return Ok(());
                            }
                            Some(SubmitAction::OpenProviderMenu) => {
                                state.show_provider_menu = true;
                                state.input.clear();
                                state.cursor = 0;
                                continue;
                            }
                            Some(SubmitAction::Send(text)) => {
                                state.messages.push(Message {
                                    role: Role::User,
                                    content: text,
                                });
                                state.chat_scrollback = 0;
                                state.input.clear();
                                state.cursor = 0;
                                state.mood = Mood::Thinking;
                                state.is_streaming = true;
                            }
                            None => continue,
                        }

                        let messages = state.messages.clone();
                        let tx2 = tx.clone();
                        let api_key = match &state.provider {
                            ProviderClient::Anthropic(provider) => provider.api_key.clone(),
                            ProviderClient::OpenAI(provider) => provider.api_key.clone(),
                        };
                        let model = state.provider.current_model().to_string();
                        let provider_kind = state.provider.name().to_string();

                        tokio::spawn(async move {
                            let provider = match provider_kind.as_str() {
                                "openai" => ProviderClient::OpenAI(OpenAIProvider::new(api_key, model)),
                                _ => ProviderClient::Anthropic(AnthropicProvider::new(api_key, model)),
                            };

                            match provider.stream(&messages).await {
                                Ok(stream) => {
                                    let processed = process_stream(stream).await;
                                    futures::pin_mut!(processed);
                                    while let Some(result) = processed.next().await {
                                        let token = result.unwrap_or_else(|err| format!("[err: {}]", err));
                                        if tx2.send(Some(token)).await.is_err() {
                                            return;
                                        }
                                    }
                                    let _ = tx2.send(None).await;
                                }
                                Err(err) => {
                                    let _ = tx2
                                        .send(Some(format!("such error. very {}. wow.", err)))
                                        .await;
                                    let _ = tx2.send(None).await;
                                }
                            }
                        });
                    }
                    _ => {}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_provider_selection_switches_provider_and_resets_state() {
        let mut config = Config::default();
        config.anthropic.api_key = Some("anthropic-key".into());
        config.openai.api_key = Some("openai-key".into());

        let mut state = AppState {
            messages: vec![Message {
                role: Role::User,
                content: "hello".into(),
            }],
            streaming_token: "partial".into(),
            chat_scrollback: 9,
            mood: Mood::Thinking,
            input: "ignored".into(),
            cursor: 7,
            is_streaming: true,
            show_provider_menu: true,
            provider_menu: ProviderMenuState {
                selected_provider: 1,
                selected_model: 2,
                providers: ProviderMenuState::default().providers,
            },
            provider: ProviderClient::Anthropic(AnthropicProvider::new(
                "anthropic-key".into(),
                "claude-sonnet-4-6".into(),
            )),
        };

        apply_provider_selection(&mut state, &mut config).unwrap();

        assert_eq!(config.default.provider, ProviderType::OpenAI);
        assert_eq!(config.default.model, "gpt-4-turbo");
        assert_eq!(state.provider.name(), "openai");
        assert_eq!(state.provider.current_model(), "gpt-4-turbo");
        assert!(state.messages.is_empty());
        assert!(state.streaming_token.is_empty());
        assert_eq!(state.chat_scrollback, 0);
        assert_eq!(state.mood, Mood::Idle);
        assert!(!state.show_provider_menu);
    }

    #[test]
    fn ctrl_c_exits() {
        let key = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert!(should_exit(key));
    }

    #[test]
    fn slash_exit_submits_exit_action() {
        assert_eq!(submit_action("/exit", false), Some(SubmitAction::Exit));
    }

    #[test]
    fn q_is_regular_input_not_exit() {
        assert_eq!(submit_action("q", false), Some(SubmitAction::Send("q".into())));
    }
}
