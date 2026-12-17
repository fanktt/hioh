use crate::patterns::PhaseKind;

const BASE_DENSITY: f64 = 5.0 / 7.0;
const FULL_DENSITY: f64 = 1.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Forward,
    Backward,
}

pub fn phase_label(kind: PhaseKind) -> &'static str {
    match kind {
        PhaseKind::Inhale => "Inhale",
        PhaseKind::HoldFull => "Hold",
        PhaseKind::Exhale => "Exhale",
        PhaseKind::HoldEmpty => "Hold",
    }
}

pub fn phase_accessible_label(kind: PhaseKind) -> &'static str {
    match kind {
        PhaseKind::Inhale => "Inhale",
        PhaseKind::HoldFull => "Hold after inhale",
        PhaseKind::Exhale => "Exhale",
        PhaseKind::HoldEmpty => "Hold after exhale",
    }
}

fn ease_in(t: f64) -> f64 {
    t * t
}

fn ease_out(t: f64) -> f64 {
    1.0 - (1.0 - t) * (1.0 - t)
}

// Deterministic pseudo-random [0, 1] from two floats.
fn hash2d(x: f64, y: f64) -> f64 {
    let n = (x * 127.1 + y * 311.7).sin() * 43758.5453123;
    n.fract().abs()
}

// Pick a Braille character with exactly `target_dots` lit, chosen
// deterministically from (pos, progress) so it shimmers in place.
fn braille_char(density: f64, pos: usize, progress: f64) -> char {
    let target = (density.clamp(0.0, 1.0) * 8.0).round() as u32;
    let target = target.min(8);

    if target == 0 {
        return ' ';
    }
    if target == 8 {
        return '⣿';
    }

    // Seed a tiny LCG from position + progress.
    let seed = (hash2d(progress * 7.3, pos as f64 * 2.7) * 1_000_000_000.0) as u64;
    let mut rng = seed;

    // Fisher-Yates shuffle of dot indices [0..7].
    let mut order: [u32; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
    for i in (1..8).rev() {
        rng = rng.wrapping_mul(1103515245).wrapping_add(12345);
        let j = (rng % (i as u64 + 1)) as usize;
        order.swap(i, j);
    }

    let mut mask: u32 = 0;
    for dot in order.iter().take(target as usize) {
        mask |= 1u32 << dot;
    }

    char::from_u32(0x2800 + mask).unwrap_or(' ')
}

// Fixed-position faint twinkles that live in empty cells.
// They are the "background stars" of the progress bar.
fn background_twinkle(pos: f64, progress: f64) -> f64 {
    // Only ~18% of cells carry a background dot.
    if hash2d(pos, 99.0) < 0.36 {
        return 0.0;
    }

    // Each dot breathes at its own slow, independent frequency.
    let speed = 0.3 + hash2d(pos, 3.1) * 0.8;
    let phase = hash2d(pos, 7.7) * std::f64::consts::TAU;
    let t = progress * speed * 2.0 + phase;
    let raw = t.sin().max(0.0);
    raw * 0.15
}

fn slow_progress(progress: f64, steps: u32) -> f64 {
    (progress * steps as f64).floor() / steps as f64
}

// Fade factor: 0 at boundaries, 1 at midpoint — keeps edges exact.
fn organic_fade(progress: f64) -> f64 {
    (progress * (1.0 - progress) * 4.0).clamp(0.0, 1.0)
}

fn organic_inhale(progress: f64, total_width: usize) -> String {
    let t = ease_in(progress);
    let base_fill = t * total_width as f64;
    let fade = organic_fade(progress);

    (0..total_width)
        .map(|i| {
            let pos = i as f64;
            let sp = slow_progress(progress, 3);
            let wobble = (progress * 0.5 + pos * 0.5).sin() * 0.5 * fade;
            let jitter = hash2d(sp, pos * 2.3) * 0.5 * fade;
            let edge = base_fill + wobble + jitter;
            let dist = edge - pos;

            if dist >= 1.0 {
                braille_char(FULL_DENSITY, i, sp)
            } else {
                // Partial or empty cell: static background dots — fixed density AND
                // fixed Braille seed so dot arrangement never changes between frames.
                let fill = dist.clamp(0.0, 1.0);
                let density = fill.max(background_twinkle(pos, 0.0));
                braille_char(density, i, 0.0)
            }
        })
        .collect()
}

fn organic_exhale(progress: f64, total_width: usize) -> String {
    let t = ease_out(1.0 - progress);
    let base_fill = t * total_width as f64;
    let fade = organic_fade(progress);

    (0..total_width)
        .map(|i| {
            let pos = i as f64;
            let sp = slow_progress(progress, 3);
            let wobble = (progress * 0.5 + pos * 0.4).sin() * 0.5 * fade;
            let dissolve = hash2d(sp, pos * 3.1) * 0.8 * fade;
            let edge = base_fill + wobble;
            let dist = edge - pos - dissolve;

            if dist >= 1.0 {
                braille_char(FULL_DENSITY, i, sp)
            } else {
                // Partial or empty cell: static background dots — fixed density AND
                // fixed Braille seed so dot arrangement never changes between frames.
                let fill = dist.clamp(0.0, 1.0);
                let density = fill.max(background_twinkle(pos, 0.0));
                braille_char(density, i, 0.0)
            }
        })
        .collect()
}

fn hold_wave(progress: f64) -> f64 {
    1.0 - ((progress * 1.5 % 2.0) - 1.0).abs()
}

fn hold_wave_slow(progress: f64) -> f64 {
    1.0 - ((progress * 0.8 % 2.0) - 1.0).abs()
}

fn heartbeat(progress: f64) -> f64 {
    let beat = (progress * 2.0 % 1.0) * std::f64::consts::TAU;
    beat.sin().max(0.0).powi(2)
}

fn hold_full_ripple(progress: f64, total_width: usize) -> String {
    let sp = slow_progress(progress, 3);
    let wave = hold_wave(progress);
    let wave2 = hold_wave_slow(progress);
    let pulse = heartbeat(progress);
    let center = (total_width as f64 - 1.0) / 2.0;
    let half_width = total_width as f64 / 2.0;

    (0..total_width)
        .map(|i| {
            let dist = (i as f64 - center).abs() / half_width;
            let ripple = (wave - dist).max(0.0);
            let ripple2 = (wave2 - dist * 0.7).max(0.0) * 0.5;
            let combined = (ripple + ripple2).min(1.0);
            let density = FULL_DENSITY - (FULL_DENSITY - BASE_DENSITY) * combined - pulse * 0.08;
            braille_char(density.clamp(0.0, 1.0), i, sp)
        })
        .collect()
}

fn hold_empty_rest(progress: f64, total_width: usize) -> String {
    // During HoldEmpty the empty-area blocks animate at a gentle pace
    // (6 discrete steps per phase) so they move without being frantic.
    let hp = slow_progress(progress, 6);
    (0..total_width)
        .map(|i| {
            let pos = i as f64;
            braille_char(background_twinkle(pos, hp), i, hp)
        })
        .collect()
}

// Hosts may pass progress outside [0, 1] or NaN; squaring a negative value
// would render an inverted bar and NaN would blank a hold, so clamp first.
fn sanitize_progress(progress: f64) -> f64 {
    if progress.is_nan() {
        0.0
    } else {
        progress.clamp(0.0, 1.0)
    }
}

pub fn phase_progress_bar(
    kind: PhaseKind,
    progress: f64,
    total_width: usize,
    direction: Direction,
) -> String {
    let progress = sanitize_progress(progress);
    let bar = match kind {
        PhaseKind::Inhale => organic_inhale(progress, total_width),
        PhaseKind::Exhale => organic_exhale(progress, total_width),
        PhaseKind::HoldFull => hold_full_ripple(progress, total_width),
        PhaseKind::HoldEmpty => hold_empty_rest(progress, total_width),
    };
    if direction == Direction::Backward && matches!(kind, PhaseKind::Inhale | PhaseKind::Exhale) {
        bar.chars().rev().collect()
    } else {
        bar
    }
}

pub fn phase_plain_progress_bar(
    kind: PhaseKind,
    progress: f64,
    total_width: usize,
    direction: Direction,
) -> String {
    let progress = sanitize_progress(progress);
    let fill = match kind {
        PhaseKind::Inhale => progress,
        PhaseKind::Exhale => 1.0 - progress,
        PhaseKind::HoldFull => 1.0,
        PhaseKind::HoldEmpty => 0.0,
    };
    let filled = (fill.clamp(0.0, 1.0) * total_width as f64).round() as usize;
    let filled = filled.min(total_width);
    let bar = format!(
        "{}{}",
        "#".repeat(filled),
        "-".repeat(total_width.saturating_sub(filled))
    );

    if direction == Direction::Backward && matches!(kind, PhaseKind::Inhale | PhaseKind::Exhale) {
        bar.chars().rev().collect()
    } else {
        bar
    }
}
