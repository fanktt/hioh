use hioh::patterns::PhaseKind;
use hioh::rendering::{
    Direction, phase_accessible_label, phase_label, phase_plain_progress_bar, phase_progress_bar,
};

#[test]
fn phase_labels_are_human_readable() {
    assert_eq!(phase_label(PhaseKind::Inhale), "Inhale");
    assert_eq!(phase_label(PhaseKind::HoldFull), "Hold");
    assert_eq!(phase_label(PhaseKind::HoldEmpty), "Hold");
    assert_eq!(phase_label(PhaseKind::Exhale), "Exhale");
}

#[test]
fn accessible_phase_labels_distinguish_hold_state() {
    assert_eq!(phase_accessible_label(PhaseKind::Inhale), "Inhale");
    assert_eq!(
        phase_accessible_label(PhaseKind::HoldFull),
        "Hold after inhale"
    );
    assert_eq!(
        phase_accessible_label(PhaseKind::HoldEmpty),
        "Hold after exhale"
    );
    assert_eq!(phase_accessible_label(PhaseKind::Exhale), "Exhale");
}

#[test]
fn plain_progress_bar_uses_ascii_and_fixed_width() {
    assert_eq!(
        phase_plain_progress_bar(PhaseKind::Inhale, 0.5, 8, Direction::Forward),
        "####----"
    );
    assert_eq!(
        phase_plain_progress_bar(PhaseKind::Exhale, 0.25, 8, Direction::Forward),
        "######--"
    );
    assert_eq!(
        phase_plain_progress_bar(PhaseKind::HoldFull, 0.5, 8, Direction::Forward),
        "########"
    );
    assert_eq!(
        phase_plain_progress_bar(PhaseKind::HoldEmpty, 0.5, 8, Direction::Forward),
        "--------"
    );
}

#[test]
fn plain_progress_bar_reverses_inhale_and_exhale_only() {
    let forward = phase_plain_progress_bar(PhaseKind::Inhale, 0.25, 8, Direction::Forward);
    let backward = phase_plain_progress_bar(PhaseKind::Inhale, 0.25, 8, Direction::Backward);
    assert_eq!(forward, "##------");
    assert_eq!(backward, "------##");

    let forward_hold = phase_plain_progress_bar(PhaseKind::HoldFull, 0.5, 8, Direction::Forward);
    let backward_hold = phase_plain_progress_bar(PhaseKind::HoldFull, 0.5, 8, Direction::Backward);
    assert_eq!(forward_hold, backward_hold);
}

#[test]
fn inhale_is_sparse_at_start_and_full_at_end() {
    // Background stars are always present in empty cells.
    let sparse = phase_progress_bar(PhaseKind::Inhale, 0.0, 8, Direction::Forward);
    assert_eq!(sparse.chars().count(), 8);
    let max_dots: u32 = sparse
        .chars()
        .map(|c| {
            let mask = if c == ' ' { 0 } else { c as u32 - 0x2800 };
            mask.count_ones()
        })
        .max()
        .unwrap_or(0);
    assert!(
        max_dots <= 2,
        "inhale at 0.0 should show sparse background, got max {max_dots} in: {sparse}"
    );

    let full = phase_progress_bar(PhaseKind::Inhale, 1.0, 8, Direction::Forward);
    assert_eq!(full, "⣿⣿⣿⣿⣿⣿⣿⣿".to_string());
}

#[test]
fn exhale_is_full_at_start_and_sparse_at_end() {
    let full = phase_progress_bar(PhaseKind::Exhale, 0.0, 8, Direction::Forward);
    assert_eq!(full, "⣿⣿⣿⣿⣿⣿⣿⣿".to_string());

    // Near the end, a few residual dots remain so the transition into
    // hold_empty is continuous rather than blank-then-dots.
    let end = phase_progress_bar(PhaseKind::Exhale, 1.0, 8, Direction::Forward);
    assert_eq!(end.chars().count(), 8);
    let max_dots: u32 = end
        .chars()
        .map(|c| {
            let mask = if c == ' ' { 0 } else { c as u32 - 0x2800 };
            mask.count_ones()
        })
        .max()
        .unwrap_or(0);
    assert!(
        max_dots <= 2,
        "exhale at 1.0 should be sparse (<=2 dots), got max {max_dots} in: {end}"
    );
}

#[test]
fn inhale_accelerates_so_midpoint_is_less_than_half() {
    let bar = phase_progress_bar(PhaseKind::Inhale, 0.5, 10, Direction::Forward);
    // Count cells with >=5 dots (dense fill). Background stars only have 1–2 dots.
    let dense_cells = bar
        .chars()
        .filter(|&c| {
            let mask = if c == ' ' { 0 } else { c as u32 - 0x2800 };
            mask.count_ones() >= 5
        })
        .count();
    assert!(
        dense_cells < 5,
        "ease-in inhale at 0.5 should have <5 dense cells, got {dense_cells}/10 in: {bar}"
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
fn filled_inhale_and_exhale_cells_render_heavy() {
    let inhale = phase_progress_bar(PhaseKind::Inhale, 0.75, 8, Direction::Forward);
    for c in inhale.chars().take(3) {
        assert!(
            c == '⣿',
            "filled inhale cells should be heavy, got: {inhale}"
        );
    }

    let exhale = phase_progress_bar(PhaseKind::Exhale, 0.25, 8, Direction::Forward);
    for c in exhale.chars().take(6) {
        assert!(
            c == '⣿',
            "filled exhale cells should be heavy, got: {exhale}"
        );
    }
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
            let mask = if c == ' ' { 0 } else { c as u32 - 0x2800 };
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
fn hold_empty_stays_sparse_without_center_cluster() {
    // No ripple, no pulse — just scattered faint twinkles.
    // At every moment the bar should remain very sparse everywhere.
    for progress in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let bar = phase_progress_bar(PhaseKind::HoldEmpty, progress, 16, Direction::Forward);
        let max_dots: u32 = bar
            .chars()
            .map(|c| {
                let mask = if c == ' ' { 0 } else { c as u32 - 0x2800 };
                mask.count_ones()
            })
            .max()
            .unwrap_or(0);
        assert!(
            max_dots <= 2,
            "HoldEmpty should stay sparse at {progress}, got max {max_dots} dots in: {bar}"
        );
    }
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
