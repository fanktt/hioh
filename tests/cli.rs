use ayataka::cli::{Args, Mode};
use clap::Parser;

#[test]
fn cli_mode_is_none_when_no_args() {
    let args = Args::parse_from(["ayataka"]);

    assert_eq!(args.mode, None);
    assert_eq!(args.cycles, 3);
}

#[test]
fn cli_accepts_equal_mode_and_custom_seconds() {
    let args = Args::parse_from(["ayataka", "equal", "--seconds", "5"]);

    assert_eq!(args.mode, Some(Mode::Equal));
    assert_eq!(args.seconds, 5);
}

#[test]
fn cli_accepts_four_seven_eight_mode_and_cycles() {
    let args = Args::parse_from(["ayataka", "478", "--cycles", "2"]);

    assert_eq!(args.mode, Some(Mode::FourSevenEight));
    assert_eq!(args.cycles, 2);
}
