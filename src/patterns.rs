#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhaseKind {
    Inhale,
    HoldFull,
    Exhale,
    HoldEmpty,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Phase {
    kind: PhaseKind,
    seconds: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern {
    name: &'static str,
    phases: Vec<Phase>,
}

impl Pattern {
    pub fn equal(seconds: u64) -> Self {
        Self {
            name: "equal",
            phases: vec![
                Phase {
                    kind: PhaseKind::Inhale,
                    seconds,
                },
                Phase {
                    kind: PhaseKind::Exhale,
                    seconds,
                },
            ],
        }
    }

    pub fn four_seven_eight() -> Self {
        Self {
            name: "478",
            phases: vec![
                Phase {
                    kind: PhaseKind::Inhale,
                    seconds: 4,
                },
                Phase {
                    kind: PhaseKind::HoldFull,
                    seconds: 7,
                },
                Phase {
                    kind: PhaseKind::Exhale,
                    seconds: 8,
                },
            ],
        }
    }

    pub fn box_breath(seconds: u64) -> Self {
        Self {
            name: "box",
            phases: vec![
                Phase {
                    kind: PhaseKind::Inhale,
                    seconds,
                },
                Phase {
                    kind: PhaseKind::HoldFull,
                    seconds,
                },
                Phase {
                    kind: PhaseKind::Exhale,
                    seconds,
                },
                Phase {
                    kind: PhaseKind::HoldEmpty,
                    seconds,
                },
            ],
        }
    }

    pub fn name(&self) -> &'static str {
        self.name
    }

    pub fn display_name(&self) -> &'static str {
        match self.name {
            "box" => "Box",
            "equal" => "Equal",
            "478" => "4-7-8",
            name => name,
        }
    }

    pub fn phase_kinds(&self) -> Vec<PhaseKind> {
        self.phases.iter().map(|phase| phase.kind).collect()
    }

    pub fn phase_seconds(&self) -> Vec<u64> {
        self.phases.iter().map(|phase| phase.seconds).collect()
    }

    pub fn phases(&self) -> &[Phase] {
        &self.phases
    }
}

impl Phase {
    pub fn kind(&self) -> PhaseKind {
        self.kind
    }

    pub fn seconds(&self) -> u64 {
        self.seconds
    }
}
