# Leptos Core Survey: Reactive Primitives & Component Patterns

## Executive Summary

This document provides an in-depth analysis of Leptos's reactive primitives and component composition patterns that can be adopted for Shylem without heavy macro usage. The key insight is that Leptos's power comes from its fine-grained reactive graph built on minimal core traits, not from its macros.

## Core Reactive Primitive Patterns

### 1. Signal Architecture

**Arc-based Reference Counted Signals**:
```rust
// Core signal creation pattern
pub fn arc_signal<T>(value: T) -> (ArcReadSignal<T>, ArcWriteSignal<T>) {
    ArcRwSignal::new(value).split()
}

// Split read/write pattern prevents accidental loops
pub struct ArcRwSignal<T> {
    value: Arc<RwLock<T>>,
    inner: Arc<RwLock<SubscriberSet>>,
}
```

**Key Insights**:
- Signals split into read/write halves to prevent accidental read-while-writing
- Arc-based for cross-thread safety, with LocalStorage variants for single-thread performance
- Built on standard library primitives (RwLock) for reliability

### 2. Effect System

**Async Effect Scheduling**:
```rust
Effect::new(move |prev_value: Option<T>| -> T {
    // Effect runs on next async tick
    // Automatically tracks dependencies
    // Returns value for next run
});
```

**Key Insights**:
- Effects are spawned as async tasks, making them runtime-agnostic
- Automatic dependency tracking via observer pattern
- Previous value available for comparison/cleanup
- Dynamic dependency tracking (only active branches are tracked)

### 3. Computed Values (Memos)

**Lazy Evaluation with Caching**:
```rust
let memo = Memo::new(move |prev: Option<&T>| {
    expensive_computation(signal.get())
});
```

**Key Insights**:
- Only run when first accessed (lazy)
- Only re-run when dependencies change
- Only notify if result actually changes (using PartialEq)
- Perfect for expensive derivations

## Essential Trait Architecture

### Core Trait Hierarchy

```rust
// Base traits
trait Track         // Subscribe to changes
trait Notify        // Notify subscribers
trait ReadUntracked // Read without tracking
trait Write         // Mutable access

// Derived traits (auto-implemented)
trait WithUntracked: ReadUntracked          // Apply closure
trait With: ReadUntracked + Track           // Apply closure + track
trait GetUntracked: WithUntracked + Clone   // Clone value
trait Get: GetUntracked + Track             // Clone value + track
trait Update: Write                         // Update in-place
trait Set: Update                           // Replace value
```

### Key Design Principles

1. **Composition over Implementation**: Most traits are blanket implemented based on simpler base traits
2. **Fallible Operations**: All traits have `try_*` variants that return `Option` for disposed signals
3. **Minimal Base Requirements**: Only need to implement 2-3 base traits to get full functionality

## Component Patterns Without Macros

### 1. Builder Pattern Components

```rust
// Leptos without macros
pub fn counter(initial: i32, step: u32) -> impl IntoView {
    let count = RwSignal::new(Count::new(initial, step));
    
    div()
        .child((
            button()
                .on(ev::click, move |_| count.update(Count::clear))
                .child("Clear"),
            span().child(("Value: ", move || count.get().value(), "!")),
            button()
                .on(ev::click, move |_| count.update(Count::increase))
                .child("+1"),
        ))
}
```

### 2. Reactive Closures

```rust
// "Derived signals" - just closures that capture signals
let double_count = move || count.get() * 2;

// Components are functions that return IntoView
let my_component = move || {
    div().child(format!("Double: {}", double_count()))
};
```

### 3. Slice Pattern for State Management

```rust
#[derive(Clone, Debug)]
struct GlobalState {
    count: u32,
    name: String,
}

let state = RwSignal::new(GlobalState::default());

// Create focused "slices"
let (count, set_count) = create_slice(
    state,
    |state| state.count,           // getter
    |state, n| state.count = n,    // setter
);

let (name, set_name) = create_slice(
    state,
    |state| state.name.clone(),
    |state, n| state.name = n,
);
```

## Ergonomic Improvements Possible Without Macros

### 1. Node-Based Component Builder API

Instead of `view!` macro, we could have:
```rust
// Current Leptos approach
div().child(button().on(click, handler))

// Potential Shylem approach
Node::div()
    .child(Node::button().on_click(handler))
    .class("my-class")
    .when(condition, |node| node.class("active"))
```

### 2. Signal Transformation Chains

```rust
// Composable signal transformations
let transformed = signal
    .map(|x| x * 2)
    .filter(|x| *x > 10)
    .debounce(300)
    .throttle(100);
```

### 3. Reactive Context Pattern

```rust
// Context without macros
let theme_context = create_context(Theme::Dark);

// In child components
let theme = use_context::<Theme>();
```

## Key Pitfalls to Avoid

### 1. Signal Access Patterns

**❌ Avoid**:
```rust
// Reading signals in setters (creates loops)
set_count(count.get() + 1);

// Synchronous loops
Effect::new(|_| other_signal.set(some_signal.get()));
```

**✅ Prefer**:
```rust
// Use update for in-place modifications
count.update(|n| *n += 1);

// Use memos for derived values
let derived = Memo::new(move |_| some_signal.get() * 2);
```

### 2. Memory Management

**❌ Avoid**:
```rust
// Creating signals in effects (memory leaks)
Effect::new(|_| {
    let new_signal = create_signal(0); // Leaks!
});
```

**✅ Prefer**:
```rust
// Create signals outside effects
let signal = create_signal(0);
Effect::new(move |_| {
    signal.set(compute_value());
});
```

### 3. Dispose Handling

**❌ Avoid**:
```rust
// Not checking if signal is disposed
signal.set(value); // May panic!
```

**✅ Prefer**:
```rust
// Use try_ variants for safety
if signal.try_set(value).is_some() {
    // Signal was disposed
}
```

## Most Valuable Leptos-Use Patterns to Port

### 1. `use_toggle` - Boolean State Management
```rust
pub fn use_toggle(initial: bool) -> UseToggleReturn {
    let (value, set_value) = signal(initial);
    let toggle = move || set_value.update(|v| *v = !*v);
    UseToggleReturn { toggle, value, set_value }
}
```

### 2. `signal_debounced` - Temporal Signal Filtering
```rust
pub fn signal_debounced<T>(signal: Signal<T>, delay: f64) -> Signal<T> {
    // Debounce signal changes using setTimeout
    // Critical for user input handling
}
```

### 3. `use_local_storage` - Persistent State
```rust
pub fn use_local_storage<T>(key: String) -> (Signal<T>, WriteSignal<T>, ClearFn) {
    // Sync signal with browser localStorage
    // Handles serialization/deserialization
}
```

### 4. `use_element_size` - Reactive DOM Measurements
```rust
pub fn use_element_size(element: NodeRef) -> Signal<(f64, f64)> {
    // ResizeObserver-based reactive measurements
    // Essential for responsive layouts
}
```

### 5. `use_event_listener` - Declarative Event Handling
```rust
pub fn use_event_listener<T>(target: EventTarget, event: &str, handler: impl Fn(T)) {
    // Automatically manages event listener lifecycle
    // Cleans up when component unmounts
}
```

### 6. `use_interval` - Reactive Timing
```rust
pub fn use_interval(callback: impl Fn(), delay: f64) -> UseIntervalReturn {
    // setInterval with reactive start/stop control
    // Automatically cleans up
}
```

### 7. `use_media_query` - Responsive Design
```rust
pub fn use_media_query(query: &str) -> Signal<bool> {
    // matchMedia-based reactive breakpoint detection
    // Critical for responsive components
}
```

### 8. `use_clipboard` - System Integration
```rust
pub fn use_clipboard() -> UseClipboardReturn {
    // Navigator clipboard API integration
    // Provides read/write/permission signals
}
```

### 9. `watch_pausable` - Effect Control
```rust
pub fn watch_pausable<T>(source: Signal<T>, callback: impl Fn(&T)) -> PausableWatch {
    // Effect that can be paused/resumed
    // Useful for performance optimization
}
```

### 10. `signal_throttled` - Performance Optimization
```rust
pub fn signal_throttled<T>(signal: Signal<T>, delay: f64) -> Signal<T> {
    // Throttle signal updates for performance
    // Complementary to debounce
}
```

## Concrete API Proposals for Shylem

### 1. Core Signal API

```rust
// Shylem signal creation
pub fn signal<T>(value: T) -> (ReadSignal<T>, WriteSignal<T>);
pub fn rw_signal<T>(value: T) -> RwSignal<T>;
pub fn memo<T>(f: impl Fn() -> T) -> Memo<T> where T: PartialEq;

// Effect creation
pub fn effect(f: impl Fn() + 'static);
pub fn watch<T>(source: ReadSignal<T>, f: impl Fn(&T));
```

### 2. Node-Based Component System

```rust
// Shylem component builder
impl Node {
    pub fn div() -> Node;
    pub fn button() -> Node;
    pub fn text(content: impl Into<TextContent>) -> Node;
    
    pub fn child(self, child: impl IntoNode) -> Self;
    pub fn children<I>(self, children: I) -> Self 
    where I: IntoIterator<Item = impl IntoNode>;
    
    pub fn class(self, class: impl IntoClass) -> Self;
    pub fn style(self, key: &str, value: impl IntoStyleValue) -> Self;
    pub fn attr(self, key: &str, value: impl IntoAttrValue) -> Self;
    
    pub fn on_click(self, handler: impl ClickHandler) -> Self;
    pub fn on_input(self, handler: impl InputHandler) -> Self;
    
    // Conditional rendering
    pub fn when(self, condition: impl IntoBool, f: impl FnOnce(Node) -> Node) -> Self;
    pub fn show(self, condition: impl IntoBool) -> Self;
}
```

### 3. Reactive Utilities Integration

```rust
// Core utilities built into the system
pub mod reactive {
    pub use crate::{signal, rw_signal, memo, effect, watch};
    
    pub fn debounced<T>(signal: ReadSignal<T>, delay: Duration) -> ReadSignal<T>;
    pub fn throttled<T>(signal: ReadSignal<T>, delay: Duration) -> ReadSignal<T>;
    pub fn toggle(initial: bool) -> (ReadSignal<bool>, impl Fn());
    pub fn interval(callback: impl Fn(), delay: Duration) -> impl Fn();
}
```

### 4. Context System

```rust
// Context without macros
pub fn provide_context<T>(value: T) -> ContextProvider<T>;
pub fn use_context<T>() -> Option<ReadSignal<T>>;
pub fn expect_context<T>() -> ReadSignal<T>;

// Usage
let theme_provider = provide_context(Theme::Dark);
theme_provider.wrap(my_app())
```

## Implementation Recommendations

### 1. Start with Core Traits
- Implement the minimal trait hierarchy first
- Focus on `Track`, `ReadUntracked`, `Write`, and `Notify` as base traits
- Auto-implement derived traits through blanket implementations

### 2. Signal Implementation Priority
1. Arc-based signals for thread safety
2. Local storage variants for performance
3. Computed values (memos) with equality checking
4. Effect system with async scheduling

### 3. Component System Evolution
1. Start with builder pattern (no macros)
2. Add reactive closures for derived values
3. Implement slice pattern for state management
4. Add conditional rendering utilities

### 4. Utility Library
- Port the 10 most valuable leptos-use patterns
- Focus on temporal filtering (debounce/throttle)
- Add DOM integration utilities
- Implement persistent state management

## Conclusion

Leptos's strength lies in its fine-grained reactive primitives built on a minimal trait system, not in its macro system. By adopting the core reactive patterns and building a Node-based component API, Shylem can achieve similar ergonomics and performance without the complexity of macro-heavy code generation.

The key insight is that reactivity should be transparent and composable, with signals that automatically track dependencies and effects that run asynchronously to avoid blocking the main thread. The component system should favor composition over inheritance, with builder patterns that work naturally with Rust's ownership model.