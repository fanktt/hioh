use hioh::patterns::{Pattern, PhaseKind};

#[test]
fn equal_pattern_uses_same_duration_for_inhale_and_exhale() {
    let pattern = Pattern::equal(4);

    assert_eq!(pattern.name(), "equal");
    assert_eq!(pattern.display_name(), "Equal");
    assert_eq!(
        pattern.phase_kinds(),
        vec![PhaseKind::Inhale, PhaseKind::Exhale]
    );
    assert_eq!(pattern.phase_seconds(), vec![4, 4]);
}

#[test]
fn four_seven_eight_pattern_uses_expected_sequence() {
    let pattern = Pattern::four_seven_eight();

    assert_eq!(pattern.name(), "478");
    assert_eq!(pattern.display_name(), "4-7-8");
    assert_eq!(
        pattern.phase_kinds(),
        vec![PhaseKind::Inhale, PhaseKind::HoldFull, PhaseKind::Exhale]
    );
    assert_eq!(pattern.phase_seconds(), vec![4, 7, 8]);
}

#[test]
fn box_pattern_uses_four_equal_phases() {
    let pattern = Pattern::box_breath(4);

    assert_eq!(pattern.name(), "box");
    assert_eq!(pattern.display_name(), "Box");
    assert_eq!(
        pattern.phase_kinds(),
        vec![
            PhaseKind::Inhale,
            PhaseKind::HoldFull,
            PhaseKind::Exhale,
            PhaseKind::HoldEmpty,
        ]
    );
    assert_eq!(pattern.phase_seconds(), vec![4, 4, 4, 4]);
}
