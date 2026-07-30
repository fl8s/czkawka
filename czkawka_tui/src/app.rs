use crossbeam_channel::{unbounded, Receiver, Sender};
use crossterm::event::KeyCode;
use czkawka_core::common::progress_data::ProgressData;
use czkawka_core::tools::duplicate::{DuplicateFinder, DuplicateFinderParameters};
use czkawka_core::common::tool_data::CommonData;
use czkawka_core::common::traits::{Search, PrintResults};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

#[derive(PartialEq)]
pub enum AppState {
    Setup,
    Scanning,
    Results,
}

pub struct App {
    pub state: AppState,
    pub directories: Vec<String>,
    pub current_input: String,
    pub progress_rx: Option<Receiver<ProgressData>>,
    pub result_rx: Option<Receiver<DuplicateFinder>>,
    pub latest_progress: Option<ProgressData>,
    pub duplicate_finder: Option<DuplicateFinder>,
    pub stop_flag: Arc<AtomicBool>,
}

impl App {
    pub fn new() -> Self {
        Self {
            state: AppState::Setup,
            directories: Vec::new(),
            current_input: String::new(),
            progress_rx: None,
            result_rx: None,
            latest_progress: None,
            duplicate_finder: None,
            stop_flag: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn handle_setup_events(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('s') if self.current_input.is_empty() => {
                if !self.directories.is_empty() {
                    self.start_scan();
                }
            }
            KeyCode::Enter => {
                if !self.current_input.is_empty() {
                    self.directories.push(self.current_input.clone());
                    self.current_input.clear();
                }
            }
            KeyCode::Char(c) => {
                self.current_input.push(c);
            }
            KeyCode::Backspace => {
                self.current_input.pop();
            }
            _ => {}
        }
    }

    pub fn start_scan(&mut self) {
        self.state = AppState::Scanning;
        let (tx_prog, rx_prog) = unbounded();
        self.progress_rx = Some(rx_prog);

        let (tx_res, rx_res) = unbounded();
        self.result_rx = Some(rx_res);

        use czkawka_core::common::model::CheckingMethod;
        use czkawka_core::common::model::HashType;

        let params = DuplicateFinderParameters::new(
            CheckingMethod::Hash,
            HashType::Blake3,
            false,
            0,
            0,
            false,
        );
        let mut tool = DuplicateFinder::new(params);
        let dirs = self.directories.clone();
        tool.set_included_paths(dirs);

        let stop_flag = self.stop_flag.clone();

        thread::spawn(move || {
            tool.search(&stop_flag, Some(&tx_prog));
            let _ = tx_res.send(tool);
        });
    }

    pub fn check_scanning_progress(&mut self) {
        if let Some(rx) = &self.progress_rx {
            // Drain the channel to get the latest progress
            while let Ok(prog) = rx.try_recv() {
                self.latest_progress = Some(prog);
            }
        }

        if let Some(rx) = &self.result_rx {
            if let Ok(tool) = rx.try_recv() {
                self.duplicate_finder = Some(tool);
                self.state = AppState::Results;
                self.progress_rx = None;
                self.result_rx = None;
            }
        }
    }
}
