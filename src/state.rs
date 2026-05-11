use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

use crate::config::{AudioFormat, Config};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordingState {
    Idle,
    Recording,
    Paused,
    Error(String),
}

impl RecordingState {
    pub fn is_recording(&self) -> bool {
        matches!(self, RecordingState::Recording)
    }
}

pub struct AppState {
    pub recording: AtomicBool,
    pub state: parking_lot::Mutex<RecordingState>,
    pub elapsed_seconds: AtomicU64,
    pub bytes_written: AtomicU64,
    pub config: parking_lot::RwLock<Config>,
    pub microphone_enabled: AtomicBool,
    pub system_enabled: AtomicBool,
    pub level_left: parking_lot::Mutex<f32>,
    pub level_right: parking_lot::Mutex<f32>,
}

impl AppState {
    pub fn new(config: Config) -> Arc<Self> {
        Arc::new(Self {
            recording: AtomicBool::new(false),
            state: parking_lot::Mutex::new(RecordingState::Idle),
            elapsed_seconds: AtomicU64::new(0),
            bytes_written: AtomicU64::new(0),
            config: parking_lot::RwLock::new(config),
            microphone_enabled: AtomicBool::new(true),
            system_enabled: AtomicBool::new(false),
            level_left: parking_lot::Mutex::new(0.0),
            level_right: parking_lot::Mutex::new(0.0),
        })
    }

    pub fn set_state(&self, state: RecordingState) {
        *self.state.lock() = state;
    }

    pub fn get_state(&self) -> RecordingState {
        self.state.lock().clone()
    }

    pub fn start_recording(&self) {
        self.recording.store(true, Ordering::SeqCst);
        self.elapsed_seconds.store(0, Ordering::SeqCst);
        self.bytes_written.store(0, Ordering::SeqCst);
        self.set_state(RecordingState::Recording);
    }

    pub fn stop_recording(&self) {
        self.recording.store(false, Ordering::SeqCst);
        self.set_state(RecordingState::Idle);
    }

    pub fn reset(&self) {
        self.set_state(RecordingState::Idle);
        self.elapsed_seconds.store(0, Ordering::SeqCst);
        self.bytes_written.store(0, Ordering::SeqCst);
        *self.level_left.lock() = 0.0;
        *self.level_right.lock() = 0.0;
    }

    pub fn format_elapsed(&self) -> String {
        let total = self.elapsed_seconds.load(Ordering::SeqCst);
        let hours = total / 3600;
        let minutes = (total % 3600) / 60;
        let seconds = total % 60;
        format!("{:02}:{:02}:{:02}", hours, minutes, seconds)
    }

    pub fn format_size(&self) -> String {
        let bytes = self.bytes_written.load(Ordering::SeqCst);
        if bytes < 1024 {
            format!("{} B", bytes)
        } else if bytes < 1024 * 1024 {
            format!("{:.1} KB", bytes as f64 / 1024.0)
        } else if bytes < 1024 * 1024 * 1024 {
            format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
        } else {
            format!("{:.2} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
        }
    }

    pub fn get_config(&self) -> Config {
        self.config.read().clone()
    }

    pub fn update_config(&self, f: impl FnOnce(&mut Config)) {
        f(&mut self.config.write());
    }
}
