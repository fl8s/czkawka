use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    Terminal,
};
use std::{error::Error, io, time::Duration};

mod app;
mod ui;
use app::{App, AppState};

fn main() -> Result<(), Box<dyn Error>> {
    // setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // create app and run it
    let mut app = App::new();
    let res = run_app(&mut terminal, &mut app);

    // restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        println!("{:?}", err)
    }

    Ok(())
}

fn run_app<B: Backend>(terminal: &mut Terminal<B>, app: &mut App) -> Result<(), Box<dyn Error>> where <B as Backend>::Error: 'static {
    loop {
        terminal.draw(|f| ui(f, app))?;

        if app.state == AppState::Scanning {
            app.check_scanning_progress();
        }

        // Use poll to non-blocking wait for event so we can update UI while scanning
        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                if let KeyCode::Char('q') = key.code {
                    app.stop_flag.store(true, std::sync::atomic::Ordering::Relaxed);
                    return Ok(());
                }

                match app.state {
                    AppState::Setup => app.handle_setup_events(key.code),
                    _ => {}
                }
            }
        }
    }
}

fn ui(f: &mut ratatui::Frame, app: &mut App) {
    let size = f.area();
    let block = ratatui::widgets::Block::default()
        .title("Czkawka TUI - Duplicate Finder (Press 'q' to quit)")
        .borders(ratatui::widgets::Borders::ALL);

    let inner_area = block.inner(size);
    f.render_widget(block, size);

    match app.state {
        AppState::Setup => ui::render_setup(f, inner_area, app),
        AppState::Scanning => ui::render_scanning(f, inner_area, app),
        AppState::Results => ui::render_results(f, inner_area, app),
    }
}
