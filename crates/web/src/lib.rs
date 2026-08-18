use hioh_core::{
    BreathingSession, Direction, Pattern, SessionAction, SessionError, SessionStatus,
    phase_accessible_label, phase_label, phase_plain_progress_bar, phase_progress_bar,
};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct WebSession {
    inner: BreathingSession,
}

#[wasm_bindgen]
impl WebSession {
    #[wasm_bindgen(constructor)]
    pub fn new(pattern: &str, cycles: u32, seconds: &str) -> Result<WebSession, JsValue> {
        let seconds = parse_seconds(seconds)?;
        let pattern = match pattern {
            "box" => Pattern::box_breath(seconds),
            "equal" => Pattern::equal(seconds),
            "four-seven-eight" | "478" => Pattern::four_seven_eight(),
            _ => return Err(JsValue::from_str("unknown breathing pattern")),
        };

        BreathingSession::new(pattern, cycles, false)
            .map(|inner| WebSession { inner })
            .map_err(session_error)
    }

    pub fn new_box(cycles: u32, seconds: u32) -> Result<WebSession, JsValue> {
        Self::new("box", cycles, &seconds.to_string())
    }

    pub fn pattern_label(&self) -> String {
        self.inner.pattern().display_name().to_owned()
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

    pub fn infinite(&self) -> bool {
        self.inner.snapshot().infinite()
    }

    pub fn phase_label(&self) -> String {
        phase_label(self.inner.snapshot().phase_kind()).to_owned()
    }

    pub fn accessible_phase_label(&self) -> String {
        phase_accessible_label(self.inner.snapshot().phase_kind()).to_owned()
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

    pub fn plain_progress_bar(&self, width: u32) -> String {
        let snapshot = self.inner.snapshot();
        phase_plain_progress_bar(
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

fn parse_seconds(seconds: &str) -> Result<u64, JsValue> {
    seconds
        .parse()
        .map_err(|_| JsValue::from_str("invalid breathing duration"))
}

fn session_error(error: SessionError) -> JsValue {
    JsValue::from_str(&format!("invalid breathing session: {error:?}"))
}
