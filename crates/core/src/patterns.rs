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

impl Phase {
    pub const fn new(kind: PhaseKind, seconds: u64) -> Self {
        Self { kind, seconds }
    }

    pub const fn kind(&self) -> PhaseKind {
        self.kind
    }

    pub const fn seconds(&self) -> u64 {
        self.seconds
    }
}

/// One complete traversal of a breathing pattern's phases.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cycle {
    phases: Vec<Phase>,
}

impl Cycle {
    pub fn new(phases: Vec<Phase>) -> Option<Self> {
        (!phases.is_empty()).then_some(Self { phases })
    }

    pub fn phases(&self) -> &[Phase] {
        &self.phases
    }

    pub fn phase(&self, index: usize) -> Option<&Phase> {
        self.phases.get(index)
    }

    pub fn len(&self) -> usize {
        self.phases.len()
    }

    pub fn is_empty(&self) -> bool {
        self.phases.is_empty()
    }

    pub fn phase_kinds(&self) -> Vec<PhaseKind> {
        self.phases.iter().map(Phase::kind).collect()
    }

    pub fn phase_seconds(&self) -> Vec<u64> {
        self.phases.iter().map(Phase::seconds).collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern {
    name: &'static str,
    cycle: Cycle,
}

impl Pattern {
    pub fn new(name: &'static str, cycle: Cycle) -> Self {
        Self { name, cycle }
    }

    pub fn equal(seconds: u64) -> Self {
        Self::new(
            "equal",
            Cycle::new(vec![
                Phase::new(PhaseKind::Inhale, seconds),
                Phase::new(PhaseKind::Exhale, seconds),
            ])
            .expect("equal pattern must have phases"),
        )
    }

    pub fn four_seven_eight() -> Self {
        Self::new(
            "478",
            Cycle::new(vec![
                Phase::new(PhaseKind::Inhale, 4),
                Phase::new(PhaseKind::HoldFull, 7),
                Phase::new(PhaseKind::Exhale, 8),
            ])
            .expect("4-7-8 pattern must have phases"),
        )
    }

    pub fn box_breath(seconds: u64) -> Self {
        Self::new(
            "box",
            Cycle::new(vec![
                Phase::new(PhaseKind::Inhale, seconds),
                Phase::new(PhaseKind::HoldFull, seconds),
                Phase::new(PhaseKind::Exhale, seconds),
                Phase::new(PhaseKind::HoldEmpty, seconds),
            ])
            .expect("box pattern must have phases"),
        )
    }

    pub const fn name(&self) -> &'static str {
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

    pub fn cycle(&self) -> &Cycle {
        &self.cycle
    }

    pub fn phase_kinds(&self) -> Vec<PhaseKind> {
        self.cycle.phase_kinds()
    }

    pub fn phase_seconds(&self) -> Vec<u64> {
        self.cycle.phase_seconds()
    }

    pub fn phases(&self) -> &[Phase] {
        self.cycle.phases()
    }
}
