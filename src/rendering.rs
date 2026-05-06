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

pub fn progress_bar(width: usize, filled: usize) -> String {
    let filled = filled.min(width);
    format!("{}{}", "#".repeat(filled), "-".repeat(width - filled))
}
