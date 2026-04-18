use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn render(f: &mut Frame, area: Rect, input: &str, cursor: usize) {
    let before_cursor = &input[..cursor.min(input.len())];
    let at_cursor = input.chars().nth(cursor).map(|c| c.to_string()).unwrap_or_else(|| " ".into());
    let after_cursor = if cursor < input.len() { &input[cursor + at_cursor.len()..] } else { "" };

    let line = Line::from(vec![
        Span::raw(before_cursor),
        Span::styled(at_cursor, Style::default().bg(Color::White).fg(Color::Black)),
        Span::raw(after_cursor),
    ]);

    let paragraph = Paragraph::new(line)
        .block(Block::default().borders(Borders::ALL).title(" > "));

    f.render_widget(paragraph, area);
}

pub fn handle_char(input: &mut String, cursor: &mut usize, c: char) {
    input.insert(*cursor, c);
    *cursor += c.len_utf8();
}

pub fn handle_backspace(input: &mut String, cursor: &mut usize) {
    if *cursor > 0 {
        let prev = input[..*cursor]
            .char_indices()
            .last()
            .map(|(i, _)| i)
            .unwrap_or(0);
        input.remove(prev);
        *cursor = prev;
    }
}

pub fn handle_left(input: &str, cursor: &mut usize) {
    if *cursor > 0 {
        *cursor = input[..*cursor]
            .char_indices()
            .last()
            .map(|(i, _)| i)
            .unwrap_or(0);
    }
}

pub fn handle_right(input: &str, cursor: &mut usize) {
    if *cursor < input.len() {
        let next = input[*cursor..]
            .char_indices()
            .nth(1)
            .map(|(i, _)| *cursor + i)
            .unwrap_or(input.len());
        *cursor = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handle_char_inserts_at_cursor() {
        let mut s = "hllo".to_string();
        let mut cur = 1;
        handle_char(&mut s, &mut cur, 'e');
        assert_eq!(s, "hello");
        assert_eq!(cur, 2);
    }

    #[test]
    fn handle_backspace_removes_before_cursor() {
        let mut s = "hello".to_string();
        let mut cur = 5;
        handle_backspace(&mut s, &mut cur);
        assert_eq!(s, "hell");
        assert_eq!(cur, 4);
    }

    #[test]
    fn handle_backspace_noop_at_start() {
        let mut s = "hello".to_string();
        let mut cur = 0;
        handle_backspace(&mut s, &mut cur);
        assert_eq!(s, "hello");
        assert_eq!(cur, 0);
    }
}
