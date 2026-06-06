# agent-ternary-gate

> Three-condition gating for agent firing decisions — like dopamine gating in the brain.

## The Insight

The right moment for an agent to act isn't a single condition. It's a ternary gate: **group open (-1)**, **agent ready (+1)**, **need present (0)**. All three must align for the gate to fully open.

Like dopamine gating: no surprise = no update, no space = no entry, no relevance = no fire. The brain doesn't fire on one signal — it requires convergence.

## Core Concepts

### GateState

Each condition can be in one of three states:
- **Open** — fully satisfied (weight: 1.0)
- **Partial** — somewhat satisfied (weight: 0.5)
- **Closed** — not satisfied (weight: 0.0)

### TernaryGate

The main gate with three conditions that must align:

```rust
use agent_ternary_gate::{TernaryGate, GateState, GateCondition};

let mut gate = TernaryGate::new("response_gate");

// Set each condition
gate.set_state(GateCondition::GroupOpen, GateState::Open);     // -1: context is receptive
gate.set_state(GateCondition::AgentReady, GateState::Open);    // +1: agent has capacity
gate.set_state(GateCondition::NeedPresent, GateState::Open);   //  0: there's a real need

// Check if gate should fire
if gate.should_fire() {
    // All conditions aligned — fire!
}

// Check what's blocking
let blockers = gate.blockers(); // returns which conditions are closed
```

### Relaxed Thresholds

Not every situation requires perfect alignment. Use `with_threshold` to allow partial alignment:

```rust
// Fire when average alignment >= 0.5 (e.g., 2 open + 1 closed)
let mut relaxed = TernaryGate::with_threshold("relaxed", 0.5);
```

### AlignmentDetector

Tracks alignment over time, recording snapshots of gate state:

```rust
use agent_ternary_gate::AlignmentDetector;

let mut detector = AlignmentDetector::new();
let snapshot = detector.snapshot(&gate);

println!("Alignment score: {}", snapshot.alignment_score);
println!("Fully aligned: {}", snapshot.fully_aligned);
println!("Historical alignment rate: {}", detector.alignment_rate());
```

### GateScheduler

Wraps a gate with scheduling logic — only fires when aligned AND not in cooldown:

```rust
use agent_ternary_gate::GateScheduler;

let gate = TernaryGate::new("scheduled");
let mut scheduler = GateScheduler::new(gate, 300); // 300s cooldown

scheduler.update(GateCondition::GroupOpen, GateState::Open);
scheduler.update(GateCondition::AgentReady, GateState::Open);
scheduler.update(GateCondition::NeedPresent, GateState::Open);

if scheduler.check_fire() {
    // Gate is open and not in cooldown
    println!("Fired {} times total", scheduler.fire_count());
}
```

### GateHistory

Tracks alignment patterns over time for analysis:

```rust
use agent_ternary_gate::GateHistory;

let mut history = GateHistory::new(1000);
history.record(&gate, fired);

println!("Fire rate: {:.1}%", history.fire_rate() * 100.0);
println!("Most common blocker: {:?}", history.most_common_blocker());
println!("Average alignment: {:.2}", history.average_alignment());
```

## Architecture

```
TernaryGate (three-condition gate)
├── GroupOpen (-1)    → GateState
├── AgentReady (+1)   → GateState
└── NeedPresent (0)   → GateState

GateScheduler
├── TernaryGate
├── AlignmentDetector (snapshot history)
└── Cooldown timer

GateHistory (analytical layer)
├── Entries (timestamped gate states)
├── Fire rate analysis
└── Blocker frequency analysis
```

## The Dopamine Analogy

The ternary gate mirrors how dopamine neurons gate learning:

| Condition | Dopamine Analog | Meaning |
|-----------|----------------|---------|
| GroupOpen (-1) | Surprise signal | Is there something new worth updating? |
| AgentReady (+1) | Capacity | Does the agent have resources to process? |
| NeedPresent (0) | Relevance | Is this actually relevant to current goals? |

When all three align → fire (learn/act/respond). When any is missing → hold.

## Key Methods

| Component | Method | Purpose |
|-----------|--------|---------|
| TernaryGate | `should_fire()` | Check alignment threshold |
| TernaryGate | `is_fully_open()` | All three conditions open? |
| TernaryGate | `alignment_score()` | 0.0–1.0 average weight |
| TernaryGate | `blockers()` | Which conditions are closed |
| AlignmentDetector | `snapshot(gate)` | Record current state |
| AlignmentDetector | `alignment_rate()` | Historical alignment frequency |
| GateScheduler | `check_fire()` | Fire if aligned + not in cooldown |
| GateHistory | `fire_rate()` | Historical firing frequency |
| GateHistory | `most_common_blocker()` | Which condition blocks most often |

## License

MIT
