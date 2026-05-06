use crate::patterns::PhaseKind;

pub fn phase_label(kind: PhaseKind) -> &'static str {
    match kind {
        PhaseKind::Inhale => "Inhale",
        PhaseKind::Hold => "Hold",
        PhaseKind::Exhale => "Exhale",
    }
}

pub fn bar_width(elapsed_seconds: u64, total_seconds: u64, total_width: usize) -> usize {
    if total_seconds == 0 {
        return total_width;
    }

    let elapsed_seconds = elapsed_seconds.min(total_seconds);
    ((elapsed_seconds as f64 / total_seconds as f64) * total_width as f64).round() as usize
}

pub fn phase_bar_width(
    kind: PhaseKind,
    elapsed_seconds: u64,
    total_seconds: u64,
    total_width: usize,
) -> usize {
    match kind {
        PhaseKind::Inhale => bar_width(elapsed_seconds, total_seconds, total_width),
        PhaseKind::Hold => total_width,
        PhaseKind::Exhale => total_width - bar_width(elapsed_seconds, total_seconds, total_width),
    }
}

pub fn progress_bar(width: usize, filled: usize) -> String {
    let filled = filled.min(width);
    format!("{}{}", "#".repeat(filled), "-".repeat(width - filled))
}

pub fn phase_progress_bar(
    kind: PhaseKind,
    elapsed_seconds: u64,
    total_seconds: u64,
    total_width: usize,
) -> String {
    if kind == PhaseKind::Hold {
        return hold_ripple_bar(elapsed_seconds, total_width);
    }

    progress_bar(
        total_width,
        phase_bar_width(kind, elapsed_seconds, total_seconds, total_width),
    )
}

fn hold_ripple_bar(elapsed_seconds: u64, total_width: usize) -> String {
    let wave = match elapsed_seconds % 4 {
        0 => 0,
        1 | 3 => 2,
        _ => 4,
    }
    .min(total_width);

    let left_hashes = (total_width - wave) / 2;
    let right_hashes = total_width - wave - left_hashes;

    format!(
        "{}{}{}",
        "#".repeat(left_hashes),
        "*".repeat(wave),
        "#".repeat(right_hashes)
    )
}
