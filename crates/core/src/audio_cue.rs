//! Platform-neutral design of the Audio Cue.
//!
//! The layer tables below are the one source of truth for what a cue sounds
//! like. Each host renders them with its own audio stack: the browser through
//! Web Audio, the terminal through a native synthesizer.

use crate::patterns::PhaseKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AudioCue {
    Inhale,
    Hold,
    Exhale,
}

impl AudioCue {
    pub const ALL: [AudioCue; 3] = [AudioCue::Inhale, AudioCue::Hold, AudioCue::Exhale];

    pub fn name(self) -> &'static str {
        match self {
            AudioCue::Inhale => "inhale",
            AudioCue::Hold => "hold",
            AudioCue::Exhale => "exhale",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|cue| cue.name() == name)
    }

    /// The cue for a phase. Both holds share one cue.
    pub fn for_phase(kind: PhaseKind) -> Self {
        match kind {
            PhaseKind::Inhale => AudioCue::Inhale,
            PhaseKind::HoldFull | PhaseKind::HoldEmpty => AudioCue::Hold,
            PhaseKind::Exhale => AudioCue::Exhale,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterType {
    Lowpass,
    Bandpass,
    Highpass,
}

impl FilterType {
    /// The matching Web Audio `BiquadFilterType`.
    pub fn name(self) -> &'static str {
        match self {
            FilterType::Lowpass => "lowpass",
            FilterType::Bandpass => "bandpass",
            FilterType::Highpass => "highpass",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Waveform {
    Sine,
}

impl Waveform {
    /// The matching Web Audio `OscillatorType`.
    pub fn name(self) -> &'static str {
        match self {
            Waveform::Sine => "sine",
        }
    }
}

/// Filtered pink noise with an S-curve envelope.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoiseLayer {
    pub filter_type: FilterType,
    pub from_hz: f64,
    pub to_hz: f64,
    pub duration_ms: f64,
    pub attack_ms: f64,
    pub release_ms: f64,
    pub gain: f64,
    pub q: f64,
    pub offset_ms: f64,
    /// Share of the layer sent to the diffuse stereo wash, 0 (dry) to 1.
    pub space: f64,
    /// How much the layer's tail varies from one play to the next, 0 to 1.
    pub drift: f64,
}

/// A pitched oscillator with linear fades.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ToneLayer {
    pub wave: Waveform,
    pub from_hz: f64,
    pub to_hz: f64,
    pub duration_ms: f64,
    pub attack_ms: f64,
    pub release_ms: f64,
    pub gain: f64,
    pub offset_ms: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CueLayer {
    Noise(NoiseLayer),
    Tone(ToneLayer),
}

impl CueLayer {
    pub fn duration_ms(&self) -> f64 {
        match self {
            CueLayer::Noise(layer) => layer.duration_ms,
            CueLayer::Tone(layer) => layer.duration_ms,
        }
    }

    pub fn attack_ms(&self) -> f64 {
        match self {
            CueLayer::Noise(layer) => layer.attack_ms,
            CueLayer::Tone(layer) => layer.attack_ms,
        }
    }

    pub fn release_ms(&self) -> f64 {
        match self {
            CueLayer::Noise(layer) => layer.release_ms,
            CueLayer::Tone(layer) => layer.release_ms,
        }
    }

    pub fn offset_ms(&self) -> f64 {
        match self {
            CueLayer::Noise(layer) => layer.offset_ms,
            CueLayer::Tone(layer) => layer.offset_ms,
        }
    }

    pub fn gain(&self) -> f64 {
        match self {
            CueLayer::Noise(layer) => layer.gain,
            CueLayer::Tone(layer) => layer.gain,
        }
    }

    /// Stretches the layer in time only; pitch, gain and voicing are kept.
    pub fn scaled_in_time(&self, scale: f64) -> CueLayer {
        match *self {
            CueLayer::Noise(layer) => CueLayer::Noise(NoiseLayer {
                duration_ms: layer.duration_ms * scale,
                attack_ms: layer.attack_ms * scale,
                release_ms: layer.release_ms * scale,
                offset_ms: layer.offset_ms * scale,
                ..layer
            }),
            CueLayer::Tone(layer) => CueLayer::Tone(ToneLayer {
                duration_ms: layer.duration_ms * scale,
                attack_ms: layer.attack_ms * scale,
                release_ms: layer.release_ms * scale,
                offset_ms: layer.offset_ms * scale,
                ..layer
            }),
        }
    }
}

#[allow(clippy::too_many_arguments)]
const fn noise(
    filter_type: FilterType,
    from_hz: f64,
    to_hz: f64,
    duration_ms: f64,
    attack_ms: f64,
    release_ms: f64,
    gain: f64,
    q: f64,
    offset_ms: f64,
    space: f64,
    drift: f64,
) -> CueLayer {
    CueLayer::Noise(NoiseLayer {
        filter_type,
        from_hz,
        to_hz,
        duration_ms,
        attack_ms,
        release_ms,
        gain,
        q,
        offset_ms,
        space,
        drift,
    })
}

const fn chime_tone(hz: f64) -> CueLayer {
    CueLayer::Tone(ToneLayer {
        wave: Waveform::Sine,
        from_hz: hz,
        to_hz: hz,
        duration_ms: 1_600.0,
        attack_ms: 220.0,
        release_ms: 900.0,
        gain: 0.09,
        offset_ms: 0.0,
    })
}

use FilterType::{Bandpass, Lowpass};

// Sandy-shore wave design. Every layer is pink noise with S-curve fades, so
// nothing strikes: the inhale is the swell gathering while the backwash hisses
// off the sand, the hold is one small lap, and the exhale is the wave spilling
// over — a low body, a soft crest, then foam fizzing as the water runs out.
// The tables are the reference shape; `sound_for_cue` stretches the inhale and
// exhale to the phase they accompany.
//
// Columns: filter, from Hz, to Hz, duration, attack, release (ms), gain, Q,
// offset (ms), space, drift.
const INHALE: [CueLayer; 2] = [
    noise(
        Lowpass, 240.0, 720.0, 2_600.0, 1_500.0, 1_000.0, 0.2, 0.5, 0.0, 0.3, 0.3,
    ),
    noise(
        Bandpass, 1_600.0, 2_800.0, 2_200.0, 1_300.0, 800.0, 0.06, 0.5, 0.0, 0.4, 0.5,
    ),
];

const HOLD: [CueLayer; 1] = [noise(
    Bandpass, 520.0, 340.0, 1_400.0, 500.0, 800.0, 0.14, 0.7, 0.0, 0.35, 0.3,
)];

const EXHALE: [CueLayer; 4] = [
    noise(
        Lowpass, 260.0, 130.0, 2_200.0, 380.0, 1_500.0, 0.24, 0.5, 0.0, 0.15, 0.3,
    ),
    noise(
        Bandpass, 1_300.0, 520.0, 2_400.0, 450.0, 1_600.0, 0.13, 0.5, 0.0, 0.45, 0.6,
    ),
    noise(
        Lowpass, 800.0, 240.0, 3_400.0, 900.0, 2_200.0, 0.14, 0.5, 350.0, 0.3, 0.9,
    ),
    noise(
        Bandpass, 3_200.0, 1_900.0, 3_200.0, 1_000.0, 2_000.0, 0.07, 0.4, 600.0, 0.5, 1.0,
    ),
];

// Session-end chime: a soft C-major pad (C4 + E4 + G4) that fades in and out
// without any rhythmic strike, so it never sounds like an alarm.
const END_CHIME: [CueLayer; 3] = [chime_tone(261.63), chime_tone(329.63), chime_tone(392.0)];

/// The reference shape of a cue, before any stretching.
pub fn reference_sound(cue: AudioCue) -> &'static [CueLayer] {
    match cue {
        AudioCue::Inhale => &INHALE,
        AudioCue::Hold => &HOLD,
        AudioCue::Exhale => &EXHALE,
    }
}

/// The one-shot chime played when a session completes naturally.
pub fn end_chime() -> &'static [CueLayer] {
    &END_CHIME
}

/// The cue to play when the displayed phase label changes, if any. A cue
/// fires only on a change to a known breathing phase.
pub fn audio_cue_for_transition(previous_label: Option<&str>, label: &str) -> Option<AudioCue> {
    if previous_label == Some(label) {
        return None;
    }
    match label {
        "Inhale" => Some(AudioCue::Inhale),
        "Exhale" => Some(AudioCue::Exhale),
        "Hold" => Some(AudioCue::Hold),
        _ => None,
    }
}

// Share of the phase a stretched cue spans. The inhale stops a little short
// so the swell settles before the next cue; the exhale runs out to the end.
// The hold is a single lap and keeps its own length.
fn phase_fill(cue: AudioCue) -> Option<f64> {
    match cue {
        AudioCue::Inhale => Some(0.9),
        AudioCue::Hold => None,
        AudioCue::Exhale => Some(1.0),
    }
}

// A wave squeezed under a couple of seconds turns into a click and one
// dragged out past a quarter minute stops reading as a wave, so the span is
// held between these whatever the phase length.
pub const MIN_CUE_SPAN_MS: f64 = 1_800.0;
pub const MAX_CUE_SPAN_MS: f64 = 16_000.0;

/// Time from the start of a sound to the end of its last layer.
pub fn cue_span_ms(sound: &[CueLayer]) -> f64 {
    sound
        .iter()
        .map(|layer| layer.offset_ms() + layer.duration_ms())
        .fold(f64::NEG_INFINITY, f64::max)
}

/// With a positive phase length, the inhale and exhale are scaled in time to
/// span that phase; otherwise the reference shape is returned.
pub fn sound_for_cue(cue: AudioCue, phase_seconds: Option<f64>) -> Vec<CueLayer> {
    let sound = reference_sound(cue);
    // Zero, negative and NaN lengths keep the reference shape.
    let (Some(fill), Some(seconds)) = (
        phase_fill(cue),
        phase_seconds.filter(|seconds| *seconds > 0.0),
    ) else {
        return sound.to_vec();
    };
    let span = (seconds.min(1e6) * 1_000.0 * fill).clamp(MIN_CUE_SPAN_MS, MAX_CUE_SPAN_MS);
    let scale = span / cue_span_ms(sound);
    sound
        .iter()
        .map(|layer| layer.scaled_in_time(scale))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PHASE_LENGTHS: [Option<f64>; 13] = [
        None,
        Some(1.0),
        Some(2.0),
        Some(4.0),
        Some(5.0),
        Some(7.0),
        Some(8.0),
        Some(30.0),
        Some(3_600.0),
        Some(4_294_967_295.0),
        Some(0.0),
        Some(f64::NAN),
        Some(f64::INFINITY),
    ];

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < 1e-6,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn transitions_fire_only_on_a_change_to_a_breathing_phase() {
        let labels = [None, Some("Inhale"), Some("Hold"), Some("Exhale"), Some("")];
        for previous in labels {
            for next in ["Inhale", "Hold", "Exhale", "", "Paused", "Unknown"] {
                let cue = audio_cue_for_transition(previous, next);
                let valid = matches!(next, "Inhale" | "Hold" | "Exhale");
                if previous == Some(next) || !valid {
                    assert_eq!(cue, None, "{previous:?} -> {next}");
                } else {
                    assert_eq!(
                        cue.map(AudioCue::name),
                        Some(next.to_lowercase()).as_deref()
                    );
                }
            }
        }
    }

    #[test]
    fn both_holds_share_the_hold_cue() {
        assert_eq!(AudioCue::for_phase(PhaseKind::HoldFull), AudioCue::Hold);
        assert_eq!(AudioCue::for_phase(PhaseKind::HoldEmpty), AudioCue::Hold);
        assert_eq!(AudioCue::for_phase(PhaseKind::Inhale), AudioCue::Inhale);
        assert_eq!(AudioCue::for_phase(PhaseKind::Exhale), AudioCue::Exhale);
        for cue in AudioCue::ALL {
            assert_eq!(AudioCue::from_name(cue.name()), Some(cue));
        }
        assert_eq!(AudioCue::from_name("chime"), None);
    }

    // Invariant F4: envelope safety holds for every cue at any phase length
    // and for the end chime.
    #[test]
    fn every_layer_has_safe_envelopes_at_any_phase_length() {
        for cue in AudioCue::ALL {
            for seconds in PHASE_LENGTHS {
                for layer in sound_for_cue(cue, seconds) {
                    assert!(matches!(layer, CueLayer::Noise(_)));
                    assert!(layer.attack_ms() > 0.0);
                    assert!(layer.release_ms() > 0.0);
                    assert!(
                        layer.attack_ms() + layer.release_ms() <= layer.duration_ms() + 1e-9,
                        "{cue:?} at {seconds:?}: {layer:?}"
                    );
                    assert!(layer.gain() > 0.0 && layer.gain() <= 0.4);
                    if let CueLayer::Noise(noise) = layer {
                        assert!((0.0..=1.0).contains(&noise.space));
                        assert!((0.0..=1.0).contains(&noise.drift));
                    }
                }
            }
        }
        for layer in end_chime() {
            assert!(matches!(layer, CueLayer::Tone(_)));
            assert!(layer.attack_ms() > 0.0 && layer.release_ms() > 0.0);
            assert!(layer.attack_ms() + layer.release_ms() <= layer.duration_ms());
            assert!(layer.gain() > 0.0 && layer.gain() <= 0.1);
        }
    }

    #[test]
    fn inhale_and_exhale_stretch_to_the_phase_while_the_hold_stays_one_lap() {
        assert_close(
            cue_span_ms(&sound_for_cue(AudioCue::Exhale, Some(8.0))),
            8_000.0,
        );
        assert_close(
            cue_span_ms(&sound_for_cue(AudioCue::Inhale, Some(5.0))),
            4_500.0,
        );
        assert_eq!(
            sound_for_cue(AudioCue::Hold, Some(7.0)),
            reference_sound(AudioCue::Hold)
        );

        let reference = reference_sound(AudioCue::Exhale);
        let stretched = sound_for_cue(AudioCue::Exhale, Some(8.0));
        let scale = 8_000.0 / cue_span_ms(reference);
        assert_eq!(stretched.len(), reference.len());
        for (layer, base) in stretched.iter().zip(reference) {
            assert_close(layer.duration_ms(), base.duration_ms() * scale);
            assert_close(layer.attack_ms(), base.attack_ms() * scale);
            assert_close(layer.release_ms(), base.release_ms() * scale);
            assert_close(layer.offset_ms(), base.offset_ms() * scale);
            assert_eq!(layer.gain(), base.gain());
        }
    }

    #[test]
    fn stretched_cues_stay_within_the_span_limits() {
        for cue in [AudioCue::Inhale, AudioCue::Exhale] {
            assert_close(cue_span_ms(&sound_for_cue(cue, Some(1.0))), MIN_CUE_SPAN_MS);
            assert_close(
                cue_span_ms(&sound_for_cue(cue, Some(60.0))),
                MAX_CUE_SPAN_MS,
            );
            assert_close(
                cue_span_ms(&sound_for_cue(cue, Some(f64::INFINITY))),
                MAX_CUE_SPAN_MS,
            );
            for invalid in [0.0, -3.0, f64::NAN] {
                assert_eq!(sound_for_cue(cue, Some(invalid)), reference_sound(cue));
            }
        }
    }
}
