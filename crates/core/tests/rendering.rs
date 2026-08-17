use hioh_core::{
    Direction, PhaseKind, phase_accessible_label, phase_plain_progress_bar, phase_progress_bar,
};

#[test]
fn rendering_is_fixed_width_and_direction_aware() {
    let forward = phase_progress_bar(PhaseKind::Inhale, 0.5, 8, Direction::Forward);
    let backward = phase_progress_bar(PhaseKind::Inhale, 0.5, 8, Direction::Backward);

    assert_eq!(forward.chars().count(), 8);
    assert_eq!(backward, forward.chars().rev().collect::<String>());
}

#[test]
fn rendering_is_deterministic_for_the_same_inputs() {
    let first = phase_progress_bar(PhaseKind::HoldFull, 0.25, 16, Direction::Forward);
    let second = phase_progress_bar(PhaseKind::HoldFull, 0.25, 16, Direction::Forward);

    assert_eq!(first, second);
}

#[test]
fn rendering_preserves_accessible_labels_and_plain_output() {
    assert_eq!(
        phase_accessible_label(PhaseKind::HoldFull),
        "Hold after inhale"
    );
    assert_eq!(
        phase_accessible_label(PhaseKind::HoldEmpty),
        "Hold after exhale"
    );
    assert_eq!(
        phase_plain_progress_bar(PhaseKind::Inhale, 0.5, 8, Direction::Forward),
        "####----"
    );
}
