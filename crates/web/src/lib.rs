use hioh_core::{
    BreathingSession, Direction, Pattern, SessionAction, SessionError, SessionStatus, phase_label,
    phase_progress_bar,
};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct WebSession {
    inner: BreathingSession,
}

#[wasm_bindgen]
impl WebSession {
    #[wasm_bindgen(constructor)]
    pub fn new_box(cycles: u32, seconds: u32) -> Result<WebSession, JsValue> {
        BreathingSession::new(Pattern::box_breath(seconds as u64), cycles, false)
            .map(|inner| WebSession { inner })
            .map_err(session_error)
    }

    pub fn advance_to(&mut self, host_time_ms: f64, action: &str) {
        let host_time_ms = if host_time_ms.is_finite() {
            host_time_ms.max(0.0).floor() as u64
        } else {
            0
        };
        self.inner.advance_to(host_time_ms, parse_action(action));
    }

    pub fn status(&self) -> String {
        match self.inner.snapshot().status() {
            SessionStatus::Running => "running",
            SessionStatus::Paused => "paused",
            SessionStatus::Completed => "completed",
            SessionStatus::Quit => "quit",
        }
        .to_owned()
    }

    pub fn cycle(&self) -> u32 {
        self.inner.snapshot().cycle()
    }

    pub fn total_cycles(&self) -> u32 {
        self.inner.snapshot().total_cycles()
    }

    pub fn phase_label(&self) -> String {
        phase_label(self.inner.snapshot().phase_kind()).to_owned()
    }

    pub fn phase_seconds(&self) -> u32 {
        self.inner.snapshot().phase_seconds() as u32
    }

    pub fn phase_elapsed_ms(&self) -> f64 {
        self.inner.snapshot().phase_elapsed_ms() as f64
    }

    pub fn remaining_ms(&self) -> f64 {
        self.inner.snapshot().remaining_ms() as f64
    }

    pub fn progress(&self) -> f64 {
        self.inner.snapshot().progress()
    }

    pub fn active_elapsed_ms(&self) -> f64 {
        self.inner.snapshot().active_elapsed_ms() as f64
    }

    pub fn progress_bar(&self, width: u32) -> String {
        let snapshot = self.inner.snapshot();
        phase_progress_bar(
            snapshot.phase_kind(),
            snapshot.progress(),
            width as usize,
            Direction::Forward,
        )
    }
}

fn parse_action(action: &str) -> SessionAction {
    match action {
        "pause" => SessionAction::TogglePause,
        "infinite" => SessionAction::ToggleInfinite,
        "quit" => SessionAction::Quit,
        _ => SessionAction::None,
    }
}

fn session_error(error: SessionError) -> JsValue {
    JsValue::from_str(&format!("invalid breathing session: {error:?}"))
}
