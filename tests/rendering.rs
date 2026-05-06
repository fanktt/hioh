use ayataka::patterns::PhaseKind;
use ayataka::rendering::{phase_label, phase_progress_bar};

#[test]
fn phase_labels_are_human_readable() {
    assert_eq!(phase_label(PhaseKind::Inhale), "Inhale");
    assert_eq!(phase_label(PhaseKind::Hold), "Hold");
    assert_eq!(phase_label(PhaseKind::Exhale), "Exhale");
}

#[test]
fn inhale_is_empty_at_start_and_full_at_end() {
    let empty = phase_progress_bar(PhaseKind::Inhale, 0.0, 8);
    assert_eq!(empty.chars().count(), 8);
    assert!(
        empty.chars().all(|c| c == ' '),
        "inhale at 0.0 should be empty, got: {empty}"
    );

    let full = phase_progress_bar(PhaseKind::Inhale, 1.0, 8);
    assert_eq!(full, "⣿⣿⣿⣿⣿⣿⣿⣿".to_string());
}

#[test]
fn exhale_is_full_at_start_and_empty_at_end() {
    let full = phase_progress_bar(PhaseKind::Exhale, 0.0, 8);
    assert_eq!(full, "⣿⣿⣿⣿⣿⣿⣿⣿".to_string());

    let empty = phase_progress_bar(PhaseKind::Exhale, 1.0, 8);
    assert_eq!(empty.chars().count(), 8);
    assert!(
        empty.chars().all(|c| c == ' '),
        "exhale at 1.0 should be empty, got: {empty}"
    );
}

#[test]
fn inhale_easing_is_slow_at_start() {
    // ease_in: at progress=0.5 visual fill = 0.25 * width, so fewer than half the chars are non-space
    let bar = phase_progress_bar(PhaseKind::Inhale, 0.5, 10);
    let non_space = bar.chars().filter(|&c| c != ' ').count();
    assert!(
        non_space < 5,
        "ease_in at 0.5 should be less than half filled, got {non_space}/10 in: {bar}"
    );
}

#[test]
fn exhale_easing_is_fast_at_start() {
    // ease_out: at progress=0.5 visual fill = 0.75 * width, so more than half the chars are non-space
    let bar = phase_progress_bar(PhaseKind::Exhale, 0.5, 10);
    let non_space = bar.chars().filter(|&c| c != ' ').count();
    assert!(
        non_space > 5,
        "ease_out at 0.5 should be more than half filled, got {non_space}/10 in: {bar}"
    );
}

#[test]
fn bar_length_always_equals_total_width() {
    for width in [1, 8, 16, 32] {
        for (kind, progress) in [
            (PhaseKind::Inhale, 0.0),
            (PhaseKind::Inhale, 0.5),
            (PhaseKind::Inhale, 1.0),
            (PhaseKind::Exhale, 0.0),
            (PhaseKind::Exhale, 0.5),
            (PhaseKind::Exhale, 1.0),
            (PhaseKind::Hold, 0.0),
            (PhaseKind::Hold, 0.25),
            (PhaseKind::Hold, 0.5),
        ] {
            let bar = phase_progress_bar(kind, progress, width);
            assert_eq!(
                bar.chars().count(),
                width,
                "bar should have {width} chars for {kind:?} at {progress}, got: {bar}"
            );
        }
    }
}

#[test]
fn hold_ripple_is_uniform_at_rest() {
    // progress=0.0 → wave=0.0 → all cells at BASE_DENSITY → ⣶
    let bar = phase_progress_bar(PhaseKind::Hold, 0.0, 8);
    assert!(
        bar.chars().all(|c| c == '⣶'),
        "hold at rest (progress=0.0) should be uniform ⣶, got: {bar}"
    );
}

#[test]
fn hold_ripple_center_is_denser_than_edges_at_peak() {
    // progress=0.25 → wave=1.0 (peak)
    let bar = phase_progress_bar(PhaseKind::Hold, 0.25, 8);
    let chars: Vec<char> = bar.chars().collect();
    // Center cells (3 and 4) should be ⣿
    assert_eq!(chars[3], '⣿', "center-left should be ⣿ at peak, got: {bar}");
    assert_eq!(
        chars[4], '⣿',
        "center-right should be ⣿ at peak, got: {bar}"
    );
    // Edge cells should not be ⣿
    assert_ne!(
        chars[0], '⣿',
        "left edge should not be ⣿ at peak, got: {bar}"
    );
    assert_ne!(
        chars[7], '⣿',
        "right edge should not be ⣿ at peak, got: {bar}"
    );
}
