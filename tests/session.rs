use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use hioh::session::{
    START_DELAY_SECONDS, bottom_anchor_row, countdown_anchor_row, countdown_values, is_quit_key,
    is_quit_key_event, raw_line,
};

#[test]
fn start_countdown_waits_three_seconds() {
    assert_eq!(START_DELAY_SECONDS, 3);
    assert_eq!(countdown_values(START_DELAY_SECONDS), vec![3, 2, 1]);
}

#[test]
fn q_key_requests_quit() {
    assert!(is_quit_key(KeyCode::Char('q')));
    assert!(is_quit_key(KeyCode::Char('Q')));
    assert!(!is_quit_key(KeyCode::Char('x')));
}

#[test]
fn ctrl_c_key_event_requests_quit() {
    assert!(is_quit_key_event(KeyEvent::new(
        KeyCode::Char('c'),
        KeyModifiers::CONTROL,
    )));
    assert!(is_quit_key_event(KeyEvent::new(
        KeyCode::Char('C'),
        KeyModifiers::CONTROL,
    )));
    assert!(!is_quit_key_event(KeyEvent::new(
        KeyCode::Char('c'),
        KeyModifiers::NONE,
    )));
}

#[test]
fn raw_mode_lines_return_to_column_zero() {
    assert_eq!(raw_line("Phase: Hold"), "Phase: Hold\r\n");
}

#[test]
fn bottom_anchor_row_places_block_at_terminal_bottom() {
    assert_eq!(bottom_anchor_row(24, 3), 21);
    assert_eq!(bottom_anchor_row(10, 4), 6);
}

#[test]
fn bottom_anchor_row_falls_back_to_top_when_too_short() {
    assert_eq!(bottom_anchor_row(3, 3), 0);
    assert_eq!(bottom_anchor_row(2, 3), 0);
    assert_eq!(bottom_anchor_row(0, 3), 0);
}

#[test]
fn countdown_anchor_row_places_start_hint_at_bottom() {
    assert_eq!(countdown_anchor_row(24), 22);
    assert_eq!(countdown_anchor_row(2), 0);
    assert_eq!(countdown_anchor_row(1), 0);
}
