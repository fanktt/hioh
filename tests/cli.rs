use clap::Parser;
use hioh::cli::{Args, Mode};

#[test]
fn cli_mode_is_none_when_no_args() {
    let args = Args::parse_from(["hioh"]);

    assert_eq!(args.mode, None);
    assert_eq!(args.cycles, 12);
}

#[test]
fn cli_accepts_equal_mode_and_custom_seconds() {
    let args = Args::parse_from(["hioh", "equal", "--seconds", "5"]);

    assert_eq!(args.mode, Some(Mode::Equal));
    assert_eq!(args.seconds, 5);
}

#[test]
fn cli_accepts_four_seven_eight_mode_and_cycles() {
    let args = Args::parse_from(["hioh", "478", "--cycles", "2"]);

    assert_eq!(args.mode, Some(Mode::FourSevenEight));
    assert_eq!(args.cycles, 2);
}

#[test]
fn cli_accepts_accessibility_flags() {
    let args = Args::parse_from(["hioh", "box", "--plain", "--no-color", "--bell"]);

    assert!(args.plain);
    assert!(args.no_color);
    assert!(args.bell);
}

#[test]
fn cli_accepts_infinite_mode() {
    let args = Args::parse_from(["hioh", "box", "--infinite"]);

    assert!(args.infinite);
}

#[test]
fn cli_rejects_zero_cycles() {
    let result = Args::try_parse_from(["hioh", "box", "--cycles", "0"]);
    assert!(result.is_err());
}

#[test]
fn cli_accepts_ninety_nine_cycles() {
    let args = Args::parse_from(["hioh", "box", "--cycles", "99"]);
    assert_eq!(args.cycles, 99);
}

#[test]
fn cli_rejects_cycles_above_ninety_nine() {
    let result = Args::try_parse_from(["hioh", "box", "--cycles", "100"]);
    assert!(result.is_err());
}

#[test]
fn cli_rejects_zero_seconds() {
    let result = Args::try_parse_from(["hioh", "equal", "--seconds", "0"]);
    assert!(result.is_err());
}

#[test]
fn cli_sound_defaults_to_the_remembered_preference() {
    let args = Args::parse_from(["hioh", "box"]);

    assert!(!args.sound);
    assert!(!args.no_sound);
    assert_eq!(args.sound_override(), None);
}

#[test]
fn cli_sound_and_no_sound_override_each_other_last_one_wins() {
    assert_eq!(
        Args::parse_from(["hioh", "box", "--sound"]).sound_override(),
        Some(true)
    );
    assert_eq!(
        Args::parse_from(["hioh", "box", "--no-sound"]).sound_override(),
        Some(false)
    );
    assert_eq!(
        Args::parse_from(["hioh", "box", "--sound", "--no-sound"]).sound_override(),
        Some(false)
    );
    assert_eq!(
        Args::parse_from(["hioh", "box", "--no-sound", "--sound"]).sound_override(),
        Some(true)
    );
}

#[test]
fn cli_sound_and_bell_can_both_be_on() {
    let args = Args::parse_from(["hioh", "box", "--sound", "--bell"]);

    assert!(args.bell);
    assert_eq!(args.sound_override(), Some(true));
}
