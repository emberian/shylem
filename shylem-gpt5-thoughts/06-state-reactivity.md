## State, Reactivity, Actions

### Signals/Stores (Minimal)

- `Signal<T>` with `get/set/subscribe`
- `Memo<T>` derived from signals
- `Effect` side effects that run on changes

No macros required initially; later we can add proc-macros for ergonomics.

### Actions

- `Action<T>` wraps async work; carries pending/data/error
- Integrates with forms and buttons (disabled while pending)

### Global App State

- `AppState` remains app-defined. Components receive closures that mutate `&mut AppState` safely.
- Encourage domain stores for larger apps (AuthStore, SessionStore, SettingsStore).


