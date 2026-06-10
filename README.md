# agent-ternary-gate

**Three-condition gating for agent firing decisions — like dopamine gating in the brain.**

## Why This Exists

When should an agent act? Most systems use a single condition: threshold met → fire. But the brain doesn't work that way. Dopamine neurons gate learning on *convergence* — no surprise means no update, no capacity means no entry, no relevance means no fire. Three conditions must align.

Most agent gating is binary: ready or not. But real-world action readiness isn't a single bit. An agent might be *technically ready* (has capacity) but the *context isn't receptive* (group is busy) or there's *no real need* (nothing worth responding to). Any one of these missing means the action is wasted or disruptive.

The ternary gate captures this: **group open (−1)**, **agent ready (+1)**, **need present (0)**. All three must align for the gate to fully open. No single condition is sufficient.

## The Key Insight

Three conditions create a richer decision space than you'd expect:

- **3 conditions × 3 states (open/partial/closed) = 27 possible states**
- But only one state means "fire now": all three open
- Partial states create a *gradient* toward readiness — the gate can be "almost open"
- The most common blocker reveals what's preventing action at the system level

This isn't just gate logic. It's a diagnostic instrument. By tracking which condition blocks most often, you learn whether your system is context-starved (group rarely open), capacity-starved (agents always busy), or need-starved (nothing worth acting on).

## Quick Start

```rust
use agent_ternary_gate::*;

// Create a gate with three conditions
let mut gate = TernaryGate::new("response_gate");

gate.set_state(GateCondition::GroupOpen, GateState::Open);     // context is receptive
gate.set_state(GateCondition::AgentReady, GateState::Open);    // agent has capacity
gate.set_state(GateCondition::NeedPresent, GateState::Open);   // real need exists

if gate.should_fire() {
    // All conditions aligned — fire!
}

// What's blocking?
let blockers = gate.blockers(); // which conditions are closed

// Relaxed threshold: fire at 50% alignment
let mut relaxed = TernaryGate::with_threshold("relaxed", 0.5);
```

## Architecture

```
TernaryGate (three-condition convergence gate)
├── GroupOpen (−1)    → GateState: Open / Partial / Closed
├── AgentReady (+1)   → GateState
├── NeedPresent (0)   → GateState
├── alignment_score()  → 0.0–1.0 (average weight)
├── should_fire()      → score ≥ threshold
└── blockers()         → which conditions are closed

GateScheduler (time-aware gate)
├── TernaryGate
├── AlignmentDetector (snapshot history)
├── cooldown_secs      → prevent rapid re-firing
└── check_fire()       → aligned AND not in cooldown

AlignmentDetector (alignment tracking)
├── snapshot(gate)      → record current state
├── alignment_rate()    → historical full-alignment frequency
└── average_alignment() → mean score across history

GateHistory (analytical layer)
├── record(gate, fired) → log a decision
├── fire_rate()         → historical firing frequency
├── most_common_blocker() → diagnostic: what blocks most?
└── average_alignment() → mean gate openness
```

### The Dopamine Analogy

The ternary gate mirrors how dopamine neurons gate learning:

| Condition | Dopamine Analog | Meaning |
|-----------|----------------|---------|
| GroupOpen (−1) | Surprise signal | Is there something new worth updating? |
| AgentReady (+1) | Capacity | Does the agent have resources to process? |
| NeedPresent (0) | Relevance | Is this actually relevant to current goals? |

No surprise = no update. No capacity = no entry. No relevance = no fire. All three must converge.

## API Reference

### GateState

Three states per condition, with numeric weights for alignment scoring.

| State | Weight | Allows? | Meaning |
|-------|--------|---------|---------|
| `Open` | 1.0 | ✓ | Condition fully satisfied |
| `Partial` | 0.5 | ✓ | Somewhat satisfied |
| `Closed` | 0.0 | ✗ | Not satisfied |

### TernaryGate

| Method | Returns | Purpose |
|--------|---------|---------|
| `new(label)` | `TernaryGate` | All conditions start Closed |
| `with_threshold(label, t)` | `TernaryGate` | Custom alignment threshold (0.0–1.0) |
| `set_state(cond, state)` | `()` | Update a condition |
| `get_state(cond)` | `GateState` | Read current state |
| `should_fire()` | `bool` | alignment_score ≥ threshold |
| `is_fully_open()` | `bool` | All three Open |
| `alignment_score()` | `f64` | Average weight (0.0–1.0) |
| `blockers()` | `Vec<GateCondition>` | Which conditions are Closed |
| `reset()` | `()` | Close all conditions |

### GateScheduler

```rust
let gate = TernaryGate::new("scheduled");
let mut scheduler = GateScheduler::new(gate, 300); // 300s cooldown

scheduler.update(GateCondition::GroupOpen, GateState::Open);
scheduler.update(GateCondition::AgentReady, GateState::Open);
scheduler.update(GateCondition::NeedPresent, GateState::Open);

if scheduler.check_fire() {
    println!("Fired {} times total", scheduler.fire_count());
}
```

| Method | Returns | Purpose |
|--------|---------|---------|
| `new(gate, cooldown)` | `GateScheduler` | Wrap a gate with cooldown |
| `update(cond, state)` | `()` | Update a condition |
| `check_fire()` | `bool` | Fire if aligned + not cooling down |
| `force_fire()` | `()` | Override (testing) |
| `fire_count()` | `usize` | Total firings |

### GateHistory

```rust
let mut history = GateHistory::new(1000);
history.record(&gate, fired);

println!("Fire rate: {:.1}%", history.fire_rate() * 100.0);
println!("Most common blocker: {:?}", history.most_common_blocker());
println!("Average alignment: {:.2}", history.average_alignment());
```

| Method | Returns | Purpose |
|--------|---------|---------|
| `new(max_entries)` | `GateHistory` | Bounded history |
| `record(gate, fired)` | `()` | Log a gate decision |
| `fire_rate()` | `f64` | Fraction of entries that fired |
| `most_common_blocker()` | `Option<GateCondition>` | Diagnostic |
| `average_alignment()` | `f64` | Mean alignment score |

## Real-World Example: Monitoring Agent Readiness

```rust
use agent_ternary_gate::*;

let gate = TernaryGate::new("agent-42");
let mut scheduler = GateScheduler::new(gate, 60); // 1-minute cooldown
let mut history = GateHistory::new(500);

// Simulate conditions changing over time
for tick in 0..100 {
    // Update conditions based on environment
    let group_open = if tick % 7 == 0 { GateState::Closed } else { GateState::Open };
    let agent_ready = if tick < 10 { GateState::Partial } else { GateState::Open };
    let need = if tick % 3 == 0 { GateState::Open } else { GateState::Closed };

    scheduler.update(GateCondition::GroupOpen, group_open);
    scheduler.update(GateCondition::AgentReady, agent_ready);
    scheduler.update(GateCondition::NeedPresent, need);

    let fired = scheduler.check_fire();
    history.record(scheduler.gate(), fired);
}

// Diagnostics
println!("Fire rate: {:.1}%", history.fire_rate() * 100.0);
println!("Most common blocker: {:?}", history.most_common_blocker());
// → NeedPresent blocks most often (2/3 of ticks)
```

## Performance

- **O(1) per gate check** — three hash lookups + average
- **O(1) per scheduler check** — gate check + timestamp comparison
- **O(n) for history analysis** — linear scan for diagnostics
- **Zero allocations in hot path** — GateState is Copy, conditions are enum
- **Bounded history** — `max_entries` prevents unbounded growth

## The Deeper Idea

The ternary gate's power isn't in blocking — it's in *diagnosing*. `most_common_blocker()` tells you what's systemically preventing action. If GroupOpen is always the blocker, your agents are ready but the context never aligns. If AgentReady is the bottleneck, you need more capacity. If NeedPresent never opens, your agents are triggered by noise, not signal.

The threshold parameter creates a spectrum from strict (all three must be Open) to permissive (any two of three sufficient). In practice, 0.67 (two of three Open) is a good balance — it allows firing when one condition is Partial but the other two are fully satisfied.

The cooldown mechanism prevents the "machine gun" problem: when conditions briefly align, fire once, then wait. Without cooldown, an agent in a persistently open gate would fire every check cycle. The brain solves this with refractory periods; this crate solves it with `cooldown_secs`.

## Open Questions

- **Condition weighting**: Should all three conditions have equal weight, or should some matter more in certain contexts?
- **Dynamic thresholds**: Should the alignment threshold adapt based on urgency or time pressure?
- **Condition coupling**: When GroupOpen changes, should AgentReady auto-update? Are there causal chains?
- **Partial state semantics**: What does "partially open" mean operationally? Is it a gradient or a probability?
- **Multi-gate composition**: Can gates be composed hierarchically? (A meta-gate gating other gates?)

## Ecosystem Connections

- **`agent-orchestration`** — Fleet dynamics set the GroupOpen condition
- **`agent-groove`** — Timing and feel determine when conditions are checked
- **`agent-dream-cycle`** — Dream cycles change AgentReady (agent goes offline)
- **`agent-phrasing`** — Phrase boundaries are natural moments to re-check gates

## License

MIT
