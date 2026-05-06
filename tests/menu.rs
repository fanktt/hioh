use hioh::cli::Mode;
use hioh::menu::{MenuField, MenuState};

#[test]
fn menu_starts_with_cli_defaults() {
    let state = MenuState::new(2, 5);

    assert_eq!(state.mode(), Mode::Box);
    assert_eq!(state.cycles(), 2);
    assert_eq!(state.seconds(), 5);
    assert_eq!(state.field(), MenuField::Mode);
}

#[test]
fn menu_increments_cycles_and_seconds() {
    let mut state = MenuState::new(1, 4);

    state.next_field();
    state.increment();
    state.next_field();
    state.increment();

    assert_eq!(state.cycles(), 2);
    assert_eq!(state.seconds(), 5);
}

#[test]
fn menu_does_not_decrement_below_one() {
    let mut state = MenuState::new(1, 1);

    state.next_field();
    state.decrement();
    state.next_field();
    state.decrement();

    assert_eq!(state.cycles(), 1);
    assert_eq!(state.seconds(), 1);
}

#[test]
fn four_seven_eight_does_not_use_custom_seconds() {
    let mut state = MenuState::new(3, 4);

    state.select_next_mode();

    assert_eq!(state.mode(), Mode::FourSevenEight);
    assert!(!state.mode_uses_seconds());
}
