use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

pub fn render(f: &mut Frame, area: Rect, provider: &str, model: &str) {
    let line = Line::from(vec![
        Span::styled(" provider: ", Style::default().fg(Color::DarkGray)),
        Span::styled(provider, Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::styled("  model: ", Style::default().fg(Color::DarkGray)),
        Span::styled(model, Style::default().fg(Color::Green)),
        Span::styled("  /provider: switch  ", Style::default().fg(Color::DarkGray)),
        Span::styled("↑↓ scroll  PgUp/PgDn jump  ", Style::default().fg(Color::DarkGray)),
        Span::styled("Ctrl+C or /exit", Style::default().fg(Color::DarkGray)),
    ]);
    f.render_widget(Paragraph::new(line), area);
}
