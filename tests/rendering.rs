use ayataka::patterns::PhaseKind;
use ayataka::rendering::{bar_width, phase_label};

#[test]
fn phase_labels_are_human_readable() {
    assert_eq!(phase_label(PhaseKind::Inhale), "Inhale");
    assert_eq!(phase_label(PhaseKind::Hold), "Hold");
    assert_eq!(phase_label(PhaseKind::Exhale), "Exhale");
}

#[test]
fn bar_width_scales_elapsed_time_to_total_width() {
    assert_eq!(bar_width(0, 4, 20), 0);
    assert_eq!(bar_width(2, 4, 20), 10);
    assert_eq!(bar_width(4, 4, 20), 20);
}

#[test]
fn bar_width_caps_at_total_width() {
    assert_eq!(bar_width(5, 4, 20), 20);
}
