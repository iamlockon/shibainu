pub mod chat;
pub mod input;
pub mod provider_menu;
pub mod shiba_art;
pub mod status_bar;

use crate::providers::Mood;
use provider_menu::ProviderMenuState;
use std::cmp::min;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub struct DrawState<'a> {
    pub messages: &'a [crate::providers::Message],
    pub streaming_token: &'a str,
    pub chat_scrollback: u16,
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
    let layout = compute_layout(f.area());

    // Title bar
    let mood_label = match state.mood {
        Mood::Idle => "Idle",
        Mood::Thinking => "Thinking",
        Mood::Responding => "Responding",
        Mood::Confused => "Confused",
        Mood::Smug => "Smug",
    };
    let title = Line::from(vec![
        Span::styled("  SHIBAINU ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        Span::styled("🐕 ", Style::default()),
        Span::styled(format!("[mood: {}]", mood_label), Style::default().fg(Color::DarkGray)),
    ]);
    f.render_widget(Paragraph::new(title), layout.title);

    // Avatar panel
    let frame = shiba_art::ShibaArt::render_frame(
        state.mood,
        state.animation_tick,
        layout.hero.width.saturating_sub(2),
        layout.hero.height.saturating_sub(2),
    );
    let art = Paragraph::new(frame)
        .block(Block::default().borders(Borders::ALL).title(" avatar "))
        .style(Style::default().fg(Color::Yellow));
    f.render_widget(art, layout.hero);

    chat::render(
        f,
        layout.chat,
        state.messages,
        state.streaming_token,
        state.chat_scrollback,
    );

    input::render(f, layout.input, state.input, state.cursor);
    status_bar::render(f, layout.status, state.provider_name, state.model_name);

    if state.show_provider_menu {
        provider_menu::render(f, state.provider_menu);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::layout::Rect;

    #[test]
    fn layout_reserves_upper_hero_stage() {
        let layout = compute_layout(Rect::new(0, 0, 100, 30));

        assert!(layout.hero.height >= 20);
        assert!(layout.hero.width < layout.chat.width);
        assert!(layout.hero.y < layout.chat.y);
        assert_eq!(layout.hero.x, layout.chat.x);
        assert_eq!(layout.title.height, 1);
        assert_eq!(layout.status.height, 1);
    }

    #[test]
    fn layout_preserves_chat_on_short_terminal() {
        let layout = compute_layout(Rect::new(0, 0, 80, 8));

        assert!(layout.chat.height >= 1);
        assert!(layout.input.height >= 1);
        assert_eq!(layout.title.height, 1);
        assert_eq!(layout.status.height, 1);
    }
}

struct ComputedLayout {
    title: Rect,
    hero: Rect,
    chat: Rect,
    input: Rect,
    status: Rect,
}

fn compute_layout(area: Rect) -> ComputedLayout {
    let title_height = area.height.min(1);
    let status_height = area.height.saturating_sub(title_height).min(1);
    let body_height = area.height.saturating_sub(title_height + status_height);

    let body_y = area.y.saturating_add(title_height);
    let input_height = match body_height {
        0 => 0,
        1 => 1,
        h => min(3, h - 1),
    };
    let content_height = body_height.saturating_sub(input_height);

    let hero_width = if area.width >= 96 {
        58
    } else if area.width >= 72 {
        46
    } else {
        area.width.saturating_sub(2).clamp(20, 36)
    };
    let min_chat_height = 3;
    let preferred_hero_height = if content_height >= 30 {
        24
    } else if content_height >= 24 {
        22
    } else if content_height >= 18 {
        18
    } else {
        content_height.saturating_sub(min_chat_height).clamp(0, 14)
    };
    let hero_height = preferred_hero_height.min(content_height.saturating_sub(min_chat_height));
    let chat_y = body_y.saturating_add(hero_height);
    let chat_height = content_height.saturating_sub(hero_height);

    ComputedLayout {
        title: Rect::new(area.x, area.y, area.width, title_height),
        hero: Rect::new(area.x, body_y, hero_width.min(area.width), hero_height),
        chat: Rect::new(area.x, chat_y, area.width, chat_height),
        input: Rect::new(
            area.x,
            chat_y.saturating_add(chat_height),
            area.width,
            input_height,
        ),
        status: Rect::new(
            area.x,
            area.y.saturating_add(area.height.saturating_sub(status_height)),
            area.width,
            status_height,
        ),
    }
}
