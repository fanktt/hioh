use crate::patterns::{Pattern, PhaseKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionStatus {
    Running,
    Paused,
    Completed,
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionAction {
    None,
    TogglePause,
    ToggleInfinite,
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionError {
    ZeroCycles,
    ZeroDurationPhase { phase_index: usize },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BreathingSession {
    pattern: Pattern,
    cycles: u32,
    infinite: bool,
    status: SessionStatus,
    cycle: u32,
    phase_index: usize,
    phase_elapsed_ms: u64,
    active_elapsed_ms: u64,
    last_host_time_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SessionSnapshot {
    status: SessionStatus,
    cycle: u32,
    total_cycles: u32,
    infinite: bool,
    phase_index: usize,
    phase_kind: PhaseKind,
    phase_seconds: u64,
    phase_elapsed_ms: u64,
    remaining_ms: u64,
    progress: f64,
    active_elapsed_ms: u64,
}

impl BreathingSession {
    /// Start a session at host timestamp zero.
    ///
    /// Hosts should pass timestamps from the same monotonic clock to
    /// advance_to. Time spent while paused does not advance the active
    /// session or phase.
    pub fn new(pattern: Pattern, cycles: u32, infinite: bool) -> Result<Self, SessionError> {
        if cycles == 0 {
            return Err(SessionError::ZeroCycles);
        }

        if let Some((phase_index, _)) = pattern
            .phases()
            .iter()
            .enumerate()
            .find(|(_, phase)| phase.seconds() == 0)
        {
            return Err(SessionError::ZeroDurationPhase { phase_index });
        }

        Ok(Self {
            pattern,
            cycles,
            infinite,
            status: SessionStatus::Running,
            cycle: 1,
            phase_index: 0,
            phase_elapsed_ms: 0,
            active_elapsed_ms: 0,
            last_host_time_ms: 0,
        })
    }

    pub fn pattern(&self) -> &Pattern {
        &self.pattern
    }

    pub fn snapshot(&self) -> SessionSnapshot {
        let phase = self
            .pattern
            .cycle()
            .phase(self.phase_index)
            .expect("session phase index must remain valid");
        let phase_duration_ms = phase.seconds().saturating_mul(1_000);
        let phase_elapsed_ms = self.phase_elapsed_ms.min(phase_duration_ms);
        let remaining_ms = phase_duration_ms.saturating_sub(phase_elapsed_ms);
        let progress = if phase_duration_ms == 0 {
            1.0
        } else {
            phase_elapsed_ms as f64 / phase_duration_ms as f64
        };

        SessionSnapshot {
            status: self.status,
            cycle: self.cycle,
            total_cycles: self.cycles,
            infinite: self.infinite,
            phase_index: self.phase_index,
            phase_kind: phase.kind(),
            phase_seconds: phase.seconds(),
            phase_elapsed_ms,
            remaining_ms,
            progress,
            active_elapsed_ms: self.active_elapsed_ms,
        }
    }

    /// Advance to a host-provided monotonic timestamp in milliseconds.
    ///
    /// The elapsed time since the previous call is applied before the
    /// action. This lets a host report the time at which a key event was
    /// observed without giving the core access to a clock, event queue, or
    /// sleeper.
    pub fn advance_to(&mut self, host_time_ms: u64, action: SessionAction) -> SessionSnapshot {
        let monotonic_time_ms = host_time_ms.max(self.last_host_time_ms);
        let elapsed_ms = monotonic_time_ms - self.last_host_time_ms;
        self.last_host_time_ms = monotonic_time_ms;

        let defer_boundary = action != SessionAction::None;
        let reached_boundary = if self.status == SessionStatus::Running {
            self.advance_running(elapsed_ms, defer_boundary)
        } else {
            false
        };

        if !matches!(self.status, SessionStatus::Completed | SessionStatus::Quit) {
            self.apply_action(action);
        }

        if reached_boundary && self.status == SessionStatus::Running {
            self.advance_phase();
        }

        self.snapshot()
    }

    fn advance_running(&mut self, elapsed_ms: u64, defer_boundary: bool) -> bool {
        let mut remaining_ms = elapsed_ms;

        while remaining_ms > 0 && self.status == SessionStatus::Running {
            let phase_duration_ms = self.current_phase_duration_ms();
            let phase_remaining_ms = phase_duration_ms - self.phase_elapsed_ms;
            let consumed_ms = remaining_ms.min(phase_remaining_ms);

            self.phase_elapsed_ms += consumed_ms;
            self.active_elapsed_ms = self.active_elapsed_ms.saturating_add(consumed_ms);
            remaining_ms -= consumed_ms;

            if self.phase_elapsed_ms < phase_duration_ms {
                break;
            }

            if defer_boundary && remaining_ms == 0 {
                return true;
            }

            self.advance_phase();
        }

        false
    }

    fn current_phase_duration_ms(&self) -> u64 {
        self.pattern
            .cycle()
            .phase(self.phase_index)
            .expect("session phase index must remain valid")
            .seconds()
            .saturating_mul(1_000)
    }

    fn advance_phase(&mut self) {
        if self.phase_index + 1 < self.pattern.cycle().len() {
            self.phase_index += 1;
            self.phase_elapsed_ms = 0;
        } else if self.infinite || self.cycle < self.cycles {
            self.cycle = self.cycle.saturating_add(1);
            self.phase_index = 0;
            self.phase_elapsed_ms = 0;
        } else {
            self.status = SessionStatus::Completed;
        }
    }

    fn apply_action(&mut self, action: SessionAction) {
        match action {
            SessionAction::None => {}
            SessionAction::TogglePause => match self.status {
                SessionStatus::Running => self.status = SessionStatus::Paused,
                SessionStatus::Paused => {
                    self.status = SessionStatus::Running;
                    self.phase_index = 0;
                    self.phase_elapsed_ms = 0;
                }
                SessionStatus::Completed | SessionStatus::Quit => {}
            },
            SessionAction::ToggleInfinite => {
                if matches!(self.status, SessionStatus::Running | SessionStatus::Paused) {
                    self.infinite = !self.infinite;
                }
            }
            SessionAction::Quit => {
                if matches!(self.status, SessionStatus::Running | SessionStatus::Paused) {
                    self.status = SessionStatus::Quit;
                }
            }
        }
    }
}

impl SessionSnapshot {
    pub const fn status(&self) -> SessionStatus {
        self.status
    }

    pub const fn cycle(&self) -> u32 {
        self.cycle
    }

    pub const fn total_cycles(&self) -> u32 {
        self.total_cycles
    }

    pub const fn infinite(&self) -> bool {
        self.infinite
    }

    pub const fn phase_index(&self) -> usize {
        self.phase_index
    }

    pub const fn phase_kind(&self) -> PhaseKind {
        self.phase_kind
    }

    pub const fn phase_seconds(&self) -> u64 {
        self.phase_seconds
    }

    pub const fn phase_elapsed_ms(&self) -> u64 {
        self.phase_elapsed_ms
    }

    pub const fn remaining_ms(&self) -> u64 {
        self.remaining_ms
    }

    pub const fn progress(&self) -> f64 {
        self.progress
    }

    pub const fn active_elapsed_ms(&self) -> u64 {
        self.active_elapsed_ms
    }
}
