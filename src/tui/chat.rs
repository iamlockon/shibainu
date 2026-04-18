use crate::providers::{Message, Role};
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

pub fn render(f: &mut Frame, area: Rect, messages: &[Message], streaming_token: &str) {
    let mut lines: Vec<Line> = Vec::new();

    for msg in messages {
        let (label, label_style, content_style) = match msg.role {
            Role::User => (
                "you: ",
                Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                Style::default().fg(Color::White),
            ),
            Role::Assistant => (
                "shiba: ",
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
                Style::default().fg(Color::LightYellow),
            ),
        };
        lines.push(Line::from(vec![
            Span::styled(label, label_style),
            Span::styled(msg.content.clone(), content_style),
        ]));
        lines.push(Line::from(""));
    }

    if !streaming_token.is_empty() {
        lines.push(Line::from(vec![
            Span::styled("shiba: ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
            Span::styled(streaming_token, Style::default().fg(Color::LightYellow)),
            Span::styled("▌", Style::default().fg(Color::Yellow)),
        ]));
    }

    let text = Text::from(lines);
    let paragraph = Paragraph::new(text)
        .block(Block::default().borders(Borders::ALL).title(" chat "))
        .wrap(Wrap { trim: false })
        .scroll((0, 0));

    f.render_widget(paragraph, area);
}
