use std::io::{self, Write};
use std::thread;
use std::time::Duration;

use ayataka::cli::{Args, Mode};
use ayataka::patterns::Pattern;
use ayataka::rendering::{bar_width, phase_label, progress_bar};
use clap::Parser;
use crossterm::{
    cursor, execute,
    terminal::{Clear, ClearType},
};

fn main() -> io::Result<()> {
    let args = Args::parse();
    let pattern = match args.mode {
        Mode::Equal => Pattern::equal(args.seconds),
        Mode::FourSevenEight => Pattern::four_seven_eight(),
        Mode::Box => Pattern::box_breath(args.seconds),
    };

    run_session(&pattern, args.cycles, args.tick_ms)
}

fn run_session(pattern: &Pattern, cycles: u32, tick_ms: u64) -> io::Result<()> {
    let tick_ms = tick_ms.max(50);
    let mut stdout = io::stdout();

    for cycle in 1..=cycles {
        for phase in pattern.phases() {
            let total_ms = phase.seconds() * 1_000;
            let mut elapsed_ms = 0;

            while elapsed_ms <= total_ms {
                let remaining_seconds = (total_ms.saturating_sub(elapsed_ms) + 999) / 1_000;
                let filled = bar_width(elapsed_ms, total_ms, 32);

                execute!(stdout, Clear(ClearType::All), cursor::MoveTo(0, 0))?;
                writeln!(stdout, "ayataka breathing trainer")?;
                writeln!(stdout)?;
                writeln!(
                    stdout,
                    "Mode: {}    Cycle: {}/{}",
                    pattern.name(),
                    cycle,
                    cycles
                )?;
                writeln!(stdout, "Phase: {}", phase_label(phase.kind()))?;
                writeln!(stdout, "Time left: {}s", remaining_seconds)?;
                writeln!(stdout)?;
                writeln!(stdout, "[{}]", progress_bar(32, filled))?;
                stdout.flush()?;

                if elapsed_ms == total_ms {
                    break;
                }

                thread::sleep(Duration::from_millis(tick_ms));
                elapsed_ms = (elapsed_ms + tick_ms).min(total_ms);
            }
        }
    }

    execute!(stdout, Clear(ClearType::All), cursor::MoveTo(0, 0))?;
    writeln!(stdout, "Session complete.")?;
    Ok(())
}
