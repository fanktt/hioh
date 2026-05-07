use hioh::cli::Mode;
use hioh::menu::{MenuField, MenuState};

#[test]
fn menu_starts_with_cli_defaults() {
    let state = MenuState::new(2, 5);

    assert_eq!(state.mode(), Mode::Box);
    assert_eq!(state.cycles(), 2);
    assert_eq!(state.seconds(), 5);
    assert_eq!(state.focus(), MenuField::Mode);
}

#[test]
fn menu_navigates_fields_for_custom_modes() {
    let mut state = MenuState::new(1, 4);

    assert_eq!(state.focus(), MenuField::Mode);

    state.next_field();
    assert_eq!(state.focus(), MenuField::Seconds);

    state.increase();
    assert_eq!(state.seconds(), 5);

    state.next_field();
    assert_eq!(state.focus(), MenuField::Cycles);

    state.increase();
    assert_eq!(state.cycles(), 2);
}

#[test]
fn menu_skips_seconds_for_four_seven_eight() {
    let mut state = MenuState::new(1, 1);

    state.increase();
    state.increase();
    assert_eq!(state.mode(), Mode::FourSevenEight);

    state.next_field();
    assert_eq!(state.focus(), MenuField::Cycles);
}

#[test]
fn menu_does_not_decrement_numeric_options_below_one() {
    let mut state = MenuState::new(1, 1);

    state.next_field();
    state.decrease();
    assert_eq!(state.seconds(), 1);

    state.next_field();
    state.decrease();
    assert_eq!(state.cycles(), 1);
}

#[test]
fn four_seven_eight_does_not_use_custom_seconds() {
    let mut state = MenuState::new(3, 4);

    state.increase();
    state.increase();

    assert_eq!(state.mode(), Mode::FourSevenEight);
    assert!(!state.mode_uses_seconds());
}

#[test]
fn up_down_move_focus_and_left_right_adjust() {
    let mut state = MenuState::new(2, 4);

    state.next_field();
    assert_eq!(state.focus(), MenuField::Seconds);

    state.increase();
    assert_eq!(state.seconds(), 5);

    state.decrease();
    assert_eq!(state.seconds(), 4);

    state.next_field();
    assert_eq!(state.focus(), MenuField::Cycles);

    state.increase();
    assert_eq!(state.cycles(), 3);

    state.decrease();
    assert_eq!(state.cycles(), 2);

    state.prev_field();
    assert_eq!(state.focus(), MenuField::Seconds);

    state.prev_field();
    assert_eq!(state.focus(), MenuField::Mode);
}
