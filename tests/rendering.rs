use ayataka::patterns::PhaseKind;
use ayataka::rendering::{bar_width, phase_bar_width, phase_label, phase_progress_bar};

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

#[test]
fn phase_bar_width_grows_on_inhale_and_shrinks_on_exhale() {
    assert_eq!(phase_bar_width(PhaseKind::Inhale, 0, 4, 20), 0);
    assert_eq!(phase_bar_width(PhaseKind::Inhale, 2, 4, 20), 10);
    assert_eq!(phase_bar_width(PhaseKind::Inhale, 4, 4, 20), 20);

    assert_eq!(phase_bar_width(PhaseKind::Exhale, 0, 4, 20), 20);
    assert_eq!(phase_bar_width(PhaseKind::Exhale, 2, 4, 20), 10);
    assert_eq!(phase_bar_width(PhaseKind::Exhale, 4, 4, 20), 0);
}

#[test]
fn hold_phase_progress_bar_ripples_from_the_center() {
    assert_eq!(
        phase_progress_bar(PhaseKind::Hold, 0, 4, 8),
        "########".to_string()
    );
    assert_eq!(
        phase_progress_bar(PhaseKind::Hold, 1, 4, 8),
        "###**###".to_string()
    );
    assert_eq!(
        phase_progress_bar(PhaseKind::Hold, 2, 4, 8),
        "##****##".to_string()
    );
    assert_eq!(
        phase_progress_bar(PhaseKind::Hold, 3, 4, 8),
        "###**###".to_string()
    );
}
