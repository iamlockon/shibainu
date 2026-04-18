use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState},
    Frame,
};

pub struct ProviderMenuState {
    pub selected_provider: usize,
    pub selected_model: usize,
    pub providers: Vec<(&'static str, Vec<&'static str>)>,
}

impl Default for ProviderMenuState {
    fn default() -> Self {
        Self {
            selected_provider: 0,
            selected_model: 0,
            providers: vec![
                ("anthropic", vec!["claude-opus-4-7", "claude-sonnet-4-6", "claude-haiku-4-5-20251001"]),
                ("openai", vec!["gpt-4o", "gpt-4o-mini", "gpt-4-turbo"]),
            ],
        }
    }
}

impl ProviderMenuState {
    pub fn current_provider(&self) -> &'static str {
        self.providers[self.selected_provider].0
    }

    pub fn current_model(&self) -> &'static str {
        self.providers[self.selected_provider].1[self.selected_model]
    }

    pub fn next_provider(&mut self) {
        self.selected_provider = (self.selected_provider + 1) % self.providers.len();
        self.selected_model = 0;
    }

    pub fn prev_provider(&mut self) {
        if self.selected_provider == 0 {
            self.selected_provider = self.providers.len() - 1;
        } else {
            self.selected_provider -= 1;
        }
        self.selected_model = 0;
    }

    pub fn next_model(&mut self) {
        let models = &self.providers[self.selected_provider].1;
        self.selected_model = (self.selected_model + 1) % models.len();
    }

    pub fn prev_model(&mut self) {
        let models = &self.providers[self.selected_provider].1;
        if self.selected_model == 0 {
            self.selected_model = models.len() - 1;
        } else {
            self.selected_model -= 1;
        }
    }
}

pub fn render(f: &mut Frame, state: &ProviderMenuState) {
    let area = centered_rect(50, 60, f.area());
    f.render_widget(Clear, area);

    let block = Block::default()
        .title(" select provider ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Yellow));
    f.render_widget(block, area);

    let inner = Rect {
        x: area.x + 1,
        y: area.y + 1,
        width: area.width.saturating_sub(2),
        height: area.height.saturating_sub(2),
    };

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(inner);

    // Provider list
    let provider_items: Vec<ListItem> = state
        .providers
        .iter()
        .enumerate()
        .map(|(i, (name, _))| {
            let style = if i == state.selected_provider {
                Style::default().fg(Color::Black).bg(Color::Yellow).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };
            ListItem::new(Line::from(Span::styled(*name, style)))
        })
        .collect();

    let mut provider_state = ListState::default();
    provider_state.select(Some(state.selected_provider));
    f.render_stateful_widget(
        List::new(provider_items).block(Block::default().borders(Borders::RIGHT).title("provider")),
        chunks[0],
        &mut provider_state,
    );

    // Model list
    let models = &state.providers[state.selected_provider].1;
    let model_items: Vec<ListItem> = models
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let style = if i == state.selected_model {
                Style::default().fg(Color::Black).bg(Color::Green).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };
            ListItem::new(Line::from(Span::styled(*name, style)))
        })
        .collect();

    let mut model_state = ListState::default();
    model_state.select(Some(state.selected_model));
    f.render_stateful_widget(
        List::new(model_items).block(Block::default().title("model")),
        chunks[1],
        &mut model_state,
    );

    // Hint line
    let hint_area = Rect {
        x: area.x + 1,
        y: area.y + area.height - 2,
        width: area.width.saturating_sub(2),
        height: 1,
    };
    let hint = Line::from(vec![
        Span::styled("↑↓ provider  ", Style::default().fg(Color::DarkGray)),
        Span::styled("←→ model  ", Style::default().fg(Color::DarkGray)),
        Span::styled("Enter confirm  ", Style::default().fg(Color::DarkGray)),
        Span::styled("Esc cancel", Style::default().fg(Color::DarkGray)),
    ]);
    f.render_widget(
        ratatui::widgets::Paragraph::new(hint).alignment(Alignment::Center),
        hint_area,
    );
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_provider_wraps() {
        let mut state = ProviderMenuState::default();
        state.selected_provider = 1;
        state.next_provider();
        assert_eq!(state.selected_provider, 0);
        assert_eq!(state.selected_model, 0);
    }

    #[test]
    fn next_model_wraps() {
        let mut state = ProviderMenuState::default();
        let model_count = state.providers[0].1.len();
        state.selected_model = model_count - 1;
        state.next_model();
        assert_eq!(state.selected_model, 0);
    }

    #[test]
    fn current_provider_and_model() {
        let state = ProviderMenuState::default();
        assert_eq!(state.current_provider(), "anthropic");
        assert_eq!(state.current_model(), "claude-opus-4-7");
    }
}
