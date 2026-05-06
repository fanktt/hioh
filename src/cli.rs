use clap::{Parser, ValueEnum};

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Mode {
    Equal,
    #[value(name = "478", alias = "four-seven-eight")]
    FourSevenEight,
    Box,
}

#[derive(Debug, Parser)]
#[command(name = "ayataka")]
#[command(about = "Terminal breathing trainer")]
pub struct Args {
    #[arg(value_enum, default_value_t = Mode::Box)]
    pub mode: Mode,

    #[arg(short, long, default_value_t = 3)]
    pub cycles: u32,

    #[arg(short, long, default_value_t = 4)]
    pub seconds: u64,

    #[arg(long, default_value_t = 250)]
    pub tick_ms: u64,
}
