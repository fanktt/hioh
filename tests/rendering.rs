use hioh::patterns::PhaseKind;
use hioh::rendering::{Direction, phase_label, phase_progress_bar};

#[test]
fn phase_labels_are_human_readable() {
    assert_eq!(phase_label(PhaseKind::Inhale), "Inhale");
    assert_eq!(phase_label(PhaseKind::HoldFull), "Hold");
    assert_eq!(phase_label(PhaseKind::HoldEmpty), "Hold");
    assert_eq!(phase_label(PhaseKind::Exhale), "Exhale");
}

#[test]
fn inhale_is_empty_at_start_and_full_at_end() {
    let empty = phase_progress_bar(PhaseKind::Inhale, 0.0, 8, Direction::Forward);
    assert_eq!(empty.chars().count(), 8);
    assert!(
        empty.chars().all(|c| c == ' '),
        "inhale at 0.0 should be empty, got: {empty}"
    );

    let full = phase_progress_bar(PhaseKind::Inhale, 1.0, 8, Direction::Forward);
    assert_eq!(full, "⣿⣿⣿⣿⣿⣿⣿⣿".to_string());
}

#[test]
fn exhale_is_full_at_start_and_empty_at_end() {
    let full = phase_progress_bar(PhaseKind::Exhale, 0.0, 8, Direction::Forward);
    assert_eq!(full, "⣿⣿⣿⣿⣿⣿⣿⣿".to_string());

    let empty = phase_progress_bar(PhaseKind::Exhale, 1.0, 8, Direction::Forward);
    assert_eq!(empty.chars().count(), 8);
    assert!(
        empty.chars().all(|c| c == ' '),
        "exhale at 1.0 should be empty, got: {empty}"
    );
}

#[test]
fn inhale_accelerates_so_midpoint_is_less_than_half() {
    let bar = phase_progress_bar(PhaseKind::Inhale, 0.5, 10, Direction::Forward);
    let non_space = bar.chars().filter(|&c| c != ' ').count();
    assert!(
        non_space < 5,
        "ease-in inhale at 0.5 should be less than half filled, got {non_space}/10 in: {bar}"
    );
}

#[test]
fn exhale_easing_is_fast_at_start() {
    let bar = phase_progress_bar(PhaseKind::Exhale, 0.5, 10, Direction::Forward);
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
            (PhaseKind::HoldFull, 0.0),
            (PhaseKind::HoldFull, 0.25),
            (PhaseKind::HoldFull, 0.5),
            (PhaseKind::HoldEmpty, 0.0),
            (PhaseKind::HoldEmpty, 0.25),
            (PhaseKind::HoldEmpty, 0.5),
        ] {
            let bar = phase_progress_bar(kind, progress, width, Direction::Forward);
            assert_eq!(
                bar.chars().count(),
                width,
                "bar should have {width} chars for {kind:?} at {progress}, got: {bar}"
            );
        }
    }
}

#[test]
fn hold_full_is_dense_at_rest() {
    let bar = phase_progress_bar(PhaseKind::HoldFull, 0.0, 8, Direction::Forward);
    assert!(
        bar.chars().all(|c| c == '⣿'),
        "HoldFull at rest should be all ⣿, got: {bar}"
    );
}

#[test]
fn hold_empty_is_sparse_at_rest() {
    let bar = phase_progress_bar(PhaseKind::HoldEmpty, 0.0, 8, Direction::Forward);
    // Each cell should have 0–2 dots lit (low density).
    let max_dots: u32 = bar
        .chars()
        .map(|c| {
            let mask = c as u32 - 0x2800;
            mask.count_ones()
        })
        .max()
        .unwrap_or(0);
    assert!(
        max_dots <= 2,
        "HoldEmpty at rest should be sparse (<=2 dots), got max {max_dots} in: {bar}"
    );
}

#[test]
fn hold_full_ripple_dips_at_center_on_peak() {
    let bar = phase_progress_bar(PhaseKind::HoldFull, 0.25, 8, Direction::Forward);
    let chars: Vec<char> = bar.chars().collect();
    assert_eq!(
        chars[0], '⣿',
        "HoldFull peak: left edge should be ⣿, got: {bar}"
    );
    assert_eq!(
        chars[7], '⣿',
        "HoldFull peak: right edge should be ⣿, got: {bar}"
    );
    assert_ne!(
        chars[3], '⣿',
        "HoldFull peak: center-left should dip below ⣿, got: {bar}"
    );
    assert_ne!(
        chars[4], '⣿',
        "HoldFull peak: center-right should dip below ⣿, got: {bar}"
    );
}

#[test]
fn hold_empty_ripple_rises_at_center_on_peak() {
    let bar = phase_progress_bar(PhaseKind::HoldEmpty, 0.25, 8, Direction::Forward);
    let chars: Vec<char> = bar.chars().collect();
    assert_ne!(
        chars[3], '⣀',
        "HoldEmpty peak: center-left should rise above ⣀, got: {bar}"
    );
    assert_ne!(
        chars[4], '⣀',
        "HoldEmpty peak: center-right should rise above ⣀, got: {bar}"
    );
}

#[test]
fn backward_reverses_inhale_and_exhale() {
    let forward = phase_progress_bar(PhaseKind::Inhale, 0.5, 10, Direction::Forward);
    let backward = phase_progress_bar(PhaseKind::Inhale, 0.5, 10, Direction::Backward);
    assert_eq!(
        forward.chars().rev().collect::<String>(),
        backward,
        "backward inhale should be reverse of forward"
    );

    let forward_ex = phase_progress_bar(PhaseKind::Exhale, 0.5, 10, Direction::Forward);
    let backward_ex = phase_progress_bar(PhaseKind::Exhale, 0.5, 10, Direction::Backward);
    assert_eq!(
        forward_ex.chars().rev().collect::<String>(),
        backward_ex,
        "backward exhale should be reverse of forward"
    );
}

#[test]
fn backward_holds_are_symmetric() {
    let forward_full = phase_progress_bar(PhaseKind::HoldFull, 0.25, 8, Direction::Forward);
    let backward_full = phase_progress_bar(PhaseKind::HoldFull, 0.25, 8, Direction::Backward);
    assert_eq!(
        forward_full, backward_full,
        "hold phases are symmetric; direction should not matter"
    );
}
