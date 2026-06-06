//! # agent-ternary-gate
//! 
//! Three-condition gating for agent firing decisions.
//! The right moment is a ternary gate: group open(-1) + agent ready(+1) + need present(0).
//! Like dopamine gating in the brain: no surprise = no update, no space = no entry.

/// State of a single gate condition
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateState {
    Closed,
    Partial,
    Open,
}

impl GateState {
    pub fn is_open(self) -> bool { self == GateState::Open }
    pub fn is_closed(self) -> bool { self == GateState::Closed }
    
    pub fn from_trit(t: i8) -> Self {
        match t {
            -1 => GateState::Closed,
            0 => GateState::Partial,
            1 => GateState::Open,
            _ => GateState::Closed,
        }
    }
    
    pub fn to_trit(self) -> i8 {
        match self {
            GateState::Closed => -1,
            GateState::Partial => 0,
            GateState::Open => 1,
        }
    }
}

/// A ternary gate requiring three conditions to align for firing
#[derive(Debug, Clone)]
pub struct TernaryGate {
    /// Group is receptive (not locked in a phrase)
    pub group_open: GateState,
    /// Agent has something to contribute
    pub agent_ready: GateState,
    /// There is a need (someone left space)
    pub need_present: GateState,
}

impl TernaryGate {
    pub fn new() -> Self {
        Self {
            group_open: GateState::Closed,
            agent_ready: GateState::Closed,
            need_present: GateState::Closed,
        }
    }
    
    pub fn with_states(group: GateState, agent: GateState, need: GateState) -> Self {
        Self { group_open: group, agent_ready: agent, need_present: need }
    }
    
    /// All three conditions must be Open for the gate to fire
    pub fn should_fire(&self) -> bool {
        self.group_open.is_open() && self.agent_ready.is_open() && self.need_present.is_open()
    }
    
    /// How many conditions are satisfied (0-3)
    pub fn alignment(&self) -> u8 {
        let mut count = 0u8;
        if self.group_open.is_open() { count += 1; }
        if self.agent_ready.is_open() { count += 1; }
        if self.need_present.is_open() { count += 1; }
        count
    }
    
    /// Partial firing: 2/3 conditions met
    pub fn partial_fire(&self) -> bool {
        self.alignment() >= 2
    }
    
    /// Gate strength: 0.0 (closed) to 1.0 (all open)
    pub fn strength(&self) -> f64 {
        self.alignment() as f64 / 3.0
    }
    
    /// Which conditions are blocking
    pub fn blockers(&self) -> Vec<&'static str> {
        let mut blocks = Vec::new();
        if !self.group_open.is_open() { blocks.push("group"); }
        if !self.agent_ready.is_open() { blocks.push("agent"); }
        if !self.need_present.is_open() { blocks.push("need"); }
        blocks
    }
}

/// Tracks gate alignment patterns over time
#[derive(Debug, Clone)]
pub struct GateHistory {
    pub entries: Vec<GateSnapshot>,
}

#[derive(Debug, Clone)]
pub struct GateSnapshot {
    pub tick: u64,
    pub gate: TernaryGate,
    pub fired: bool,
}

impl GateHistory {
    pub fn new() -> Self { Self { entries: Vec::new() } }
    
    pub fn record(&mut self, tick: u64, gate: &TernaryGate) -> bool {
        let fired = gate.should_fire();
        self.entries.push(GateSnapshot { tick, gate: gate.clone(), fired });
        fired
    }
    
    /// Fire rate over all recorded history
    pub fn fire_rate(&self) -> f64 {
        if self.entries.is_empty() { return 0.0; }
        let fires = self.entries.iter().filter(|e| e.fired).count();
        fires as f64 / self.entries.len() as f64
    }
    
    /// Average alignment over history
    pub fn avg_alignment(&self) -> f64 {
        if self.entries.is_empty() { return 0.0; }
        self.entries.iter().map(|e| e.gate.alignment() as f64 / 3.0).sum::<f64>() / self.entries.len() as f64
    }
    
    /// Ticks between fires (rhythm of firing)
    pub fn fire_intervals(&self) -> Vec<u64> {
        let fire_ticks: Vec<u64> = self.entries.iter().filter(|e| e.fired).map(|e| e.tick).collect();
        let mut intervals = Vec::new();
        for i in 1..fire_ticks.len() {
            intervals.push(fire_ticks[i] - fire_ticks[i-1]);
        }
        intervals
    }
    
    /// Average interval between fires
    pub fn avg_fire_interval(&self) -> f64 {
        let intervals = self.fire_intervals();
        if intervals.is_empty() { return 0.0; }
        intervals.iter().sum::<u64>() as f64 / intervals.len() as f64
    }
}

/// Schedules agent execution only when the ternary gate is open
pub struct GateScheduler {
    pub gate: TernaryGate,
    pub history: GateHistory,
    pub tick: u64,
    pub patience: u32, // Max ticks to wait before forcing a partial fire
    pub ticks_waiting: u32,
}

impl GateScheduler {
    pub fn new(gate: TernaryGate, patience: u32) -> Self {
        Self { gate, history: GateHistory::new(), tick: 0, patience, ticks_waiting: 0 }
    }
    
    /// Try to fire. Returns FireDecision.
    pub fn try_fire(&mut self) -> FireDecision {
        self.tick += 1;
        
        if self.gate.should_fire() {
            self.history.record(self.tick, &self.gate);
            self.ticks_waiting = 0;
            return FireDecision::Fire;
        }
        
        self.ticks_waiting += 1;
        
        if self.ticks_waiting >= self.patience && self.gate.partial_fire() {
            self.history.record(self.tick, &self.gate);
            self.ticks_waiting = 0;
            return FireDecision::PartialFire;
        }
        
        self.history.record(self.tick, &self.gate);
        FireDecision::Wait
    }
    
    /// Update a gate condition
    pub fn update_condition(&mut self, condition: Condition, state: GateState) {
        match condition {
            Condition::Group => self.gate.group_open = state,
            Condition::Agent => self.gate.agent_ready = state,
            Condition::Need => self.gate.need_present = state,
        }
    }
}

/// Which condition to update
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Condition {
    Group,
    Agent,
    Need,
}

/// Decision from the gate scheduler
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FireDecision {
    Fire,
    PartialFire,
    Wait,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gate_state_roundtrip() {
        for t in [-1i8, 0, 1] {
            assert_eq!(GateState::from_trit(t).to_trit(), t);
        }
    }

    #[test]
    fn test_gate_state_properties() {
        assert!(GateState::Open.is_open());
        assert!(!GateState::Closed.is_open());
        assert!(!GateState::Partial.is_open());
        assert!(GateState::Closed.is_closed());
    }

    #[test]
    fn test_ternary_gate_all_closed() {
        let gate = TernaryGate::new();
        assert!(!gate.should_fire());
        assert_eq!(gate.alignment(), 0);
    }

    #[test]
    fn test_ternary_gate_all_open() {
        let gate = TernaryGate::with_states(
            GateState::Open, GateState::Open, GateState::Open
        );
        assert!(gate.should_fire());
        assert_eq!(gate.alignment(), 3);
        assert!(gate.blockers().is_empty());
    }

    #[test]
    fn test_ternary_gate_partial() {
        let gate = TernaryGate::with_states(
            GateState::Open, GateState::Open, GateState::Closed
        );
        assert!(!gate.should_fire());
        assert!(gate.partial_fire());
        assert_eq!(gate.alignment(), 2);
        assert_eq!(gate.blockers(), vec!["need"]);
    }

    #[test]
    fn test_gate_strength() {
        let gate = TernaryGate::new();
        assert!((gate.strength() - 0.0).abs() < 0.01);
        
        let full = TernaryGate::with_states(
            GateState::Open, GateState::Open, GateState::Open
        );
        assert!((full.strength() - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_gate_history_fire_rate() {
        let mut history = GateHistory::new();
        let gate_open = TernaryGate::with_states(
            GateState::Open, GateState::Open, GateState::Open
        );
        let gate_closed = TernaryGate::new();
        
        history.record(1, &gate_open);
        history.record(2, &gate_closed);
        history.record(3, &gate_open);
        
        assert!((history.fire_rate() - 0.667).abs() < 0.01);
    }

    #[test]
    fn test_gate_history_intervals() {
        let mut history = GateHistory::new();
        let gate_open = TernaryGate::with_states(
            GateState::Open, GateState::Open, GateState::Open
        );
        let gate_closed = TernaryGate::new();
        
        history.record(1, &gate_closed);
        history.record(5, &gate_open); // fire at 5
        history.record(8, &gate_closed);
        history.record(12, &gate_open); // fire at 12
        history.record(15, &gate_open); // fire at 15
        
        let intervals = history.fire_intervals();
        assert_eq!(intervals, vec![7, 3]);
        assert!((history.avg_fire_interval() - 5.0).abs() < 0.01);
    }

    #[test]
    fn test_scheduler_fire() {
        let gate = TernaryGate::with_states(
            GateState::Open, GateState::Open, GateState::Open
        );
        let mut sched = GateScheduler::new(gate, 5);
        assert_eq!(sched.try_fire(), FireDecision::Fire);
    }

    #[test]
    fn test_scheduler_wait() {
        let gate = TernaryGate::new();
        let mut sched = GateScheduler::new(gate, 5);
        assert_eq!(sched.try_fire(), FireDecision::Wait);
    }

    #[test]
    fn test_scheduler_patience_partial() {
        let gate = TernaryGate::with_states(
            GateState::Open, GateState::Open, GateState::Closed
        );
        let mut sched = GateScheduler::new(gate, 3);
        
        assert_eq!(sched.try_fire(), FireDecision::Wait);
        assert_eq!(sched.try_fire(), FireDecision::Wait);
        assert_eq!(sched.try_fire(), FireDecision::Wait);
        // Patience exceeded, partial fire
        assert_eq!(sched.try_fire(), FireDecision::PartialFire);
    }

    #[test]
    fn test_scheduler_update_condition() {
        let gate = TernaryGate::new();
        let mut sched = GateScheduler::new(gate, 5);
        
        sched.update_condition(Condition::Group, GateState::Open);
        sched.update_condition(Condition::Agent, GateState::Open);
        sched.update_condition(Condition::Need, GateState::Open);
        
        assert_eq!(sched.try_fire(), FireDecision::Fire);
    }
}
