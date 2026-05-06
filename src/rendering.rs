use crate::patterns::PhaseKind;

const BRAILLE: [char; 8] = [' ', '⣀', '⣄', '⣤', '⣦', '⣶', '⣷', '⣿'];
const BASE_DENSITY: f64 = 5.0 / 7.0; // ⣶ — the "resting" density for Hold

pub fn phase_label(kind: PhaseKind) -> &'static str {
    match kind {
        PhaseKind::Inhale => "Inhale",
        PhaseKind::Hold => "Hold",
        PhaseKind::Exhale => "Exhale",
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

fn hold_braille_ripple(progress: f64, total_width: usize) -> String {
    // Triangle wave: 0→1→0→1 with period = 25% of phase duration
    let wave = 1.0 - ((progress * 4.0 % 2.0) - 1.0).abs();
    let center = (total_width as f64 - 1.0) / 2.0;
    let half_width = total_width as f64 / 2.0;
    (0..total_width)
        .map(|i| {
            let dist = (i as f64 - center).abs() / half_width;
            let ripple = (wave - dist).max(0.0);
            braille_char(BASE_DENSITY + (1.0 - BASE_DENSITY) * ripple)
        })
        .collect()
}

pub fn phase_progress_bar(kind: PhaseKind, progress: f64, total_width: usize) -> String {
    match kind {
        PhaseKind::Inhale => braille_bar(ease_in(progress), total_width),
        PhaseKind::Exhale => braille_bar(ease_out(1.0 - progress), total_width),
        PhaseKind::Hold => hold_braille_ripple(progress, total_width),
    }
}
