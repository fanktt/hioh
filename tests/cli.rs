use ayataka::cli::{Args, Mode};
use clap::Parser;

#[test]
fn cli_defaults_to_box_breathing_for_three_cycles() {
    let args = Args::parse_from(["ayataka"]);

    assert_eq!(args.mode, Mode::Box);
    assert_eq!(args.cycles, 3);
}

#[test]
fn cli_accepts_equal_mode_and_custom_seconds() {
    let args = Args::parse_from(["ayataka", "equal", "--seconds", "5"]);

    assert_eq!(args.mode, Mode::Equal);
    assert_eq!(args.seconds, 5);
}

#[test]
fn cli_accepts_four_seven_eight_mode_and_cycles() {
    let args = Args::parse_from(["ayataka", "478", "--cycles", "2"]);

    assert_eq!(args.mode, Mode::FourSevenEight);
    assert_eq!(args.cycles, 2);
}
