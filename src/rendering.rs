use crate::patterns::PhaseKind;

const BRAILLE: [char; 8] = [' ', '⣀', '⣄', '⣤', '⣦', '⣶', '⣷', '⣿'];
const BASE_DENSITY: f64 = 5.0 / 7.0;
const FULL_DENSITY: f64 = 1.0;
const EMPTY_DENSITY: f64 = 1.0 / 7.0;

pub fn phase_label(kind: PhaseKind) -> &'static str {
    match kind {
        PhaseKind::Inhale => "Inhale",
        PhaseKind::HoldFull => "Hold",
        PhaseKind::Exhale => "Exhale",
        PhaseKind::HoldEmpty => "Hold",
    }
}

fn ease_in(t: f64) -> f64 {
    t * t
}

fn ease_out(t: f64) -> f64 {
    1.0 - (1.0 - t) * (1.0 - t)
}

fn braille_char(density: f64) -> char {
    let idx = ((density.clamp(0.0, 1.0) * 7.0).round() as usize).min(7);
    BRAILLE[idx]
}

fn braille_bar(progress: f64, total_width: usize) -> String {
    let fill = progress.clamp(0.0, 1.0) * total_width as f64;
    (0..total_width)
        .map(|i| braille_char((fill - i as f64).clamp(0.0, 1.0)))
        .collect()
}

fn hold_wave(progress: f64) -> f64 {
    1.0 - ((progress * 4.0 % 2.0) - 1.0).abs()
}

fn hold_full_ripple(progress: f64, total_width: usize) -> String {
    let wave = hold_wave(progress);
    let center = (total_width as f64 - 1.0) / 2.0;
    let half_width = total_width as f64 / 2.0;
    (0..total_width)
        .map(|i| {
            let dist = (i as f64 - center).abs() / half_width;
            let ripple = (wave - dist).max(0.0);
            braille_char(FULL_DENSITY - (FULL_DENSITY - BASE_DENSITY) * ripple)
        })
        .collect()
}

fn hold_empty_ripple(progress: f64, total_width: usize) -> String {
    let wave = hold_wave(progress);
    let center = (total_width as f64 - 1.0) / 2.0;
    let half_width = total_width as f64 / 2.0;
    (0..total_width)
        .map(|i| {
            let dist = (i as f64 - center).abs() / half_width;
            let ripple = (wave - dist).max(0.0);
            braille_char(EMPTY_DENSITY + (BASE_DENSITY - EMPTY_DENSITY) * ripple)
        })
        .collect()
}

pub fn phase_progress_bar(kind: PhaseKind, progress: f64, total_width: usize) -> String {
    match kind {
        PhaseKind::Inhale => braille_bar(ease_in(progress), total_width),
        PhaseKind::Exhale => braille_bar(ease_out(1.0 - progress), total_width),
        PhaseKind::HoldFull => hold_full_ripple(progress, total_width),
        PhaseKind::HoldEmpty => hold_empty_ripple(progress, total_width),
    }
}
