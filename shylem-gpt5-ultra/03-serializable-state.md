## Serializable State Model

### Goals
- Persist and restore full app state, including transient UI state
- Deterministic replay via action log (time/rand/IO injected)
- Enable hot reload preserving state across code changes

### State Surfaces
- `AppState`: domain state (business data)
- `UIState`: component‑local/transient state captured via headless parts (focus, open/closed, hover, selection)
- `RouterState`: current route, stack/history
- `FormState`: values, touched, errors, submission status
- `ThemeState`: current theme/mode/overrides

All derive `Serialize/Deserialize` (with `#[serde(skip)]` escape hatches for non‑serializable resources).

### Actions

```rust
#[derive(Serialize, Deserialize, Clone)]
pub enum Action {
  Navigate(Route),
  SetTheme(ThemeMode),
  FormSubmit { id: FormId, payload: serde_json::Value },
  ButtonClick { id: ElementId },
  // domain actions ...
}
```

Actions are the sole mutators. Effects may emit Actions. Runtime logs each action with a timestamp and seed.

### Snapshots & Replay

```rust
pub struct Snapshot {
  pub app: AppState,
  pub ui: UIState,
  pub router: RouterState,
  pub forms: FormsState,
  pub theme: ThemeState,
}

impl Runtime {
  pub fn snapshot(&self) -> Snapshot { /* serialize */ }
  pub fn restore(&mut self, snap: Snapshot) { /* deserialize */ }
  pub fn replay(&mut self, from: usize, to: usize) { /* deterministic */ }
}
```

### Hot Reload
- Editor plugin triggers code reload
- Runtime retains Snapshot + Journal cursor
- New code version rebuilds components, restores state, continues from cursor



