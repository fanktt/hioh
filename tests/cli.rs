use clap::Parser;
use hioh::cli::{Args, Mode};

#[test]
fn cli_mode_is_none_when_no_args() {
    let args = Args::parse_from(["hioh"]);

    assert_eq!(args.mode, None);
    assert_eq!(args.cycles, 3);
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
fn cli_rejects_cycles_above_nine() {
    let result = Args::try_parse_from(["hioh", "box", "--cycles", "10"]);
    assert!(result.is_err());
}

#[test]
fn cli_rejects_zero_seconds() {
    let result = Args::try_parse_from(["hioh", "equal", "--seconds", "0"]);
    assert!(result.is_err());
}
