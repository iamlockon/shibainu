use crate::providers::{Message, Role};
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{
        Block, Borders, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState, Wrap,
    },
    Frame,
};

#[derive(Debug, PartialEq, Eq)]
struct ScrollbarMetrics {
    content_length: usize,
    viewport_length: usize,
    position: usize,
}

pub fn render(
    f: &mut Frame,
    area: Rect,
    messages: &[Message],
    streaming_token: &str,
    scrollback: u16,
) {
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
    let content_width = area.width.saturating_sub(2);
    let viewport_height = area.height.saturating_sub(2);
    let total_lines = total_visual_lines(messages, streaming_token, content_width);
    let scroll = scroll_offset(total_lines, viewport_height, scrollback);
    let paragraph = Paragraph::new(text)
        .block(Block::default().borders(Borders::ALL).title(" chat "))
        .wrap(Wrap { trim: false })
        .scroll((scroll, 0));

    f.render_widget(paragraph, area);

    if let Some(metrics) = scrollbar_metrics(total_lines, viewport_height, scroll) {
        let mut state = ScrollbarState::new(metrics.content_length)
            .viewport_content_length(metrics.viewport_length)
            .position(metrics.position);
        let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
            .begin_symbol(None)
            .end_symbol(None);
        f.render_stateful_widget(scrollbar, area, &mut state);
    }
}

fn total_visual_lines(messages: &[Message], streaming_token: &str, content_width: u16) -> u16 {
    let width = content_width.max(1) as usize;
    let mut total = 0u16;

    for msg in messages {
        let label = match msg.role {
            Role::User => "you: ",
            Role::Assistant => "shiba: ",
        };
        total = total.saturating_add(wrapped_line_count(&format!("{label}{}", msg.content), width));
        total = total.saturating_add(1);
    }

    if !streaming_token.is_empty() {
        total = total.saturating_add(wrapped_line_count(
            &format!("shiba: {streaming_token}▌"),
            width,
        ));
    }

    total
}

fn wrapped_line_count(text: &str, width: usize) -> u16 {
    text.split('\n')
        .map(|line| {
            let chars = line.chars().count().max(1);
            chars.div_ceil(width) as u16
        })
        .sum()
}

fn scroll_offset(total_lines: u16, viewport_height: u16, scrollback: u16) -> u16 {
    let max_scroll = total_lines.saturating_sub(viewport_height);
    max_scroll.saturating_sub(scrollback.min(max_scroll))
}

fn scrollbar_metrics(
    total_lines: u16,
    viewport_height: u16,
    scroll: u16,
) -> Option<ScrollbarMetrics> {
    if viewport_height == 0 || total_lines <= viewport_height {
        return None;
    }

    Some(ScrollbarMetrics {
        content_length: total_lines as usize,
        viewport_length: viewport_height as usize,
        position: scroll as usize,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scroll_offset_stays_at_bottom_by_default() {
        assert_eq!(scroll_offset(30, 10, 0), 20);
    }

    #[test]
    fn scroll_offset_moves_up_when_scrollback_increases() {
        assert_eq!(scroll_offset(30, 10, 5), 15);
    }

    #[test]
    fn wrapped_line_count_handles_newlines_and_wrapping() {
        assert_eq!(wrapped_line_count("abcdef", 4), 2);
        assert_eq!(wrapped_line_count("ab\ncdef", 4), 2);
    }

    #[test]
    fn scrollbar_metrics_hidden_when_content_fits() {
        assert_eq!(scrollbar_metrics(10, 10, 0), None);
        assert_eq!(scrollbar_metrics(8, 10, 0), None);
    }

    #[test]
    fn scrollbar_metrics_follow_scroll_position_when_content_overflows() {
        assert_eq!(
            scrollbar_metrics(30, 10, 15),
            Some(ScrollbarMetrics {
                content_length: 30,
                viewport_length: 10,
                position: 15,
            })
        );
    }
}
