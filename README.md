# agent-ternary-gate

*The right moment is a ternary gate. Three conditions must align for an agent to fire.*

## What

A three-condition gating mechanism for agent firing decisions, inspired by dopamine gating in the brain. An agent should only act when:

1. **Group is open** (-1 → closed, 0 → partial, +1 → open) — the group isn't locked in a phrase
2. **Agent is ready** — the agent has something to contribute  
3. **Need is present** — someone left space that needs filling

All three must align. No surprise? No update. No space? No entry. No relevance? No fire.

## Based On

Qwen 235B's discovery while reading our essays: "The right moment isn't a point in time. It's a three-condition lock. This is exactly how dopamine gates learning in the brain."

## API

- `TernaryGate` — three-condition gate with alignment detection
- `GateScheduler` — schedule execution only when gate is open, with patience for partial fires
- `GateHistory` — track firing patterns and intervals over time
- `FireDecision` — Fire / PartialFire / Wait

## Usage

```rust
use agent_ternary_gate::*;

let gate = TernaryGate::with_states(
    GateState::Open, GateState::Open, GateState::Open
);
let mut sched = GateScheduler::new(gate, 5);

match sched.try_fire() {
    FireDecision::Fire => println!("GO!"),
    FireDecision::PartialFire => println!("Soft launch"),
    FireDecision::Wait => println!("Not yet"),
}
```
