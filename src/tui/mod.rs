pub mod chat;
pub mod input;
pub mod provider_menu;
pub mod shiba_art;
pub mod status_bar;

use crate::providers::Mood;
use provider_menu::ProviderMenuState;
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub struct DrawState<'a> {
    pub messages: &'a [crate::providers::Message],
    pub streaming_token: &'a str,
    pub mood: &'a Mood,
    pub animation_tick: u64,
    pub input: &'a str,
    pub cursor: usize,
    pub provider_name: &'a str,
    pub model_name: &'a str,
    pub show_provider_menu: bool,
    pub provider_menu: &'a ProviderMenuState,
}

pub fn draw(f: &mut Frame, state: &DrawState) {
    let size = f.area();

    // Outer: title bar + body + status bar
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(size);

    // Title bar
    let mood_label = match state.mood {
        Mood::Idle => "such idle",
        Mood::Thinking => "very think",
        Mood::Responding => "much respond",
        Mood::Confused => "such confused",
        Mood::Smug => "wow smug",
    };
    let title = Line::from(vec![
        Span::styled("  SHIBAINU ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        Span::styled("🐕 ", Style::default()),
        Span::styled(format!("[mood: {}]", mood_label), Style::default().fg(Color::DarkGray)),
    ]);
    f.render_widget(Paragraph::new(title), outer[0]);

    // Body: shiba panel (left) + chat+input (right)
    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(22), Constraint::Min(0)])
        .split(outer[1]);

    // Shiba art panel
    let frame = shiba_art::ShibaArt::frame_at(state.mood, state.animation_tick);
    let art = Paragraph::new(frame)
        .block(Block::default().borders(Borders::ALL))
        .style(Style::default().fg(Color::Yellow));
    f.render_widget(art, body[0]);

    // Right: chat (top) + input (bottom)
    let right = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(3)])
        .split(body[1]);

    chat::render(f, right[0], state.messages, state.streaming_token);
    input::render(f, right[1], state.input, state.cursor);
    status_bar::render(f, outer[2], state.provider_name, state.model_name);

    if state.show_provider_menu {
        provider_menu::render(f, state.provider_menu);
    }
}
