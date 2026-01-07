# Shylem Architecture Design

## Overview

Shylem's architecture is designed to provide a production-ready component library and reactive framework on top of Xilem, with cross-platform support and excellent developer ergonomics.

## Core Architecture Layers

### 1. Reactive Core Layer (`shylem_reactive`)

The foundation providing Leptos-inspired reactive primitives that work with Xilem's architecture.

```rust
// Signal System
pub struct Signal<T> {
    id: SignalId,
    value: Rc<RefCell<T>>,
    subscribers: Rc<RefCell<Vec<EffectId>>>,
}

pub struct ReadSignal<T> {
    signal: Signal<T>,
}

pub struct WriteSignal<T> {
    signal: Signal<T>,
}

// Effect System
pub struct Effect {
    id: EffectId,
    f: Box<dyn Fn()>,
    dependencies: Vec<SignalId>,
}

// Resource System for Async
pub struct Resource<T, S> {
    source: Signal<S>,
    fetcher: Box<dyn Fn(S) -> Future<Output = T>>,
    value: Signal<Option<Result<T, Error>>>,
    loading: Signal<bool>,
}

// Memo for Computed Values
pub struct Memo<T> {
    compute: Box<dyn Fn() -> T>,
    value: Signal<Option<T>>,
    dependencies: Vec<SignalId>,
}
```

### 2. Component Model Layer (`shylem_components`)

High-level component abstractions that bridge reactive primitives with Xilem views.

```rust
// Component Trait
pub trait Component: 'static {
    type Props;
    type State;
    
    fn create(props: Self::Props) -> (Self::State, impl View);
    fn update(&mut self, props: Self::Props);
    fn view(&self) -> impl View;
}

// Component Builder Pattern
pub struct ComponentBuilder<C: Component> {
    props: C::Props,
    children: Vec<Box<dyn View>>,
    class: Option<String>,
    style: Option<Style>,
}

// Example Component
pub struct Button {
    label: ReadSignal<String>,
    on_click: Callback<()>,
    variant: ButtonVariant,
    size: ComponentSize,
}

impl Component for Button {
    type Props = ButtonProps;
    type State = ButtonState;
    
    fn view(&self) -> impl View {
        xilem::button(self.label.get())
            .on_click(self.on_click.clone())
            .class(self.variant.class())
            .style(self.size.style())
    }
}
```

### 3. Styling & Theming Layer (`shylem_style`)

Comprehensive theming system with design tokens and style composition.

```rust
// Design Tokens
pub struct DesignTokens {
    // Colors
    pub primary: Color,
    pub secondary: Color,
    pub success: Color,
    pub warning: Color,
    pub error: Color,
    pub background: Color,
    pub surface: Color,
    pub text: Color,
    
    // Typography
    pub font_family: String,
    pub font_sizes: FontSizes,
    pub font_weights: FontWeights,
    pub line_heights: LineHeights,
    
    // Spacing
    pub spacing: SpacingScale,
    
    // Borders & Shadows
    pub border_radius: BorderRadiusScale,
    pub shadows: ShadowScale,
}

// Theme Provider
pub struct Theme {
    tokens: DesignTokens,
    components: ComponentThemes,
    mode: ThemeMode,
}

// Style Composition
pub struct Style {
    properties: HashMap<String, StyleValue>,
}

impl Style {
    pub fn compose(&mut self, other: Style) -> Self {
        // Merge styles with precedence
    }
    
    pub fn responsive(self, breakpoints: Breakpoints) -> ResponsiveStyle {
        // Create responsive variants
    }
}

// CSS-in-Rust
pub fn styled<V: View>(view: V) -> StyledView<V> {
    StyledView {
        view,
        styles: Style::new(),
    }
}
```

### 4. Platform Abstraction Layer (`shylem_platform`)

Unified API across different rendering targets.

```rust
// Platform Trait
pub trait Platform {
    type View;
    type Event;
    type Context;
    
    fn render_view(&self, view: &dyn View) -> Self::View;
    fn handle_event(&mut self, event: Self::Event);
    fn get_context(&self) -> &Self::Context;
}

// Native Platform (via Xilem/Masonry)
pub struct NativePlatform {
    window: masonry::Window,
    context: xilem::Context,
}

// Web Platform (via web-sys)
pub struct WebPlatform {
    document: web_sys::Document,
    root: web_sys::Element,
}

// Platform-Specific Components
pub trait PlatformComponent {
    fn render_native(&self) -> xilem::View;
    fn render_web(&self) -> web_sys::Element;
    fn render_mobile(&self) -> MobileView;
}
```

### 5. State Management Layer (`shylem_state`)

Multiple state management patterns for different use cases.

```rust
// Store Pattern (like Leptos)
#[derive(Store)]
pub struct AppStore {
    #[store(nested)]
    pub user: UserStore,
    
    #[store(nested)]
    pub settings: SettingsStore,
    
    pub notifications: Signal<Vec<Notification>>,
}

// Context API
pub struct Context<T> {
    value: Rc<RefCell<T>>,
}

impl<T> Context<T> {
    pub fn provide<V: View>(value: T, child: V) -> ContextProvider<T, V> {
        ContextProvider { value, child }
    }
    
    pub fn use_context<T>() -> Option<Rc<RefCell<T>>> {
        // Get from context
    }
}

// Actions for Async Operations
pub struct Action<I, O> {
    input: WriteSignal<Option<I>>,
    output: ReadSignal<Option<Result<O, Error>>>,
    pending: ReadSignal<bool>,
}
```

### 6. Router & Navigation (`shylem_router`)

Type-safe routing inspired by Leptos Router.

```rust
// Route Definition
#[derive(Route)]
pub enum AppRoute {
    #[route("/")]
    Home,
    
    #[route("/user/:id")]
    User { id: String },
    
    #[route("/posts")]
    Posts(PostsRoute),
}

// Router Component
pub struct Router {
    routes: Vec<Route>,
    current: Signal<AppRoute>,
}

// Navigation
pub fn use_navigate() -> Navigate {
    Navigate {
        push: |route| { /* ... */ },
        replace: |route| { /* ... */ },
        back: || { /* ... */ },
    }
}

// Route Guards
pub trait RouteGuard {
    fn can_activate(&self, route: &Route) -> bool;
    fn can_deactivate(&self, route: &Route) -> bool;
}
```

### 7. Forms & Validation (`shylem_forms`)

Comprehensive form handling with validation.

```rust
// Form State
pub struct Form<T> {
    values: Signal<T>,
    errors: Signal<HashMap<String, Vec<String>>>,
    touched: Signal<HashSet<String>>,
    submitting: Signal<bool>,
}

// Field Component
pub struct Field<T> {
    name: String,
    value: Signal<T>,
    validators: Vec<Box<dyn Validator<T>>>,
    error: ReadSignal<Option<String>>,
}

// Validation
pub trait Validator<T> {
    fn validate(&self, value: &T) -> Result<(), ValidationError>;
}

// Form Builder
#[derive(Form)]
pub struct LoginForm {
    #[field(required, email)]
    pub email: String,
    
    #[field(required, min_length = 8)]
    pub password: String,
}
```

### 8. Component Library (`shylem_ui`)

Comprehensive set of production-ready components.

```rust
pub mod components {
    // Basic
    pub use button::Button;
    pub use input::Input;
    pub use checkbox::Checkbox;
    
    // Layout
    pub use container::Container;
    pub use grid::Grid;
    pub use flex::Flex;
    
    // Navigation
    pub use tabs::Tabs;
    pub use drawer::Drawer;
    pub use menu::Menu;
    
    // Data Display
    pub use table::Table;
    pub use list::List;
    pub use card::Card;
    
    // Feedback
    pub use modal::Modal;
    pub use notification::Notification;
    pub use spinner::Spinner;
    
    // Forms
    pub use form::Form;
    pub use select::Select;
    pub use datepicker::DatePicker;
}
```

## Data Flow Architecture

```
User Input → Platform Event → Component Handler → Signal Update
                                                           ↓
View ← Component Re-render ← Effect Triggered ← Dependency Tracking
```

## Module Organization

```
shylem/
├── shylem_reactive/      # Core reactive system
│   ├── signal.rs
│   ├── effect.rs
│   ├── memo.rs
│   └── resource.rs
├── shylem_components/    # Component abstractions
│   ├── component.rs
│   ├── props.rs
│   └── lifecycle.rs
├── shylem_style/         # Styling and theming
│   ├── tokens.rs
│   ├── theme.rs
│   └── styled.rs
├── shylem_platform/      # Platform abstraction
│   ├── native.rs
│   ├── web.rs
│   └── mobile.rs
├── shylem_state/         # State management
│   ├── store.rs
│   ├── context.rs
│   └── action.rs
├── shylem_router/        # Routing
│   ├── route.rs
│   ├── router.rs
│   └── guards.rs
├── shylem_forms/         # Form handling
│   ├── form.rs
│   ├── field.rs
│   └── validation.rs
├── shylem_ui/           # UI components
│   └── components/
└── shylem_macros/       # Proc macros
    ├── component.rs
    ├── store.rs
    └── form.rs
```

## Integration with Xilem

### Bridging Strategy

1. **View Wrapper**: Shylem components compile down to Xilem views
2. **Event Forwarding**: Platform events are forwarded through Xilem's event system
3. **State Synchronization**: Reactive state changes trigger Xilem view updates
4. **Layout Integration**: Use Xilem's layout system with Shylem's style abstractions

### Example Integration

```rust
// Shylem component
let button = Button::new()
    .label("Click me")
    .variant(ButtonVariant::Primary)
    .on_click(|| println!("Clicked!"));

// Compiles to Xilem view
xilem::button("Click me")
    .background(Color::BLUE)
    .on_click(|_, _| println!("Clicked!"))
```

## Performance Considerations

### Optimizations

1. **Fine-Grained Reactivity**: Only update components affected by state changes
2. **Memoization**: Cache computed values and component renders
3. **Lazy Loading**: Components loaded on demand
4. **Virtual Scrolling**: For large lists and tables
5. **Batch Updates**: Group multiple state changes

### Benchmarks Target

- Initial render: < 100ms
- Re-render: < 16ms (60 FPS)
- Memory per component: < 1KB base overhead
- Bundle size: < 200KB for core + basic components

## Security Considerations

1. **XSS Prevention**: Automatic escaping in web platform
2. **CSRF Protection**: Built into form components
3. **Content Security Policy**: Support for CSP headers
4. **Input Validation**: Client and server-side validation
5. **Secure Defaults**: Safe defaults for all security-sensitive operations

## Testing Strategy

### Test Levels

1. **Unit Tests**: Individual components and functions
2. **Integration Tests**: Component interactions
3. **Platform Tests**: Platform-specific rendering
4. **Performance Tests**: Benchmarks and profiling
5. **Accessibility Tests**: ARIA compliance

### Testing Utilities

```rust
// Component testing
#[test]
fn test_button_click() {
    let mut button = Button::new()
        .label("Test")
        .on_click(|| { /* ... */ });
    
    button.simulate_click();
    assert!(button.clicked());
}

// Snapshot testing
#[test]
fn test_component_render() {
    let component = MyComponent::new();
    assert_snapshot!(component.render());
}
```

## Migration Path from Raw Xilem

### Incremental Adoption

1. **Phase 1**: Use Shylem components within existing Xilem apps
2. **Phase 2**: Adopt reactive state management
3. **Phase 3**: Migrate to Shylem routing
4. **Phase 4**: Full Shylem application

### Compatibility Layer

```rust
// Use Xilem views in Shylem
impl From<xilem::View> for ShylemView {
    fn from(view: xilem::View) -> Self {
        ShylemView::External(view)
    }
}

// Use Shylem components in Xilem
impl xilem::View for ShylemComponent {
    fn build(&self) -> xilem::ViewElement {
        self.to_xilem()
    }
}
```