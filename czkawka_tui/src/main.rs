mod app;
mod ui;
mod scanner;
pub mod tool_type;

use std::io;
use std::time::{Duration, Instant};
use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    Terminal,
};
use crate::app::{App, InputMode};
use crate::ui::ui;
use crate::scanner::Scanner;
use crate::tool_type::ToolType;
use std::env;

fn main() -> Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::default();

    // Read dir from args or default to current directory
    let args: Vec<String> = env::args().collect();
    let scan_dir = if args.len() > 1 {
        args[1].clone()
    } else {
        ".".to_string()
    };

    let mut scanner = Some(Scanner::new(&scan_dir, app.current_tool));

    // Initial loading message
    app.all_items = vec![format!("Scanning {} for {}...", scan_dir, app.current_tool)];

    let res = run_app(&mut terminal, &mut app, scan_dir, &mut scanner);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("{:?}", err)
    }

    Ok(())
}

fn run_app<B: Backend>(terminal: &mut Terminal<B>, app: &mut App, scan_dir: String, scanner: &mut Option<Scanner>) -> Result<()> {
    let tick_rate = Duration::from_millis(100);
    let mut last_tick = Instant::now();

    loop {
        terminal.draw(|f| {
            ui(f, app);
        })?;

        // Check if scan is complete
        if let Some(s) = scanner {
            if let Ok(results) = s.receiver.try_recv() {
                app.all_items = results;
                if app.all_items.is_empty() {
                    app.all_items.push(format!("No {} found.", app.current_tool));
                }
                app.list_state.select(Some(0)); // Initialize selection
                *scanner = None;
            }
        }

        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or_else(|| Duration::from_secs(0));

        if crossterm::event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                match app.input_mode {
                    InputMode::Normal => match key.code {
                        KeyCode::Char('q') => return Ok(()),
                        KeyCode::F(10) => return Ok(()),
                        KeyCode::Tab => {
                            app.in_tool_selection = !app.in_tool_selection;
                        }
                        KeyCode::F(9) => {
                            // start new scan
                            if let Some(idx) = app.tool_list_state.selected() {
                                app.current_tool = ToolType::ALL[idx];
                                *scanner = Some(Scanner::new(&scan_dir, app.current_tool));
                                app.all_items = vec![format!("Scanning {} for {}...", scan_dir, app.current_tool)];
                                app.list_state.select(None);
                            }
                        }
                        KeyCode::F(8) => {
                            if !app.in_tool_selection {
                                app.delete_selected();
                            }
                        }
                        KeyCode::Char('j') | KeyCode::Down => {
                            if app.in_tool_selection {
                                app.next_tool();
                            } else {
                                app.next();
                            }
                        }
                        KeyCode::Char('k') | KeyCode::Up => {
                            if app.in_tool_selection {
                                app.previous_tool();
                            } else {
                                app.previous();
                            }
                        }
                        KeyCode::Enter => {
                            if app.in_tool_selection {
                                if let Some(idx) = app.tool_list_state.selected() {
                                    app.current_tool = ToolType::ALL[idx];
                                    *scanner = Some(Scanner::new(&scan_dir, app.current_tool));
                                    app.all_items = vec![format!("Scanning {} for {}...", scan_dir, app.current_tool)];
                                    app.list_state.select(None);
                                }
                            }
                        }
                        KeyCode::Char('/') | KeyCode::F(5) => {
                            if !app.in_tool_selection {
                                app.input_mode = InputMode::Search;
                            }
                        }
                        _ => {}
                    },
                    InputMode::Search => match key.code {
                        KeyCode::Enter | KeyCode::Esc => {
                            app.input_mode = InputMode::Normal;
                        }
                        KeyCode::Char(c) => {
                            app.filter.push(c);
                            app.on_filter_change();
                        }
                        KeyCode::Backspace => {
                            app.filter.pop();
                            app.on_filter_change();
                        }
                        _ => {}
                    }
                }
            }
        }

        if last_tick.elapsed() >= tick_rate {
            last_tick = Instant::now();
        }
    }
}
