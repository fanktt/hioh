use hioh_core::{Cycle, Pattern, PhaseKind};

#[test]
fn patterns_expose_one_reusable_cycle_of_phases() {
    let pattern = Pattern::box_breath(4);
    let cycle = pattern.cycle();

    assert_eq!(cycle.phases().len(), 4);
    assert_eq!(cycle.phase_kinds(), pattern.phase_kinds());
    assert_eq!(cycle.phase_seconds(), pattern.phase_seconds());
    assert_eq!(cycle.phase_kinds()[1], PhaseKind::HoldFull);
    assert_eq!(cycle.phase_kinds()[3], PhaseKind::HoldEmpty);
}

#[test]
fn supported_patterns_keep_their_phase_order_and_timing() {
    let cases = [
        (
            Pattern::equal(4),
            vec![PhaseKind::Inhale, PhaseKind::Exhale],
            vec![4, 4],
        ),
        (
            Pattern::four_seven_eight(),
            vec![PhaseKind::Inhale, PhaseKind::HoldFull, PhaseKind::Exhale],
            vec![4, 7, 8],
        ),
        (
            Pattern::box_breath(4),
            vec![
                PhaseKind::Inhale,
                PhaseKind::HoldFull,
                PhaseKind::Exhale,
                PhaseKind::HoldEmpty,
            ],
            vec![4, 4, 4, 4],
        ),
    ];

    for (pattern, expected_kinds, expected_seconds) in cases {
        assert_eq!(pattern.phase_kinds(), expected_kinds);
        assert_eq!(pattern.phase_seconds(), expected_seconds);
        assert_eq!(pattern.phases(), pattern.cycle().phases());
    }
}

#[test]
fn cycles_reject_empty_phase_sequences() {
    assert!(Cycle::new(Vec::new()).is_none());
}
