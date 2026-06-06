//! # agent-ternary-gate
//!
//! Three-condition gating for agent firing decisions.
//!
//! Based on the insight that the right moment for an agent to act is a ternary gate:
//! group open (-1), agent ready (+1), need present (0). All three must align for
//! the gate to fully open. Like dopamine gating in the brain: no surprise = no update,
//! no space = no entry, no relevance = no fire.

use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

/// The state of a single gate condition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateState {
    /// Condition is satisfied — gate arm is open.
    Open,
    /// Condition is not satisfied — gate arm is closed.
    Closed,
    /// Condition is partially satisfied — gate arm is partially open.
    Partial,
}

impl GateState {
    /// Whether this state allows passage (open or partial).
    pub fn allows(&self) -> bool {
        matches!(self, GateState::Open | GateState::Partial)
    }

    /// Whether this state is fully open.
    pub fn is_open(&self) -> bool {
        matches!(self, GateState::Open)
    }

    /// Convert to a numeric weight: Open=1.0, Partial=0.5, Closed=0.0.
    pub fn weight(&self) -> f64 {
        match self {
            GateState::Open => 1.0,
            GateState::Partial => 0.5,
            GateState::Closed => 0.0,
        }
    }
}

/// The three conditions of the ternary gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GateCondition {
    /// Is the group/context open to receiving? (-1)
    GroupOpen,
    /// Is the agent ready to fire? (+1)
    AgentReady,
    /// Is there a genuine need present? (0)
    NeedPresent,
}

impl GateCondition {
    /// All conditions as a slice.
    pub fn all() -> &'static [GateCondition] {
        &[
            GateCondition::GroupOpen,
            GateCondition::AgentReady,
            GateCondition::NeedPresent,
        ]
    }

    /// Symbolic representation.
    pub fn symbol(&self) -> &'static str {
        match self {
            GateCondition::GroupOpen => "−1",
            GateCondition::AgentReady => "+1",
            GateCondition::NeedPresent => "0",
        }
    }

    /// Human-readable label.
    pub fn label(&self) -> &'static str {
        match self {
            GateCondition::GroupOpen => "group open",
            GateCondition::AgentReady => "agent ready",
            GateCondition::NeedPresent => "need present",
        }
    }
}

/// The ternary gate: three conditions must align for output.
#[derive(Debug, Clone)]
pub struct TernaryGate {
    /// Current state of each condition.
    states: HashMap<GateCondition, GateState>,
    /// Minimum alignment required to fire (0.0–1.0).
    threshold: f64,
    /// Label for this gate instance.
    label: String,
}

impl TernaryGate {
    /// Create a new ternary gate with all conditions initially closed.
    pub fn new(label: impl Into<String>) -> Self {
        let mut states = HashMap::new();
        for cond in GateCondition::all() {
            states.insert(*cond, GateState::Closed);
        }
        Self {
            states,
            threshold: 1.0,
            label: label.into(),
        }
    }

    /// Create with a custom threshold (0.0 = always fire, 1.0 = all must be open).
    pub fn with_threshold(label: impl Into<String>, threshold: f64) -> Self {
        let mut gate = Self::new(label);
        gate.threshold = threshold.clamp(0.0, 1.0);
        gate
    }

    /// Set the state of a specific condition.
    pub fn set_state(&mut self, condition: GateCondition, state: GateState) {
        self.states.insert(condition, state);
    }

    /// Get the current state of a condition.
    pub fn get_state(&self, condition: GateCondition) -> GateState {
        self.states.get(&condition).copied().unwrap_or(GateState::Closed)
    }

    /// Get the gate label.
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Compute the alignment score (average weight across all conditions).
    pub fn alignment_score(&self) -> f64 {
        let total: f64 = GateCondition::all()
            .iter()
            .map(|c| self.get_state(*c).weight())
            .sum();
        total / GateCondition::all().len() as f64
    }

    /// Whether the gate is fully open (all conditions are Open).
    pub fn is_fully_open(&self) -> bool {
        GateCondition::all()
            .iter()
            .all(|c| self.get_state(*c) == GateState::Open)
    }

    /// Whether the gate should fire (alignment meets threshold).
    pub fn should_fire(&self) -> bool {
        self.alignment_score() >= self.threshold
    }

    /// Which conditions are blocking (closed).
    pub fn blockers(&self) -> Vec<GateCondition> {
        GateCondition::all()
            .iter()
            .filter(|c| self.get_state(**c) == GateState::Closed)
            .copied()
            .collect()
    }

    /// Reset all conditions to closed.
    pub fn reset(&mut self) {
        for cond in GateCondition::all() {
            self.states.insert(*cond, GateState::Closed);
        }
    }
}

/// Detector that checks if all conditions are aligned.
#[derive(Debug, Clone)]
pub struct AlignmentDetector {
    history: Vec<AlignmentSnapshot>,
    min_snapshots: usize,
}

/// A snapshot of gate alignment at a point in time.
#[derive(Debug, Clone)]
pub struct AlignmentSnapshot {
    pub timestamp: u64,
    pub group_state: GateState,
    pub agent_state: GateState,
    pub need_state: GateState,
    pub alignment_score: f64,
    pub fully_aligned: bool,
}

impl AlignmentDetector {
    /// Create a new alignment detector.
    pub fn new() -> Self {
        Self {
            history: Vec::new(),
            min_snapshots: 1,
        }
    }

    /// Take a snapshot of the current gate alignment.
    pub fn snapshot(&mut self, gate: &TernaryGate) -> AlignmentSnapshot {
        let snap = AlignmentSnapshot {
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            group_state: gate.get_state(GateCondition::GroupOpen),
            agent_state: gate.get_state(GateCondition::AgentReady),
            need_state: gate.get_state(GateCondition::NeedPresent),
            alignment_score: gate.alignment_score(),
            fully_aligned: gate.is_fully_open(),
        };
        self.history.push(snap.clone());
        snap
    }

    /// How many times the gate was fully aligned in history.
    pub fn full_alignment_count(&self) -> usize {
        self.history.iter().filter(|s| s.fully_aligned).count()
    }

    /// Average alignment score across all history.
    pub fn average_alignment(&self) -> f64 {
        if self.history.is_empty() {
            return 0.0;
        }
        self.history.iter().map(|s| s.alignment_score).sum::<f64>() / self.history.len() as f64
    }

    /// Get alignment history.
    pub fn history(&self) -> &[AlignmentSnapshot] {
        &self.history
    }

    /// Whether the gate has ever been fully aligned.
    pub fn has_ever_aligned(&self) -> bool {
        self.history.iter().any(|s| s.fully_aligned)
    }

    /// Alignment rate (fraction of snapshots that were fully aligned).
    pub fn alignment_rate(&self) -> f64 {
        if self.history.is_empty() {
            return 0.0;
        }
        self.full_alignment_count() as f64 / self.history.len() as f64
    }
}

impl Default for AlignmentDetector {
    fn default() -> Self {
        Self::new()
    }
}

/// Schedule of when to fire based on gate state.
#[derive(Debug, Clone)]
pub struct GateScheduler {
    gate: TernaryGate,
    detector: AlignmentDetector,
    fire_log: Vec<u64>,
    last_fire: Option<u64>,
    cooldown_secs: u64,
}

impl GateScheduler {
    /// Create a new scheduler wrapping a gate.
    pub fn new(gate: TernaryGate, cooldown_secs: u64) -> Self {
        Self {
            gate,
            detector: AlignmentDetector::new(),
            fire_log: Vec::new(),
            last_fire: None,
            cooldown_secs,
        }
    }

    /// Update a gate condition.
    pub fn update(&mut self, condition: GateCondition, state: GateState) {
        self.gate.set_state(condition, state);
    }

    /// Check if the scheduler should fire now.
    /// Takes a snapshot and fires if aligned, not in cooldown.
    pub fn check_fire(&mut self) -> bool {
        let snap = self.detector.snapshot(&self.gate);

        if !self.gate.should_fire() {
            return false;
        }

        // Check cooldown
        let now = snap.timestamp;
        if let Some(last) = self.last_fire {
            if now.saturating_sub(last) < self.cooldown_secs {
                return false;
            }
        }

        self.fire_log.push(now);
        self.last_fire = Some(now);
        true
    }

    /// Force a fire regardless of gate state (for testing or overrides).
    pub fn force_fire(&mut self) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        self.fire_log.push(now);
        self.last_fire = Some(now);
    }

    /// Number of times fired.
    pub fn fire_count(&self) -> usize {
        self.fire_log.len()
    }

    /// Access the underlying gate.
    pub fn gate(&self) -> &TernaryGate {
        &self.gate
    }

    /// Access the alignment detector.
    pub fn detector(&self) -> &AlignmentDetector {
        &self.detector
    }
}

/// A single entry in the gate history log.
#[derive(Debug, Clone)]
pub struct GateHistoryEntry {
    pub timestamp: u64,
    pub group_state: GateState,
    pub agent_state: GateState,
    pub need_state: GateState,
    pub alignment_score: f64,
    pub fired: bool,
}

/// Tracks alignment patterns over time for analysis.
#[derive(Debug, Clone)]
pub struct GateHistory {
    entries: Vec<GateHistoryEntry>,
    max_entries: usize,
}

impl GateHistory {
    /// Create a new history tracker with a maximum number of entries.
    pub fn new(max_entries: usize) -> Self {
        Self {
            entries: Vec::new(),
            max_entries,
        }
    }

    /// Record a gate state in history.
    pub fn record(&mut self, gate: &TernaryGate, fired: bool) {
        let entry = GateHistoryEntry {
            timestamp: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
            group_state: gate.get_state(GateCondition::GroupOpen),
            agent_state: gate.get_state(GateCondition::AgentReady),
            need_state: gate.get_state(GateCondition::NeedPresent),
            alignment_score: gate.alignment_score(),
            fired,
        };
        self.entries.push(entry);
        if self.entries.len() > self.max_entries {
            self.entries.remove(0);
        }
    }

    /// Get all history entries.
    pub fn entries(&self) -> &[GateHistoryEntry] {
        &self.entries
    }

    /// Number of entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether history is empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Count how many times the gate fired.
    pub fn fire_count(&self) -> usize {
        self.entries.iter().filter(|e| e.fired).count()
    }

    /// Compute the firing rate.
    pub fn fire_rate(&self) -> f64 {
        if self.entries.is_empty() {
            return 0.0;
        }
        self.fire_count() as f64 / self.entries.len() as f64
    }

    /// Find which condition is most often the blocker.
    pub fn most_common_blocker(&self) -> Option<GateCondition> {
        let mut counts: HashMap<GateCondition, usize> = HashMap::new();
        for entry in &self.entries {
            if entry.group_state == GateState::Closed {
                *counts.entry(GateCondition::GroupOpen).or_default() += 1;
            }
            if entry.agent_state == GateState::Closed {
                *counts.entry(GateCondition::AgentReady).or_default() += 1;
            }
            if entry.need_state == GateState::Closed {
                *counts.entry(GateCondition::NeedPresent).or_default() += 1;
            }
        }
        counts.into_iter().max_by_key(|(_, c)| *c).map(|(c, _)| c)
    }

    /// Average alignment score across all entries.
    pub fn average_alignment(&self) -> f64 {
        if self.entries.is_empty() {
            return 0.0;
        }
        self.entries.iter().map(|e| e.alignment_score).sum::<f64>() / self.entries.len() as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gate_state_properties() {
        assert!(GateState::Open.allows());
        assert!(GateState::Open.is_open());
        assert_eq!(GateState::Open.weight(), 1.0);

        assert!(GateState::Partial.allows());
        assert!(!GateState::Partial.is_open());
        assert_eq!(GateState::Partial.weight(), 0.5);

        assert!(!GateState::Closed.allows());
        assert!(!GateState::Closed.is_open());
        assert_eq!(GateState::Closed.weight(), 0.0);
    }

    #[test]
    fn test_gate_condition_labels() {
        assert_eq!(GateCondition::GroupOpen.label(), "group open");
        assert_eq!(GateCondition::AgentReady.label(), "agent ready");
        assert_eq!(GateCondition::NeedPresent.label(), "need present");
        assert_eq!(GateCondition::all().len(), 3);
    }

    #[test]
    fn test_ternary_gate_default_all_closed() {
        let gate = TernaryGate::new("test");
        assert_eq!(gate.get_state(GateCondition::GroupOpen), GateState::Closed);
        assert_eq!(gate.get_state(GateCondition::AgentReady), GateState::Closed);
        assert_eq!(gate.get_state(GateCondition::NeedPresent), GateState::Closed);
        assert!(!gate.is_fully_open());
        assert!(!gate.should_fire());
        assert_eq!(gate.alignment_score(), 0.0);
    }

    #[test]
    fn test_ternary_gate_fully_open() {
        let mut gate = TernaryGate::new("full");
        gate.set_state(GateCondition::GroupOpen, GateState::Open);
        gate.set_state(GateCondition::AgentReady, GateState::Open);
        gate.set_state(GateCondition::NeedPresent, GateState::Open);
        assert!(gate.is_fully_open());
        assert!(gate.should_fire());
        assert_eq!(gate.alignment_score(), 1.0);
        assert!(gate.blockers().is_empty());
    }

    #[test]
    fn test_ternary_gate_partial_alignment() {
        let mut gate = TernaryGate::new("partial");
        gate.set_state(GateCondition::GroupOpen, GateState::Open);
        gate.set_state(GateCondition::AgentReady, GateState::Partial);
        gate.set_state(GateCondition::NeedPresent, GateState::Closed);
        assert!(!gate.is_fully_open());
        let score = gate.alignment_score();
        assert_eq!(score, (1.0 + 0.5 + 0.0) / 3.0);
    }

    #[test]
    fn test_ternary_gate_with_threshold() {
        let mut gate = TernaryGate::with_threshold("relaxed", 0.5);
        gate.set_state(GateCondition::GroupOpen, GateState::Open);
        gate.set_state(GateCondition::AgentReady, GateState::Partial);
        gate.set_state(GateCondition::NeedPresent, GateState::Closed);
        // Score = (1.0 + 0.5 + 0.0) / 3.0 ≈ 0.5
        assert!(gate.should_fire());
    }

    #[test]
    fn test_ternary_gate_blockers() {
        let mut gate = TernaryGate::new("test");
        gate.set_state(GateCondition::GroupOpen, GateState::Open);
        // Agent and Need still closed
        let blockers = gate.blockers();
        assert_eq!(blockers.len(), 2);
        assert!(blockers.contains(&GateCondition::AgentReady));
        assert!(blockers.contains(&GateCondition::NeedPresent));
    }

    #[test]
    fn test_ternary_gate_reset() {
        let mut gate = TernaryGate::new("reset_test");
        gate.set_state(GateCondition::GroupOpen, GateState::Open);
        gate.reset();
        assert_eq!(gate.get_state(GateCondition::GroupOpen), GateState::Closed);
    }

    #[test]
    fn test_alignment_detector() {
        let mut detector = AlignmentDetector::new();
        let mut gate = TernaryGate::new("detect");

        // Not aligned
        let snap = detector.snapshot(&gate);
        assert!(!snap.fully_aligned);
        assert_eq!(snap.alignment_score, 0.0);

        // Fully aligned
        gate.set_state(GateCondition::GroupOpen, GateState::Open);
        gate.set_state(GateCondition::AgentReady, GateState::Open);
        gate.set_state(GateCondition::NeedPresent, GateState::Open);
        let snap = detector.snapshot(&gate);
        assert!(snap.fully_aligned);
        assert!(detector.has_ever_aligned());
        assert_eq!(detector.full_alignment_count(), 1);
    }

    #[test]
    fn test_alignment_rate() {
        let mut detector = AlignmentDetector::new();
        let gate_closed = TernaryGate::new("closed");
        let mut gate_open = TernaryGate::new("open");
        gate_open.set_state(GateCondition::GroupOpen, GateState::Open);
        gate_open.set_state(GateCondition::AgentReady, GateState::Open);
        gate_open.set_state(GateCondition::NeedPresent, GateState::Open);

        detector.snapshot(&gate_closed);
        detector.snapshot(&gate_closed);
        detector.snapshot(&gate_open);
        assert_eq!(detector.alignment_rate(), 1.0 / 3.0);
    }

    #[test]
    fn test_gate_scheduler_fires_when_aligned() {
        let gate = TernaryGate::new("sched");
        let mut scheduler = GateScheduler::new(gate, 0);

        scheduler.update(GateCondition::GroupOpen, GateState::Open);
        scheduler.update(GateCondition::AgentReady, GateState::Open);
        scheduler.update(GateCondition::NeedPresent, GateState::Open);

        assert!(scheduler.check_fire());
        assert_eq!(scheduler.fire_count(), 1);
    }

    #[test]
    fn test_gate_scheduler_no_fire_when_not_aligned() {
        let gate = TernaryGate::new("sched");
        let mut scheduler = GateScheduler::new(gate, 0);

        scheduler.update(GateCondition::GroupOpen, GateState::Open);
        // Only one condition open

        assert!(!scheduler.check_fire());
        assert_eq!(scheduler.fire_count(), 0);
    }

    #[test]
    fn test_gate_scheduler_cooldown() {
        let gate = TernaryGate::new("cool");
        let mut scheduler = GateScheduler::new(gate, 3600); // 1 hour cooldown

        scheduler.update(GateCondition::GroupOpen, GateState::Open);
        scheduler.update(GateCondition::AgentReady, GateState::Open);
        scheduler.update(GateCondition::NeedPresent, GateState::Open);

        assert!(scheduler.check_fire());
        // Second fire within cooldown should be blocked
        assert!(!scheduler.check_fire());
        assert_eq!(scheduler.fire_count(), 1);
    }

    #[test]
    fn test_gate_scheduler_force_fire() {
        let gate = TernaryGate::new("force");
        let mut scheduler = GateScheduler::new(gate, 3600);
        scheduler.force_fire();
        assert_eq!(scheduler.fire_count(), 1);
    }

    #[test]
    fn test_gate_history_tracking() {
        let mut history = GateHistory::new(100);
        let mut gate = TernaryGate::new("hist");

        // Record closed state
        history.record(&gate, false);
        assert_eq!(history.len(), 1);
        assert_eq!(history.fire_count(), 0);

        // Open the gate and fire
        gate.set_state(GateCondition::GroupOpen, GateState::Open);
        gate.set_state(GateCondition::AgentReady, GateState::Open);
        gate.set_state(GateCondition::NeedPresent, GateState::Open);
        history.record(&gate, true);

        assert_eq!(history.fire_count(), 1);
        assert_eq!(history.fire_rate(), 0.5);
    }

    #[test]
    fn test_gate_history_most_common_blocker() {
        let mut history = GateHistory::new(100);
        let mut gate = TernaryGate::new("block");

        // GroupOpen is always closed
        gate.set_state(GateCondition::AgentReady, GateState::Open);
        gate.set_state(GateCondition::NeedPresent, GateState::Open);
        for _ in 0..5 {
            history.record(&gate, false);
        }

        let blocker = history.most_common_blocker();
        assert_eq!(blocker, Some(GateCondition::GroupOpen));
    }

    #[test]
    fn test_gate_history_max_entries() {
        let mut history = GateHistory::new(3);
        let gate = TernaryGate::new("small");

        for _ in 0..5 {
            history.record(&gate, false);
        }
        assert_eq!(history.len(), 3);
    }

    #[test]
    fn test_gate_history_average_alignment() {
        let mut history = GateHistory::new(100);
        let mut gate = TernaryGate::new("avg");

        gate.set_state(GateCondition::GroupOpen, GateState::Open);
        gate.set_state(GateCondition::AgentReady, GateState::Open);
        gate.set_state(GateCondition::NeedPresent, GateState::Open);
        history.record(&gate, true);

        gate.reset();
        history.record(&gate, false);

        // One at 1.0, one at 0.0
        let avg = history.average_alignment();
        assert!((avg - 0.5).abs() < 0.01);
    }

    #[test]
    fn test_partial_gate_behavior() {
        let mut gate = TernaryGate::with_threshold("partial_test", 0.3);

        gate.set_state(GateCondition::GroupOpen, GateState::Partial);
        gate.set_state(GateCondition::AgentReady, GateState::Partial);
        gate.set_state(GateCondition::NeedPresent, GateState::Partial);

        // All partial: score = 0.5, threshold = 0.3 → should fire
        assert!(gate.should_fire());
        assert!(!gate.is_fully_open());
    }

    #[test]
    fn test_full_workflow() {
        let gate = TernaryGate::new("workflow");
        let mut scheduler = GateScheduler::new(gate, 0);
        let mut history = GateHistory::new(100);

        // Initial: nothing aligned
        assert!(!scheduler.check_fire());
        history.record(scheduler.gate(), false);

        // Partial alignment
        scheduler.update(GateCondition::GroupOpen, GateState::Open);
        assert!(!scheduler.check_fire());
        history.record(scheduler.gate(), false);

        // Full alignment
        scheduler.update(GateCondition::AgentReady, GateState::Open);
        scheduler.update(GateCondition::NeedPresent, GateState::Open);
        assert!(scheduler.check_fire());
        history.record(scheduler.gate(), true);

        assert_eq!(scheduler.fire_count(), 1);
        assert_eq!(history.fire_count(), 1);
        assert!((history.fire_rate() - (1.0 / 3.0)).abs() < 0.01);
    }
}
