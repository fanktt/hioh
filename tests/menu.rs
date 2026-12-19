use hioh::cli::Mode;
use hioh::menu::{MenuField, MenuSelection, MenuState};

#[test]
fn menu_starts_with_cli_defaults() {
    let defaults = MenuSelection {
        mode: Mode::Box,
        cycles: 2,
        seconds: 5,
    };
    let state = MenuState::new(&defaults);

    assert_eq!(state.mode(), Mode::Box);
    assert_eq!(state.cycles(), 2);
    assert_eq!(state.seconds(), 5);
    assert_eq!(state.focus(), MenuField::Mode);
}

#[test]
fn menu_clamps_cycles_to_ninety_nine() {
    let defaults = MenuSelection {
        mode: Mode::Box,
        cycles: 100,
        seconds: 5,
    };
    let state = MenuState::new(&defaults);

    assert_eq!(state.cycles(), 99);
}

#[test]
fn menu_navigates_fields_for_custom_modes() {
    let defaults = MenuSelection {
        mode: Mode::Box,
        cycles: 1,
        seconds: 4,
    };
    let mut state = MenuState::new(&defaults);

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
    let defaults = MenuSelection {
        mode: Mode::Box,
        cycles: 1,
        seconds: 1,
    };
    let mut state = MenuState::new(&defaults);

    state.increase();
    state.increase();
    assert_eq!(state.mode(), Mode::FourSevenEight);

    state.next_field();
    assert_eq!(state.focus(), MenuField::Cycles);
}

#[test]
fn menu_does_not_decrement_numeric_options_below_one() {
    let defaults = MenuSelection {
        mode: Mode::Box,
        cycles: 1,
        seconds: 1,
    };
    let mut state = MenuState::new(&defaults);

    state.next_field();
    state.decrease();
    assert_eq!(state.seconds(), 1);

    state.next_field();
    state.decrease();
    assert_eq!(state.cycles(), 1);
}

#[test]
fn menu_does_not_increment_cycles_above_ninety_nine() {
    let defaults = MenuSelection {
        mode: Mode::Box,
        cycles: 99,
        seconds: 1,
    };
    let mut state = MenuState::new(&defaults);

    state.next_field();
    state.next_field();
    state.increase();

    assert_eq!(state.cycles(), 99);
}

#[test]
fn four_seven_eight_does_not_use_custom_seconds() {
    let defaults = MenuSelection {
        mode: Mode::Box,
        cycles: 3,
        seconds: 4,
    };
    let mut state = MenuState::new(&defaults);

    state.increase();
    state.increase();

    assert_eq!(state.mode(), Mode::FourSevenEight);
    assert!(!state.mode_uses_seconds());
}

#[test]
fn up_down_move_focus_and_left_right_adjust() {
    let defaults = MenuSelection {
        mode: Mode::Box,
        cycles: 2,
        seconds: 4,
    };
    let mut state = MenuState::new(&defaults);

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

#[test]
fn sound_is_the_last_field_and_left_right_turn_it_off_and_on() {
    for mode in [Mode::Box, Mode::Equal, Mode::FourSevenEight] {
        let mut state = MenuState::new(&MenuSelection {
            mode,
            cycles: 2,
            seconds: 4,
        });
        assert!(!state.sound());
        for _ in 0..5 {
            state.next_field();
        }
        assert_eq!(state.focus(), MenuField::Sound);
        assert_eq!(state.all_fields().last(), Some(&MenuField::Sound));

        state.increase();
        assert!(state.sound());
        state.increase();
        assert!(state.sound());
        state.decrease();
        assert!(!state.sound());
        assert_eq!(state.cycles(), 2);

        state.prev_field();
        assert_eq!(state.focus(), MenuField::Cycles);
    }
}

#[test]
fn menu_starts_with_the_remembered_sound_preference() {
    let defaults = MenuSelection {
        mode: Mode::Equal,
        cycles: 3,
        seconds: 5,
    };
    let state = MenuState::new(&defaults).with_sound(true);

    assert!(state.sound());
    assert_eq!(state.selection(), defaults);
    assert_eq!(state.focus(), MenuField::Mode);
}
