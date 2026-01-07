## Reactivity & Actions

### Signals/Memos/Effects
- Read/Write split for unidirectional data flow
- Owner-based lifecycle; context provision
- Effects are pure functions of signals; side effects emit Actions

### Async `Action<I, O>`
```rust
pub struct Action<I, O> {
  pub input: Signal<Option<I>>,
  pub output: Signal<Option<Result<O, String>>>,
  pub pending: Signal<bool>,
}

impl<I, O> Action<I, O> {
  pub fn run(&self, runtime: &Runtime, f: impl Future<Output = Result<O, String>> + 'static) {
    // set pending, schedule future via runtime, on complete emit ActionLog event
  }
}
```

### Deterministic Scheduling
- Runtime provides `spawn_deterministic` to record completion order
- Clocks and RNG are pluggable and recorded to journal



