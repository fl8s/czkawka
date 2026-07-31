use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame,
};
use crate::app::{App, InputMode};
use crate::tool_type::ToolType;

pub fn ui(f: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Top bar
            Constraint::Min(1),    // Main content
            Constraint::Length(3), // Input / Search
            Constraint::Length(1), // Shortcut bar
        ])
        .split(f.size());

    // 1. Top Bar
    let title_text = if app.status_message.is_empty() {
        format!("Czkawka TUI - {}", app.current_tool)
    } else {
        format!("Czkawka TUI - {} - {}", app.current_tool, app.status_message)
    };
    let title = Paragraph::new(Line::from(vec![
        Span::styled(title_text, Style::default().add_modifier(Modifier::BOLD)),
    ]))
    .block(Block::default().borders(Borders::ALL));
    f.render_widget(title, chunks[0]);

    // 2. Main Content
    let main_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(20), // Tools sidebar
            Constraint::Min(1),    // Results
        ])
        .split(chunks[1]);

    // Tools Sidebar
    let tools: Vec<ListItem> = ToolType::ALL
        .iter()
        .map(|t| ListItem::new(Line::from(Span::raw(t.to_string()))))
        .collect();

    let mut tools_list = List::new(tools)
        .block(Block::default().borders(Borders::ALL).title("Tools"))
        .highlight_style(Style::default().bg(Color::Blue).fg(Color::White).add_modifier(Modifier::BOLD))
        .highlight_symbol(">> ");

    if !app.in_tool_selection {
        tools_list = tools_list.highlight_style(Style::default().bg(Color::DarkGray).fg(Color::White));
    }

    f.render_stateful_widget(tools_list, main_chunks[0], &mut app.tool_list_state);

    // Results List
    let items: Vec<ListItem> = app
        .filtered_items()
        .iter()
        .map(|s| {
            ListItem::new(Line::from(Span::raw(s.to_string())))
        })
        .collect();

    let mut items_list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title("Results"))
        .highlight_style(Style::default().bg(Color::Blue).fg(Color::White).add_modifier(Modifier::BOLD))
        .highlight_symbol(">> ");

    if app.in_tool_selection {
        items_list = items_list.highlight_style(Style::default().bg(Color::DarkGray).fg(Color::White));
    }

    f.render_stateful_widget(items_list, main_chunks[1], &mut app.list_state);

    // 3. Search Bar
    let input_title = match app.input_mode {
        InputMode::Normal => "Press '/' to search",
        InputMode::Search => "Search (Press Enter/Esc to stop)",
    };

    let input_style = match app.input_mode {
        InputMode::Normal => Style::default(),
        InputMode::Search => Style::default().fg(Color::Yellow),
    };

    let input = Paragraph::new(app.filter.as_str())
        .style(input_style)
        .block(Block::default().borders(Borders::ALL).title(input_title));
    f.render_widget(input, chunks[2]);

    if matches!(app.input_mode, InputMode::Search) {
        f.set_cursor(
            chunks[2].x + app.filter.len() as u16 + 1,
            chunks[2].y + 1,
        );
    }

    // 4. FAR-style bottom bar
    let shortcut_text = "Tab Switch pane | F1 Help | F5 Search | F8 Delete | F9 Run Scan | F10 Quit | j/k Navigate";
    let shortcuts = Paragraph::new(shortcut_text)
        .style(Style::default().bg(Color::Cyan).fg(Color::Black));
    f.render_widget(shortcuts, chunks[3]);
}
