use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame,
};

use crate::app::App;

pub fn render_setup(f: &mut Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(70), Constraint::Percentage(30)].as_ref())
        .split(area);

    // List of directories
    let items: Vec<ListItem> = app
        .directories
        .iter()
        .map(|dir| ListItem::new(Line::from(Span::raw(dir))))
        .collect();

    let list = List::new(items)
        .block(Block::default().title("Directories to scan").borders(Borders::ALL))
        .style(Style::default().fg(Color::White));

    f.render_widget(list, chunks[0]);

    // Input area
    let input_text = format!("{}\n\nPress Enter to add directory. Press 's' to start scan when ready.", app.current_input);
    let input_block = Paragraph::new(input_text)
        .block(Block::default().title("Add Directory Path").borders(Borders::ALL))
        .style(Style::default().fg(Color::Yellow));

    f.render_widget(input_block, chunks[1]);
}

use ratatui::widgets::Gauge;

pub fn render_scanning(f: &mut Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)].as_ref())
        .split(area);

    let progress_val = if let Some(prog) = &app.latest_progress {
        if prog.entries_to_check > 0 {
            (prog.entries_checked as f64 / prog.entries_to_check as f64 * 100.0) as u16
        } else {
            0
        }
    } else {
        0
    };

    let gauge = Gauge::default()
        .block(Block::default().title("Scanning...").borders(Borders::ALL))
        .gauge_style(Style::default().fg(Color::Green))
        .percent(progress_val.min(100));

    f.render_widget(gauge, chunks[0]);
}

pub fn render_results(f: &mut Frame, area: Rect, app: &App) {
    let p = Paragraph::new("Scan complete! (Results to be implemented)")
        .block(Block::default().title("Results").borders(Borders::ALL));
    f.render_widget(p, area);
}
