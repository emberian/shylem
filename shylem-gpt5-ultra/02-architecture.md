## Architecture Overview

Crates (proposed):
- `shylem-core`: Node model, component traits, theme tokens, layout primitives, a11y roles, router/form interfaces.
- `shylem-reactive`: signals/memos/effects, actions/resources, ownership/context, deterministic scheduler hooks.
- `shylem-runtime`: action log, time/random providers, snapshot/restore, replay/time-travel, hot-reload support.
- `shylem-web`: DOM renderer, DOM events, CSS emission, hydration/SSR hooks later.
- `shylem-native`: desktop renderer abstraction; platform events; accessibility mapping.
- `shylem-mobile` (later): iOS/Android renderers.
- `shylem-design`: default themes, tokens, skins, icons.
- `shylem-router`, `shylem-forms`, `shylem-a11y`, `shylem-labs` (gallery/devtools/tests).

### Node Model

```rust
pub enum NodeKind { Div, Row, Col, Grid, Text, Button, Input, Svg, Portal, Custom(&'static str) }

pub struct Node {
  pub kind: NodeKind,
  pub props: Props,        // attributes, event handlers, a11y roles
  pub style: Style,        // resolved from tokens + variants
  pub children: Vec<Node>,
}
```

Renderers map `Node` → platform elements (DOM, native widgets). Layout expressed via Flex/Grid in Style.

### Component Model

```rust
pub trait Component<State> {
  type Props: Serialize + DeserializeOwned;
  fn new(props: Self::Props) -> Self;
  fn view(&self, state: &State, cx: &mut Cx) -> Node;
}
```

Headless components expose parts/slots; skins adapt parts using tokens/variants.

### Reactivity

`Signal<T>`, `Memo<T>`, `Effect`, `Action<I, O>` with explicit ownership and context. Inspired by Leptos but runtime‑agnostic and macro‑optional.

### Runtime (Deterministic)

```rust
pub enum AppEvent { Action(AnyAction), TimeTick(u64), RandSeed(u64), IO(AnyIO) }

pub struct Journal { entries: Vec<AppEvent>, cursor: usize }

pub trait Clock { fn now_ms(&self) -> u64; }
pub trait Rng { fn next_u64(&self) -> u64; }

pub struct Runtime { clock: Box<dyn Clock>, rng: Box<dyn Rng>, journal: Journal }
```

All state transitions are triggered by Actions that the Runtime logs. Snapshots serialize `AppState + UIState + RouterState + FormState + ThemeState`.



