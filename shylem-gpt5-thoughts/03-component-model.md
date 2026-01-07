## Component Model

### Goals
- Predictable, typed props/state
- Headless-first with skin separation
- Ergonomic closures for events
- Server-only and client-only portability later (SSR)

### Traits

```rust
pub trait View<State> {
    fn build(&self, state: &State) -> Node;
}

pub trait Component<State>: Sized {
    type Props;
    fn new(props: Self::Props) -> Self;
    fn view(&self) -> impl View<State>;
}
```

`Node` is a platform-agnostic virtual element:

```rust
pub struct Node {
    pub kind: NodeKind,         // Div, Row, Text, Button, Svg, etc.
    pub props: NodeProps,       // attrs, events, resolved styles
    pub children: Vec<Node>,
}
```

### Headless + Skin Pattern

- Example: `Button` exposes states (default, hover, active, disabled, loading) and ARIA role.
- Skin maps to visuals using tokens and variants: `ButtonSkin::SolidPrimarySm`.

```rust
pub struct ButtonProps<State> {
    pub label: String,
    pub on_click: Option<Box<dyn Fn(&mut State) + Send + Sync>>,
    pub disabled: bool,
    pub variant: ButtonVariant,
    pub size: ControlSize,
}
```

### Async Actions

```rust
pub struct Action<T> {
    pub pending: bool,
    pub data: Option<T>,
    pub error: Option<String>,
}

impl<T> Action<T> {
    pub fn run<F, Fut>(&mut self, state: &mut AppState, f: F)
    where F: FnOnce(&mut AppState) -> Fut,
          Fut: std::future::Future<Output = Result<T, String>> + 'static {
        // set pending, spawn, update data/error
    }
}
```

### Composition

- Views compose via `Node` trees, not tuples with arity limits.
- Layout primitives: `Stack { direction, gap, align, justify }`, `Grid { cols, gap }`, `Box { padding, margin }`.


