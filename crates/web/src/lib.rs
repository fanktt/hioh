use std::fmt::Write as _;

use hioh_core::{
    AudioCue, BreathingSession, CueLayer, Direction, MAX_CUE_SPAN_MS, MIN_CUE_SPAN_MS, Pattern,
    SessionAction, SessionError, SessionStatus, end_chime, phase_accessible_label, phase_label,
    phase_plain_progress_bar, phase_progress_bar, sound_for_cue,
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
        u32::try_from(self.inner.snapshot().phase_seconds()).unwrap_or(u32::MAX)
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

/// The cue (`"inhale"`, `"hold"` or `"exhale"`) to play when the displayed
/// phase label changes, or `undefined` when none should play.
#[wasm_bindgen]
pub fn audio_cue_for_transition(previous_label: Option<String>, label: &str) -> Option<String> {
    hioh_core::audio_cue_for_transition(previous_label.as_deref(), label)
        .map(|cue| cue.name().to_owned())
}

/// The layers of a cue as a JSON array, stretched to `phase_seconds` when it
/// is a positive length. Field names match the web's `CueLayer` type.
#[wasm_bindgen]
pub fn cue_sound_json(cue: &str, phase_seconds: Option<f64>) -> Result<String, JsValue> {
    let cue = AudioCue::from_name(cue).ok_or_else(|| JsValue::from_str("unknown audio cue"))?;
    Ok(layers_json(&sound_for_cue(cue, phase_seconds)))
}

/// The End Chime's layers as a JSON array.
#[wasm_bindgen]
pub fn end_chime_json() -> String {
    layers_json(end_chime())
}

#[wasm_bindgen]
pub fn min_cue_span_ms() -> f64 {
    MIN_CUE_SPAN_MS
}

#[wasm_bindgen]
pub fn max_cue_span_ms() -> f64 {
    MAX_CUE_SPAN_MS
}

fn layers_json(layers: &[CueLayer]) -> String {
    let mut json = String::from("[");
    for (index, layer) in layers.iter().enumerate() {
        if index > 0 {
            json.push(',');
        }
        // Every value is finite, and f64's Display never uses an exponent,
        // so each number is valid JSON as written.
        let _ = match layer {
            CueLayer::Noise(noise) => write!(
                json,
                "{{\"type\":\"noise\",\"filterType\":\"{}\",\"fromHz\":{},\"toHz\":{},\"durationMs\":{},\"attackMs\":{},\"releaseMs\":{},\"gain\":{},\"q\":{},\"offsetMs\":{},\"space\":{},\"drift\":{}}}",
                noise.filter_type.name(),
                noise.from_hz,
                noise.to_hz,
                noise.duration_ms,
                noise.attack_ms,
                noise.release_ms,
                noise.gain,
                noise.q,
                noise.offset_ms,
                noise.space,
                noise.drift,
            ),
            CueLayer::Tone(tone) => write!(
                json,
                "{{\"type\":\"tone\",\"wave\":\"{}\",\"fromHz\":{},\"toHz\":{},\"durationMs\":{},\"attackMs\":{},\"releaseMs\":{},\"gain\":{},\"offsetMs\":{}}}",
                tone.wave.name(),
                tone.from_hz,
                tone.to_hz,
                tone.duration_ms,
                tone.attack_ms,
                tone.release_ms,
                tone.gain,
                tone.offset_ms,
            ),
        };
    }
    json.push(']');
    json
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layers_serialize_with_the_web_field_names() {
        let json = cue_sound_json("hold", None).unwrap();
        assert!(json.starts_with("[{\"type\":\"noise\",\"filterType\":\"bandpass\""));
        assert!(json.contains("\"durationMs\":1400,"));
        assert!(json.ends_with("\"space\":0.35,\"drift\":0.3}]"));
        let chime = end_chime_json();
        assert_eq!(chime.matches("\"type\":\"tone\"").count(), 3);
        assert!(chime.contains("\"wave\":\"sine\",\"fromHz\":261.63"));
    }

    #[test]
    fn stretched_and_extreme_cues_stay_valid_json_numbers() {
        for seconds in [
            Some(1.0),
            Some(8.0),
            Some(4_294_967_295.0),
            Some(f64::INFINITY),
        ] {
            let json = cue_sound_json("exhale", seconds).unwrap();
            assert!(!json.contains("inf") && !json.contains("NaN") && !json.contains("e+"));
        }
    }

    #[test]
    fn transitions_use_the_core_rules() {
        assert_eq!(
            audio_cue_for_transition(None, "Inhale").as_deref(),
            Some("inhale")
        );
        assert_eq!(audio_cue_for_transition(Some("Hold".into()), "Hold"), None);
        assert_eq!(
            audio_cue_for_transition(Some("Hold".into()), "Paused"),
            None
        );
    }
}
