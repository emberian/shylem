# Xilem Architecture Specification

## Executive Summary

Xilem is a reactive UI framework for Rust that combines ideas from Elm, SwiftUI, and Flutter. It uses a virtual view tree pattern with efficient diffing to provide minimal updates to a retained widget layer (Masonry). The framework is built on three distinct layers: a reactive data layer (xilem_core), a UI/widget layer (masonry), and a framework integration layer that binds them together.

## Core Architecture

### 1. Layered Design

```
┌─────────────────────────────────────────┐
│         Application Logic               │
│         (User Code)                     │
├─────────────────────────────────────────┤
│         Reactive Layer                  │
│         (xilem_core)                    │
├─────────────────────────────────────────┤
│         Framework Layer                 │
│         (xilem)                         │
├─────────────────────────────────────────┤
│         Widget Layer                    │
│         (masonry)                       │
├─────────────────────────────────────────┤
│         Platform Layer                  │
│         (winit, web_sys)                │
└─────────────────────────────────────────┘
```

### 2. Reactive System Design

#### 2.1 View Trait (Core Abstraction)

The `View` trait is the central reactivity primitive:

```rust
pub trait View<State, Action, Context: ViewPathTracker>: ViewMarker + 'static {
    type Element: ViewElement;
    type ViewState;
    
    fn build(&self, ctx: &mut Context, app_state: &mut State) -> (Self::Element, Self::ViewState);
    fn rebuild(&self, prev: &Self, view_state: &mut Self::ViewState, ctx: &mut Context, element: Mut<'_, Self::Element>, app_state: &mut State);
    fn teardown(&self, view_state: &mut Self::ViewState, ctx: &mut Context, element: Mut<'_, Self::Element>, app_state: &mut State);
    fn message(&self, view_state: &mut Self::ViewState, message: &mut MessageContext, element: Mut<'_, Self::Element>, app_state: &mut State) -> MessageResult<Action>;
}
```

**Key Concepts:**
- `State`: Application state type (user-defined)
- `Action`: Message type for state updates
- `Context`: Tracks view paths for message routing
- `Element`: The retained UI element (widget or DOM node)
- `ViewState`: Internal state maintained across rebuilds

#### 2.2 View Lifecycle

1. **Build Phase**: Initial creation of views and their associated elements
2. **Rebuild Phase**: Incremental updates based on view tree diffing
3. **Message Phase**: Event handling and state updates
4. **Teardown Phase**: Cleanup when views are removed

### 3. Component Composition Patterns

#### 3.1 Basic Composition

Views compose through nesting:
- Container views (flex, grid, zstack) accept child views
- Leaf views (button, label) render content
- Adapter views (lens, memoize) transform data flow

#### 3.2 View Sequences

For dynamic lists of views:
```rust
pub trait ViewSequence<State, Action, Context, Element> {
    type SeqState;
    fn seq_build(&self, ctx: &mut Context, elements: &mut dyn ElementSplice<Element>, app_state: &mut State) -> Self::SeqState;
    fn seq_rebuild(&self, prev: &Self, seq_state: &mut Self::SeqState, ctx: &mut Context, elements: &mut dyn ElementSplice<Element>, app_state: &mut State);
    fn seq_teardown(&self, seq_state: &mut Self::SeqState, ctx: &mut Context, elements: &mut dyn ElementSplice<Element>, app_state: &mut State);
    fn seq_message(&self, seq_state: &mut Self::SeqState, message: &mut MessageContext, app_state: &mut State) -> MessageResult<Action>;
}
```

### 4. View Tree Architecture

#### 4.1 Tree Structure

- Views form a tree where each node can have 0-N children
- Each view has a unique path (sequence of ViewIds) for message routing
- The tree is rebuilt on each state change, but only modified elements are updated

#### 4.2 Diffing Algorithm

The rebuild process compares the new view tree with the previous one:
1. If views are same type and equal, skip rebuild
2. If views are same type but different, call rebuild
3. If views are different types, teardown old and build new

#### 4.3 Optimization Mechanisms

**Memoization**: The `Memoize` view prevents subtree rebuilding when dependencies haven't changed
```rust
pub fn memoize<V, State, Action, Context, Data>(
    data: Data,
    view_fn: impl Fn(&Data) -> V + 'static
) -> Memoize<...>
```

**Type Erasure**: `AnyView` allows dynamic view types while maintaining type safety

**Arc/Rc Optimization**: Views wrapped in Arc/Rc only rebuild if the pointer changes

### 5. Event Handling and State Management

#### 5.1 Message Flow

1. User interaction triggers widget event
2. Widget sends action through Masonry
3. Action routed to view via ViewId path
4. View's message handler updates state
5. App logic re-runs, generating new view tree
6. Framework diffs and updates widgets

#### 5.2 Message Types

```rust
pub enum MessageResult<A> {
    Action(A),      // State changed, rebuild needed
    RequestRebuild, // Request rebuild without state change
    Nop,           // No action needed
    Stale,         // Message is outdated
}
```

#### 5.3 Async Support

- `task` view for spawning async operations
- `RawProxy` for sending messages from async contexts
- Tokio runtime integration for async execution

### 6. Platform Abstraction

#### 6.1 Native Platform (Masonry/Winit)

**Widget Integration**:
- Views create `Pod<Widget>` elements
- Masonry handles layout, painting, accessibility
- Winit provides window management and event loop

**Rendering Pipeline**:
1. Layout pass (constraints → sizes)
2. Compose pass (compute transforms)
3. Paint pass (generate display list)
4. Vello renders to GPU

#### 6.2 Web Platform (xilem_web)

**DOM Integration**:
- Views create DOM nodes directly
- Uses web_sys for browser API access
- Event handlers attached to DOM elements
- Virtual DOM-like diffing for updates

**Key Differences**:
- No intermediate widget layer
- Direct DOM manipulation
- Browser handles layout/rendering
- Different event model (DOM events vs widget events)

### 7. Styling and Theming

#### 7.1 Property System

Views expose properties through the `Style` trait:
```rust
pub trait Style {
    type Props: PropertyTuple;
    fn properties(&mut self) -> &mut Self::Props;
}
```

Properties include:
- Visual: Background, BorderColor, BorderWidth, CornerRadius
- Layout: Padding, margins
- State-based: HoveredBackground, DisabledBackground

#### 7.2 Theming Approach

- Default properties set at app level
- Properties cascade through widget tree
- Individual views can override properties
- No global CSS-like styling system

### 8. Performance Characteristics

#### 8.1 Optimizations

**Retained Mode Benefits**:
- Only changed widgets are updated
- Layout caching for unchanged subtrees
- Efficient GPU rendering with Vello

**View Tree Efficiency**:
- Lightweight view objects (stack allocated where possible)
- Shallow equality checks for rebuild skipping
- Memoization for expensive subtrees

#### 8.2 Memory Model

- Views are temporary (created each frame)
- ViewState persists across frames
- Widgets/Elements are long-lived
- Careful lifetime management to avoid leaks

### 9. Limitations and Constraints

#### 9.1 Current Limitations

**Architectural**:
- No hot reloading support (planned)
- Limited animation system
- Basic accessibility implementation
- No built-in navigation/routing

**Component Library**:
- Limited widget set compared to mature frameworks
- Basic theming capabilities
- No complex components (date pickers, etc.)
- Limited platform-specific customization

**Performance**:
- Full view tree recreation on each update (mitigated by lightweight views)
- No virtual scrolling for large lists (implemented but basic)
- Limited concurrent rendering support

#### 9.2 Design Trade-offs

**Type Safety vs Flexibility**:
- Strong typing prevents runtime errors but increases complexity
- Generic-heavy API can be difficult to understand
- Type erasure boundaries needed for dynamic UIs

**Simplicity vs Power**:
- Explicit state management (no hidden magic)
- Manual optimization points (memoization)
- No automatic batching of updates

### 10. Extension Points

#### 10.1 Custom Views

Implement the `View` trait:
1. Define Element type (widget or DOM node)
2. Implement build/rebuild/teardown/message
3. Handle ViewState for persistence

#### 10.2 Custom Widgets (Masonry)

Implement the `Widget` trait:
1. Handle events
2. Implement layout
3. Paint to canvas
4. Provide accessibility info

#### 10.3 Platform Integration

- Custom event loop integration possible
- Alternative rendering backends (replace Vello)
- Custom window management

### 11. Unique Characteristics

**What Makes Xilem Different**:

1. **Rust-First Design**: Leverages Rust's ownership system rather than fighting it
2. **No Mutability Tricks**: No RefCell/Mutex in core architecture
3. **Explicit Rebuilding**: Developer controls when views rebuild
4. **Type-Safe Routing**: ViewId paths ensure compile-time correct message routing
5. **Platform Flexibility**: Same View trait works for native and web
6. **Testing Focus**: Built-in test harness with screenshot testing
7. **Performance Transparency**: Clear performance model with explicit optimization points

### 12. Comparison with Other Frameworks

**vs React/Vue**:
- Compile-time type safety
- No virtual DOM overhead on native
- Explicit state management
- No hooks or lifecycle methods

**vs SwiftUI**:
- Cross-platform by design
- Open source with no platform lock-in
- More explicit state management
- Less magic, more control

**vs Flutter**:
- Native Rust instead of Dart
- Direct platform integration (no engine)
- Smaller binary size
- Better performance potential

**vs Elm**:
- Similar architecture but in Rust
- Better performance
- Native and web targets
- More flexible message handling

### 13. Future Directions

**Planned Features**:
- Hot reloading support
- Improved animation system
- Richer component library
- Better developer tooling
- Enhanced accessibility
- Incremental rendering optimizations

**Research Areas**:
- Concurrent rendering
- Partial hydration for web
- Cross-platform component sharing
- Advanced layout systems
- Declarative animations

## Implementation Guidelines

### Building Applications

1. **State Design**: Keep app state flat and normalized
2. **View Composition**: Prefer small, focused components
3. **Performance**: Use memoization for expensive computations
4. **Event Handling**: Keep callbacks simple, delegate to methods
5. **Testing**: Write view tests using TestHarness

### Framework Extension

1. **Custom Views**: Start with composition before creating new views
2. **Platform Features**: Use platform-specific code sparingly
3. **Async Operations**: Always handle cleanup in teardown
4. **Resource Management**: Free resources explicitly

## Conclusion

Xilem represents a pragmatic approach to reactive UI in Rust, prioritizing type safety, performance transparency, and developer control. While still evolving, it provides a solid foundation for building cross-platform applications with a consistent programming model across native and web platforms. The framework's limitations primarily stem from its youth rather than fundamental architectural constraints, suggesting strong potential for future growth and refinement.