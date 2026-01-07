# Widget and Platform Layer Specification

## Masonry Widget System

### 1. Widget Architecture

#### 1.1 Core Widget Trait

```rust
pub trait Widget {
    fn on_event(&mut self, ctx: &mut EventCtx, event: &Event);
    fn lifecycle(&mut self, ctx: &mut LifeCycleCtx, event: &LifeCycle);
    fn update(&mut self, ctx: &mut UpdateCtx, old_data: &Self::Data, data: &Self::Data, env: &Env);
    fn layout(&mut self, ctx: &mut LayoutCtx, bc: &BoxConstraints) -> Size;
    fn paint(&mut self, ctx: &mut PaintCtx);
    fn accessibility(&mut self, ctx: &mut AccessCtx);
}
```

#### 1.2 WidgetPod

Container for child widgets with metadata:

```rust
pub struct WidgetPod<W: Widget> {
    widget: W,
    state: WidgetState,
}

pub struct WidgetState {
    id: WidgetId,
    origin: Point,
    size: Size,
    transform: Affine,
    flags: StateFlags,
    focus_chain: Vec<WidgetId>,
    children: WidgetArena,
}
```

**Purpose**: Manages widget lifecycle, layout caching, and tree structure.

### 2. Pass System

Masonry uses a multi-pass system for UI updates:

#### 2.1 Pass Types

1. **Mutate Pass**: Execute callbacks with mutable widget access
2. **Event Pass**: Handle user input events
3. **Anim Pass**: Update animations
4. **Update Pass**: Handle widget state changes
5. **Layout Pass**: Calculate sizes and positions
6. **Compose Pass**: Compute transforms
7. **Paint Pass**: Render to canvas
8. **Accessibility Pass**: Build accessibility tree

#### 2.2 Pass Execution Model

```rust
impl RenderRoot {
    fn run_pass(&mut self) {
        // Pre-order depth-first traversal
        for widget in self.widget_tree.iter_mut() {
            if widget.needs_pass(current_pass) {
                widget.run_pass(current_pass);
                widget.clear_flag(current_pass);
            }
        }
    }
}
```

#### 2.3 Invalidation System

Widgets set flags to request passes:
- `NEEDS_LAYOUT`: Size or constraints changed
- `NEEDS_PAINT`: Visual properties changed
- `NEEDS_UPDATE`: Data changed
- `NEEDS_ACCESSIBILITY`: Accessibility info changed

### 3. Layout System

#### 3.1 Box Constraints

```rust
pub struct BoxConstraints {
    min: Size,
    max: Size,
}
```

**Constraint Types**:
- Tight: min == max (exact size)
- Loose: min = 0, max = specified
- Bounded: min < max
- Unbounded: max = infinity

#### 3.2 Layout Protocol

1. Parent provides constraints to child
2. Child returns its desired size
3. Parent positions child
4. Process repeats recursively

```rust
fn layout(&mut self, ctx: &mut LayoutCtx, bc: &BoxConstraints) -> Size {
    let child_bc = self.compute_child_constraints(bc);
    let child_size = ctx.run_layout(self.child, child_bc);
    self.set_child_origin(compute_origin(child_size));
    self.compute_size(child_size)
}
```

### 4. Event Handling

#### 4.1 Event Types

```rust
pub enum Event {
    MouseDown(MouseEvent),
    MouseUp(MouseEvent),
    MouseMove(MouseEvent),
    Wheel(WheelEvent),
    KeyDown(KeyEvent),
    KeyUp(KeyEvent),
    Paste(ClipboardData),
    ImeCommit(String),
    // ...
}
```

#### 4.2 Event Routing

**Hit Testing**: Determines which widget receives pointer events
```rust
fn hit_test(&self, point: Point) -> Option<WidgetId> {
    if self.bounds.contains(point) {
        // Check children first (front to back)
        for child in self.children.rev() {
            if let Some(id) = child.hit_test(point) {
                return Some(id);
            }
        }
        Some(self.id)
    } else {
        None
    }
}
```

**Event Bubbling**: Events can bubble from child to parent
```rust
fn on_event(&mut self, ctx: &mut EventCtx, event: &Event) {
    if !self.handle_event(event) {
        ctx.bubble_event(event);
    }
}
```

### 5. Painting System

#### 5.1 Paint Context

```rust
pub struct PaintCtx<'a> {
    canvas: &'a mut Canvas,
    region: Rect,
    depth: u32,
    transform: Affine,
}
```

#### 5.2 Render Pipeline

1. **Scene Building**: Widgets add primitives to scene
2. **Clipping**: Apply clip regions
3. **Transformation**: Apply transforms
4. **Rasterization**: Vello converts to GPU commands
5. **Composition**: GPU composites layers

#### 5.3 Vello Integration

```rust
impl PaintCtx {
    fn fill(&mut self, shape: impl Shape, brush: impl Brush) {
        self.scene.fill(Fill::NonZero, self.transform, brush, shape);
    }
    
    fn stroke(&mut self, shape: impl Shape, brush: impl Brush, width: f64) {
        self.scene.stroke(&stroke, self.transform, brush, shape);
    }
}
```

### 6. Widget Implementation Patterns

#### 6.1 Container Widgets

```rust
pub struct Flex {
    children: Vec<WidgetPod<dyn Widget>>,
    axis: Axis,
    cross_axis_alignment: CrossAxisAlignment,
    main_axis_alignment: MainAxisAlignment,
}
```

**Responsibilities**:
- Manage child collection
- Distribute space among children
- Handle child events
- Aggregate child properties

#### 6.2 Leaf Widgets

```rust
pub struct Label {
    text: String,
    text_layout: Option<Layout>,
    text_color: Color,
    font: Font,
}
```

**Responsibilities**:
- Render content
- Handle direct interaction
- Manage internal state

### 7. Platform Integration

#### 7.1 Winit Backend

```rust
pub struct WinitAppDriver {
    render_roots: HashMap<WindowId, RenderRoot>,
    app: Box<dyn AppDriver>,
}

impl ApplicationHandler for WinitAppDriver {
    fn window_event(&mut self, event_loop: &EventLoopWindowTarget, id: WindowId, event: WindowEvent) {
        let render_root = &mut self.render_roots[&id];
        match convert_event(event) {
            Some(event) => render_root.handle_event(event),
            None => {}
        }
    }
}
```

#### 7.2 RenderRoot

Central coordinator for a window:

```rust
pub struct RenderRoot {
    root_widget: WidgetPod<dyn Widget>,
    size: Size,
    scale_factor: f64,
    scene: Scene,
    renderer: Renderer,
    font_context: FontContext,
}
```

**Responsibilities**:
- Coordinate passes
- Manage invalidation
- Handle platform events
- Trigger redraws

### 8. Xilem-Masonry Bridge

#### 8.1 Pod Type

```rust
pub struct Pod<W: Widget + FromDynWidget> {
    pub new_widget: NewWidget<W>,
}
```

**Purpose**: Wraps Masonry widgets for use in Xilem views.

#### 8.2 ViewCtx

```rust
pub struct ViewCtx {
    widget_map: HashMap<WidgetId, Arc<[ViewId]>>,
    proxy: Arc<dyn RawProxy>,
    runtime: Arc<Runtime>,
    environment: Environment,
}
```

**Responsibilities**:
- Map widget IDs to view paths
- Provide async runtime access
- Manage environment propagation

#### 8.3 Widget View Implementation

```rust
impl<State, Action> View<State, Action, ViewCtx> for Button<F> {
    type Element = Pod<widgets::Button>;
    
    fn build(&self, ctx: &mut ViewCtx, state: &mut State) -> (Self::Element, Self::ViewState) {
        let widget = widgets::Button::new(self.label.clone());
        ctx.with_leaf_action_widget(|ctx| {
            Pod::new(widget)
        })
    }
    
    fn message(&self, _: &mut Self::ViewState, message: &mut MessageContext, _: Mut<'_, Self::Element>, state: &mut State) -> MessageResult<Action> {
        if let Some(ButtonPress) = message.take_message() {
            MessageResult::Action((self.callback)(state))
        } else {
            MessageResult::Nop
        }
    }
}
```

### 9. Web Platform Implementation

#### 9.1 DOM Integration

```rust
pub trait DomNode: AsRef<web_sys::Node> {
    type Props;
    fn apply_props(&self, props: &mut Self::Props, flags: &mut PodFlags);
}
```

#### 9.2 Web Pod

```rust
pub struct Pod<N: DomNode> {
    node: N,
    props: N::Props,
    flags: PodFlags,
}
```

#### 9.3 Event Handling

```rust
impl DomView for Button {
    fn build(&self, ctx: &mut ViewCtx, state: &mut State) -> (Pod<HtmlButtonElement>, ViewState) {
        let button = document().create_element("button").unwrap();
        let closure = Closure::wrap(Box::new(move |event: web_sys::MouseEvent| {
            ctx.send_message(self.callback(state));
        }));
        button.add_event_listener_with_callback("click", closure.as_ref().unchecked_ref());
        (Pod::new(button), ViewState { closure })
    }
}
```

### 10. Performance Optimizations

#### 10.1 Layout Caching

```rust
struct LayoutCache {
    constraints: BoxConstraints,
    size: Size,
    baseline: Option<f64>,
}
```

Widgets cache layout results and only recalculate when constraints change.

#### 10.2 Damage Tracking

```rust
struct DamageRegion {
    rects: Vec<Rect>,
}
```

Only repaint damaged regions instead of full window.

#### 10.3 Widget Recycling

```rust
trait FromDynWidget: Sized {
    fn from_dyn(widget: &mut dyn Widget) -> Option<&mut Self>;
}
```

Allows reusing widget instances when types match during rebuild.

### 11. Accessibility

#### 11.1 AccessKit Integration

```rust
impl Widget for Button {
    fn accessibility(&mut self, ctx: &mut AccessCtx) {
        ctx.current()
            .set_role(Role::Button)
            .set_label(self.label.clone())
            .set_default_action(Action::Click);
    }
}
```

#### 11.2 Tree Structure

Accessibility tree mirrors widget tree with semantic information:
- Roles (Button, TextInput, etc.)
- Properties (label, value, etc.)
- Actions (click, focus, etc.)
- Relationships (labelledBy, etc.)

### 12. Testing Infrastructure

#### 12.1 TestHarness

```rust
pub struct TestHarness {
    render_root: RenderRoot,
    window_size: Size,
}

impl TestHarness {
    pub fn mouse_click(&mut self, pos: Point) {
        self.mouse_move(pos);
        self.mouse_down(MouseButton::Left);
        self.mouse_up(MouseButton::Left);
    }
    
    pub fn render(&mut self) -> Image {
        self.render_root.paint();
        self.render_root.render_to_image()
    }
}
```

#### 12.2 Screenshot Testing

```rust
#[test]
fn test_button_appearance() {
    let mut harness = TestHarness::new(button("Click me"));
    let screenshot = harness.render();
    assert_screenshot_matches("button_basic", screenshot);
}
```

### 13. Component Properties

#### 13.1 Property System

```rust
pub trait PropertyTuple {
    fn build_properties(&self) -> Properties;
    fn rebuild_properties(&self, prev: &Self, element: &mut WidgetMut);
}
```

#### 13.2 Common Properties

- **Visual**: Background, BorderColor, BorderWidth, CornerRadius
- **Layout**: Padding, Margin, Alignment
- **Interactive**: Disabled, Hovered, Focused
- **Text**: Font, TextColor, TextSize

### 14. Limitations and Future Work

#### 14.1 Current Limitations

**Widget System**:
- Limited animation support
- Basic text editing capabilities
- No advanced layouts (e.g., text flow)
- Limited gesture recognition

**Platform Integration**:
- No native platform controls
- Basic clipboard support
- Limited drag-and-drop
- No system tray integration

#### 14.2 Planned Improvements

- Hardware accelerated animations
- Rich text editing
- Advanced layout engines
- Better platform integration
- Custom shaders support

### 15. Platform-Specific Considerations

#### 15.1 macOS
- Coordinate system differences (flipped Y)
- Retina display handling
- Native menu integration

#### 15.2 Windows
- DPI scaling complexities
- IME integration
- Dark mode detection

#### 15.3 Linux
- X11 vs Wayland differences
- Theme integration
- Font rendering variations

#### 15.4 Web
- No true widgets (DOM elements only)
- Browser event model
- CSS integration challenges
- Performance constraints

## Architecture Decisions

### Why Retained Mode Widgets?

Unlike immediate mode GUIs, retained widgets provide:
- Better performance for complex UIs
- Easier animation support
- Natural accessibility integration
- Efficient partial updates

### Why Multi-Pass System?

Separating concerns into passes enables:
- Clear computation phases
- Efficient caching
- Predictable performance
- Easy debugging

### Why Vello for Rendering?

GPU-accelerated 2D rendering provides:
- Excellent performance
- Resolution independence
- Modern graphics features
- Cross-platform consistency