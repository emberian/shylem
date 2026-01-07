# Xilem Reactive Core Internals

## Overview

The reactive core (`xilem_core`) provides the fundamental abstractions for Xilem's reactivity system. It is platform-agnostic and can be used to implement reactive UIs in different domains (native widgets, web DOM, terminal UIs, etc.).

## Core Components

### 1. View Trait Implementation Details

#### 1.1 ViewMarker Trait

```rust
pub trait ViewMarker {}
```

**Purpose**: Solves Rust orphan rule conflicts between View and ViewSequence implementations. Required alongside every View implementation to prevent trait coherence issues with generic types like `Vec<_>` and `Option<_>`.

#### 1.2 ViewPathTracker

```rust
pub trait ViewPathTracker {
    fn environment(&mut self) -> &mut Environment;
    fn push_id(&mut self, id: ViewId);
    fn pop_id(&mut self);
    fn view_path(&mut self) -> &[ViewId];
    fn with_id<R>(&mut self, id: ViewId, f: impl FnOnce(&mut Self) -> R) -> R;
}
```

**Purpose**: Maintains the current path in the view tree for message routing. Each platform implements this to track widget-to-view mappings.

#### 1.3 ViewId

```rust
pub struct ViewId(u64);
```

**Key Properties**:
- Not globally unique, only meaningful within parent context
- Can encode indices and generations
- Used for efficient message routing
- Lightweight (8 bytes)

### 2. Message System

#### 2.1 MessageContext

```rust
pub struct MessageContext {
    id_path: Vec<ViewId>,
    message: DynMessage,
    environment: Environment,
}
```

**Lifecycle**:
1. Created when event occurs
2. Routed through view tree using id_path
3. Views consume path segments during routing
4. Carries environment for context propagation

#### 2.2 DynMessage

Type-erased message container using `Box<dyn Any>`. Allows different message types throughout the tree while maintaining type safety at consumption points.

#### 2.3 MessageResult

```rust
pub enum MessageResult<A> {
    Action(A),      // Bubble action up, trigger rebuild
    RequestRebuild, // Request rebuild without action
    Nop,           // No effect
    Stale,         // Message is outdated/invalid
}
```

**Semantics**:
- `Action`: State mutation occurred, parent should handle
- `RequestRebuild`: Internal change needs re-render (e.g., async completion)
- `Nop`: Message handled, no further action
- `Stale`: Message arrived after view was removed/changed

### 3. Element System

#### 3.1 ViewElement Trait

```rust
pub trait ViewElement {
    type Mut<'a>;
}
```

Represents the retained element (widget, DOM node) that a view manages. The `Mut` type provides mutable access during rebuild/teardown.

#### 3.2 SuperElement

```rust
pub trait SuperElement<Child: ViewElement, Context>: ViewElement {
    fn upcast(ctx: &mut Context, child: Child) -> Self;
    fn with_downcast_val<R>(
        this: Self::Mut<'_>,
        f: impl FnOnce(Mut<'_, Child>) -> R
    ) -> (Self::Mut<'_>, R);
}
```

Enables type erasure and downcasting for heterogeneous collections (e.g., `Pod<dyn Widget>`).

### 4. View Implementations

#### 4.1 Memoize View

```rust
pub struct Memoize<Data, V, F> {
    data: Data,
    view_fn: F,
}

struct MemoizeState<Data, ViewState> {
    data: Data,
    view: Option<V>,
    view_state: ViewState,
    dirty: bool,
}
```

**Algorithm**:
1. Compare new data with cached data
2. If equal and not dirty, skip rebuild
3. If different, regenerate view and rebuild
4. Cache new data for next comparison

**Performance Impact**: Prevents entire subtree recreation when data unchanged.

#### 4.2 AnyView

```rust
pub struct AnyView<State, Action, Context, Element> {
    inner: Box<dyn AnyViewInner<State, Action, Context, Element>>,
}
```

**Use Cases**:
- Dynamic view types based on state
- Plugin systems
- Conditional rendering with different types

**Trade-offs**:
- Dynamic dispatch overhead
- Loss of concrete type information
- Heap allocation for boxed view

#### 4.3 Lens View

```rust
pub struct Lens<V, F, ParentState, ChildState, Action, Context> {
    view: V,
    lens_fn: F,
}
```

**Purpose**: Adapts parent state to child state, enabling component reuse with different state shapes.

**Implementation**:
```rust
fn build(&self, ctx: &mut Context, parent: &mut ParentState) -> (Element, ViewState) {
    let child_state = (self.lens_fn)(parent);
    self.view.build(ctx, child_state)
}
```

#### 4.4 MapMessage/MapState

Transform actions and state between parent and child views:

```rust
pub struct MapMessage<V, State, ParentAction, ChildAction, Context, F> {
    view: V,
    map_fn: F,
}
```

Enables bidirectional data flow transformation.

### 5. ViewSequence System

#### 5.1 Core Trait

```rust
pub trait ViewSequence<State, Action, Context, Element> {
    type SeqState;
    
    fn seq_build(&self, ctx: &mut Context, elements: &mut dyn ElementSplice<Element>, app_state: &mut State) -> Self::SeqState;
    fn seq_rebuild(&self, prev: &Self, seq_state: &mut Self::SeqState, ctx: &mut Context, elements: &mut dyn ElementSplice<Element>, app_state: &mut State);
    fn seq_teardown(&self, seq_state: &mut Self::SeqState, ctx: &mut Context, elements: &mut dyn ElementSplice<Element>, app_state: &mut State);
    fn seq_message(&self, seq_state: &mut Self::SeqState, message: &mut MessageContext, app_state: &mut State) -> MessageResult<Action>;
}
```

#### 5.2 ElementSplice

```rust
pub trait ElementSplice<Element> {
    fn insert(&mut self, element: Element);
    fn mutate(&mut self, f: impl FnOnce(Mut<'_, Element>));
    fn skip(&mut self, n: usize);
    fn delete(&mut self, n: usize);
}
```

**Purpose**: Abstraction for efficiently updating sequences of elements.

**Operations**:
- `insert`: Add new element at current position
- `mutate`: Modify existing element in place
- `skip`: Move past unchanged elements
- `delete`: Remove elements

#### 5.3 Implementations

**Vec Implementation**:
```rust
impl<V, State, Action, Context, Element> ViewSequence for Vec<V>
where V: View<State, Action, Context, Element = Element>
```

**Tuple Implementation**: (up to 32 elements)
```rust
impl<V1, V2, State, Action, Context, Element> ViewSequence for (V1, V2)
where
    V1: View<State, Action, Context, Element = Element>,
    V2: View<State, Action, Context, Element = Element>,
```

### 6. Environment System

#### 6.1 Environment Container

```rust
pub struct Environment {
    map: HashMap<TypeId, Box<dyn Any>>,
}
```

**Purpose**: Provides context injection without explicit prop drilling.

**Usage Pattern**:
```rust
fn with_context<T: 'static>(value: T, view: impl View) -> WithContext<T, V> {
    // Injects value into environment
}

fn on_action_with_context<T>(f: impl Fn(&T, &mut State, Action)) -> OnActionWithContext<F> {
    // Extracts value from environment
}
```

### 7. Async Integration

#### 7.1 AsyncCtx

```rust
pub struct AsyncCtx {
    view_path: Arc<[ViewId]>,
    proxy: Arc<dyn RawProxy>,
}
```

**Lifecycle**:
1. Created during view build
2. Passed to async tasks
3. Sends messages back to view
4. Invalidated on view teardown

#### 7.2 RawProxy

```rust
pub trait RawProxy: Send + Sync {
    fn send_message(&self, path: Arc<[ViewId]>, message: SendMessage) -> Result<(), ProxyError>;
    fn dyn_debug(&self) -> &dyn Debug;
}
```

**Thread Safety**: Arc + Send + Sync enables cross-thread message passing.

### 8. Optimization Strategies

#### 8.1 Arc/Rc Pointer Equality

```rust
impl<V> View for Arc<V> {
    fn rebuild(&self, prev: &Self, ...) {
        if !Arc::ptr_eq(self, prev) {
            self.deref().rebuild(prev.deref(), ...);
        }
    }
}
```

**Benefit**: Skip rebuild when sharing immutable views.

#### 8.2 Dirty Flags

```rust
struct RcState<ViewState> {
    view_state: ViewState,
    dirty: bool,
}
```

**Purpose**: Track async updates that require rebuilds even when view unchanged.

#### 8.3 PhantomView

```rust
pub struct PhantomView<State, Action, Context> {
    phantom: PhantomData<fn() -> (State, Action, Context)>,
}
```

**Zero-cost abstraction**: Placeholder view with no runtime overhead.

### 9. Memory Management

#### 9.1 Lifetime Strategy

- Views: Temporary, arena-like allocation preferred
- ViewState: Persistent across frames, heap allocated
- Elements: Long-lived, managed by platform layer
- Messages: Short-lived, stack allocated when possible

#### 9.2 Cleanup Protocol

1. `teardown` called when view removed
2. Cancel async tasks
3. Remove event handlers
4. Free ViewState resources
5. Element cleanup handled by platform

### 10. Type System Patterns

#### 10.1 Associated Types

Heavy use of associated types for flexibility:
- `View::Element`: Platform-specific element type
- `View::ViewState`: Internal state type
- `ViewSequence::SeqState`: Sequence state type

#### 10.2 Higher-Ranked Trait Bounds (HRTB)

Used for closures that work with any lifetime:
```rust
F: for<'a> Fn(&'a mut State) -> Action
```

#### 10.3 Type Erasure Boundaries

Strategic use of `dyn Any` and trait objects for:
- Message passing
- Environment storage
- Dynamic views

### 11. Performance Considerations

#### 11.1 Allocation Patterns

**Minimize Allocations**:
- Views often on stack
- Reuse ViewState allocations
- Pool temporary buffers

**Strategic Boxing**:
- Box large views to reduce stack usage
- Box for type erasure boundaries
- Avoid boxing in hot paths

#### 11.2 Diffing Efficiency

**Fast Path Checks**:
1. Pointer equality (Arc/Rc)
2. Type equality (TypeId)
3. Shallow structural equality
4. Deep equality (last resort)

#### 11.3 Message Routing

**O(depth) Complexity**: Linear in tree depth, not total nodes.

**Optimizations**:
- Direct widget ID to path mapping
- Skip subtrees without handlers
- Early termination on stale messages

## Design Decisions and Rationale

### Why ViewMarker?

Rust's orphan rules prevent implementing both View and ViewSequence for types like Vec<T> where T implements View. ViewMarker acts as a discriminator trait.

### Why ViewState?

Separates ephemeral view data from persistent state, enabling:
- Efficient diffing
- Async task management
- Resource lifecycle management

### Why Not Virtual DOM?

Xilem uses direct diffing on Rust structs instead of a separate virtual DOM:
- Better performance (no JS bridge on web)
- Type safety throughout
- Simpler mental model
- Lower memory overhead

### Why Explicit Rebuilds?

Unlike automatic reactive systems, Xilem requires explicit rebuild triggers:
- Predictable performance
- No hidden magic
- Easier debugging
- Better for large apps

## Future Considerations

### Hot Reloading Architecture

Planned split into app process (logic) and display process (rendering):
- App process can restart quickly
- Display process maintains UI state
- Communication via IPC/shared memory

### Incremental Computing

Research into incremental computation for:
- Large list updates
- Complex derived state
- Animation systems

### Concurrent Rendering

Exploring concurrent view building:
- Parallel tree construction
- Priority-based updates
- Time-sliced rendering