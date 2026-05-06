use std::io::{self, Write};
use std::thread;
use std::time::Duration;

use ayataka::cli::{Args, Mode};
use ayataka::menu::select_mode;
use ayataka::patterns::Pattern;
use ayataka::rendering::{phase_label, phase_progress_bar};
use clap::Parser;
use crossterm::{
    cursor, execute,
    terminal::{Clear, ClearType},
};

fn main() -> io::Result<()> {
    let args = Args::parse();
    let mode = match args.mode {
        Some(m) => m,
        None => select_mode()?,
    };
    let pattern = match mode {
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
                let progress = elapsed_ms as f64 / total_ms as f64;
                let bar = phase_progress_bar(phase.kind(), progress, 32);

                execute!(stdout, Clear(ClearType::All), cursor::MoveTo(0, 0))?;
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
                writeln!(stdout, "[{}]", bar)?;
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
