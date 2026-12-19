use clap::{Parser, ValueEnum};

pub const DEFAULT_CYCLES: u32 = 12;
pub const MAX_CYCLES: u32 = 99;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Mode {
    Equal,
    #[value(name = "478", alias = "four-seven-eight")]
    FourSevenEight,
    Box,
}

#[derive(Debug, Parser)]
#[command(name = "hioh")]
#[command(about = "Terminal breathing trainer")]
pub struct Args {
    #[arg(value_enum)]
    pub mode: Option<Mode>,

    #[arg(short, long, default_value_t = DEFAULT_CYCLES, value_parser = clap::value_parser!(u32).range(1..=MAX_CYCLES as i64))]
    pub cycles: u32,

    #[arg(short, long, default_value_t = 5, value_parser = clap::value_parser!(u64).range(1..))]
    pub seconds: u64,

    #[arg(long, default_value_t = 50)]
    pub tick_ms: u64,

    /// Use simple ASCII output with explicit phase labels and slower updates
    #[arg(long)]
    pub plain: bool,

    /// Disable terminal colors. Also respected when NO_COLOR is set.
    #[arg(long)]
    pub no_color: bool,

    /// Ring the terminal bell when each breathing phase starts
    #[arg(long)]
    pub bell: bool,

    /// Play a soft wave sound as each breathing phase starts, and a chime when
    /// the session completes. Remembered from the menu when not given.
    #[arg(long, overrides_with = "no_sound")]
    pub sound: bool,

    /// Turn sound off for this session, even if the menu has it on
    #[arg(long, overrides_with = "sound")]
    pub no_sound: bool,

    /// Keep cycling until quit. Press i during a session to toggle.
    #[arg(long)]
    pub infinite: bool,
}

impl Args {
    /// Sound asked for on the command line, if any: `Some(true)` for
    /// `--sound`, `Some(false)` for `--no-sound`.
    pub fn sound_override(&self) -> Option<bool> {
        if self.sound {
            Some(true)
        } else if self.no_sound {
            Some(false)
        } else {
            None
        }
    }
}
