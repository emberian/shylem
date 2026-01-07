# Subagent D: Router Patterns Analysis

## Executive Summary

This report analyzes routing patterns from React Router, Leptos Router, and native stack navigation systems to design a unified routing system for Shylem. The analysis reveals key design principles that can be adapted for a cross-platform Rust-based framework that works seamlessly across web and native platforms while maintaining type safety.

## 1. Routing Approaches Comparison

### React Router v6 (Web-First)

**Architecture**:
- Nested route composition with `<Outlet />` pattern
- Declarative route definitions using JSX
- Browser History API integration for URL management
- Data loading through loaders and actions

**Key Strengths**:
- Parallel data loading for nested routes
- Mature browser history integration
- Strong ecosystem and community support
- Excellent developer experience

**API Pattern**:
```javascript
const router = createBrowserRouter([
  {
    path: "/",
    element: <Root />,
    loader: rootLoader,
    children: [
      {
        path: "dashboard",
        element: <Dashboard />,
        loader: dashboardLoader,
      },
      {
        path: "settings/:id",
        element: <Settings />,
        loader: settingsLoader,
      },
    ],
  },
]);
```

### Leptos Router (Type-Safe, Full-Stack)

**Architecture**:
- Type-safe route parameters with derive macros
- Isomorphic routing (client/server)
- Server function integration
- Fine-grained reactivity integration

**Key Strengths**:
- Compile-time type safety
- Server function integration
- Progressive enhancement
- Rust ecosystem integration

**API Pattern**:
```rust
#[derive(Params, PartialEq)]
struct ContactParams {
    id: Option<usize>,
}

view! {
    <Router>
        <Routes fallback=|| "Not found.">
            <Route path=path!("/") view=HomePage/>
            <ParentRoute path=path!("/contacts") view=ContactList>
                <Route path=path!(":id") view=ContactInfo/>
            </ParentRoute>
        </Routes>
    </Router>
}
```

### Native Navigation Patterns

**iOS NavigationController/NavigationStack**:
- Stack-based navigation
- Programmatic navigation through path binding
- Gesture-based navigation
- Deep integration with platform UI patterns

**Android Navigation Component**:
- Single-Activity architecture
- Navigation graph XML definitions
- Safe Args for type-safe navigation
- Deep linking support

**Key Patterns**:
- Stack-based hierarchical navigation
- Gesture support (swipe back, etc.)
- Platform-specific transitions
- Deep linking and intent handling

## 2. Proposed Unified Routing API

### Core Design Principles

1. **Type Safety First**: All route parameters, paths, and navigation should be type-safe at compile time
2. **Cross-Platform Abstraction**: Single API that works across web (History API) and native (stack navigation)
3. **Nested Composition**: Support for nested layouts and route hierarchies
4. **Data Loading Integration**: Built-in support for data fetching tied to routes
5. **Platform-Specific Backends**: Different implementations for web and native while maintaining API consistency

### Proposed API Design

```rust
use shylem::routing::*;

// Type-safe route parameters
#[derive(RouteParams)]
struct UserParams {
    id: u64,
    #[query]
    tab: Option<String>,
}

// Route definitions with nested layouts
let routes = routes![
    route("/", view: app_shell, children: [
        route("/dashboard", 
            view: dashboard,
            loader: dashboard_loader,
        ),
        route("/users", view: user_list, children: [
            route("/:id", 
                view: user_detail::<UserParams>,
                loader: user_detail_loader::<UserParams>,
                children: [
                    route("/profile", view: user_profile),
                    route("/settings", view: user_settings),
                ]
            ),
        ]),
        route("/settings", view: app_settings),
    ])
];

// Router setup with platform-specific backend
let router = Router::new(routes)
    .with_not_found(not_found_view)
    .with_loading(loading_view)
    .with_error_boundary(error_boundary);

// In web context
#[cfg(feature = "web")]
let router = router.with_backend(WebHistoryBackend::new());

// In native context  
#[cfg(feature = "native")]
let router = router.with_backend(NativeStackBackend::new());
```

### Navigation API

```rust
// Injected navigator for programmatic navigation
fn user_component(nav: Navigator) -> impl View {
    view! {
        button("Go to Settings") {
            on_click(move || {
                nav.push("/settings");
            })
        }
        
        button("Go to User 42") {
            on_click(move || {
                nav.push_typed(UserDetailRoute { 
                    id: 42, 
                    tab: Some("profile".to_string()) 
                });
            })
        }
        
        button("Replace Current") {
            on_click(move || {
                nav.replace("/dashboard");
            })
        }
        
        button("Go Back") {
            on_click(move || {
                nav.back();
            })
        }
    }
}
```

## 3. Nested Layout System

### Layout Composition

```rust
// Layout component that wraps child routes
fn app_shell() -> impl View {
    view! {
        div(class: "app-shell") {
            header { "App Header" }
            nav { 
                nav_link("/dashboard", "Dashboard")
                nav_link("/users", "Users")
                nav_link("/settings", "Settings")
            }
            main(class: "content") {
                // Child routes render here
                Outlet
            }
            footer { "App Footer" }
        }
    }
}

// Nested layout for user section
fn user_layout() -> impl View {
    view! {
        div(class: "user-section") {
            aside(class: "user-sidebar") {
                user_navigation()
            }
            div(class: "user-content") {
                Outlet
            }
        }
    }
}
```

### Route Inheritance and Scoping

```rust
// Layouts can provide shared data and services
#[derive(Clone)]
struct UserContext {
    user: Signal<Option<User>>,
    permissions: Signal<Permissions>,
}

fn user_layout_with_context() -> impl View {
    let user_context = create_user_context();
    
    view! {
        Provider(user_context) {
            div(class: "user-layout") {
                user_header()
                Outlet
            }
        }
    }
}
```

## 4. Data Loading and Prefetching

### Loader Pattern

```rust
// Loaders are async functions that run before route activation
async fn user_detail_loader(params: UserParams) -> Result<UserDetailData, LoaderError> {
    let user = fetch_user(params.id).await?;
    let posts = fetch_user_posts(params.id).await?;
    
    Ok(UserDetailData { user, posts })
}

// Action pattern for mutations
async fn update_user_action(
    params: UserParams, 
    form_data: UserUpdateForm
) -> Result<ActionResponse, ActionError> {
    update_user(params.id, form_data).await?;
    
    Ok(ActionResponse::Redirect("/users/{}/profile".format(params.id)))
}
```

### Data Access in Components

```rust
fn user_detail_view() -> impl View {
    let data = use_loader_data::<UserDetailData>();
    let user_params = use_route_params::<UserParams>();
    
    view! {
        div {
            h1 { data.user.name }
            p { "User ID: " user_params.id }
            
            // Nested routes can access parent loader data
            Outlet
        }
    }
}
```

### Prefetching and Caching

```rust
// Link with prefetching
fn user_link(user_id: u64) -> impl View {
    view! {
        Link(
            to: format!("/users/{}", user_id),
            prefetch: PrefetchBehavior::OnHover,
            class: "user-link"
        ) {
            "View User " user_id
        }
    }
}

// Cache configuration
let router = Router::new(routes)
    .with_cache_strategy(CacheStrategy {
        default_ttl: Duration::minutes(5),
        max_entries: 100,
        prefetch_on_hover: true,
    });
```

## 5. Platform-Specific Implementations

### Web Backend (History API)

```rust
struct WebHistoryBackend {
    history: web_sys::History,
    location: Signal<Location>,
    listeners: Vec<Closure<dyn FnMut()>>,
}

impl NavigationBackend for WebHistoryBackend {
    fn current_location(&self) -> Location {
        self.location.get()
    }
    
    fn push(&self, path: &str) {
        self.history.push_state(&JsValue::NULL, "", Some(path));
        self.update_location();
    }
    
    fn replace(&self, path: &str) {
        self.history.replace_state(&JsValue::NULL, "", Some(path));
        self.update_location();
    }
    
    fn back(&self) {
        self.history.back();
    }
    
    fn listen<F>(&mut self, callback: F) 
    where 
        F: Fn(NavigationEvent) + 'static 
    {
        // Set up popstate listener
        let closure = Closure::wrap(Box::new(callback) as Box<dyn FnMut()>);
        web_sys::window()
            .unwrap()
            .add_event_listener_with_callback("popstate", closure.as_ref().unchecked_ref())
            .unwrap();
        self.listeners.push(closure);
    }
}
```

### Native Backend (Stack Navigation)

```rust
struct NativeStackBackend {
    stack: Signal<Vec<Route>>,
    current_index: Signal<usize>,
}

impl NavigationBackend for NativeStackBackend {
    fn current_location(&self) -> Location {
        let stack = self.stack.get();
        let index = self.current_index.get();
        stack.get(index).map(|r| r.location.clone())
            .unwrap_or_default()
    }
    
    fn push(&self, path: &str) {
        let mut stack = self.stack.get();
        let new_route = Route::from_path(path);
        
        // Push with animation
        self.animate_push();
        stack.push(new_route);
        
        self.stack.set(stack.clone());
        self.current_index.set(stack.len() - 1);
    }
    
    fn back(&self) {
        let stack = self.stack.get();
        let current = self.current_index.get();
        
        if current > 0 {
            self.animate_back();
            self.current_index.set(current - 1);
        }
    }
    
    fn animate_push(&self) {
        // Platform-specific slide-in animation
        #[cfg(target_os = "ios")]
        ios_slide_animation();
        
        #[cfg(target_os = "android")]
        android_slide_animation();
    }
}
```

### Platform-Specific Features

```rust
// Gesture support for native platforms
#[cfg(feature = "native")]
impl NativeStackBackend {
    fn enable_swipe_back_gesture(&mut self) {
        // iOS-style swipe back gesture
        #[cfg(target_os = "ios")]
        self.setup_edge_pan_gesture();
        
        // Android back button handling
        #[cfg(target_os = "android")]
        self.setup_back_button_handler();
    }
}

// Deep linking support
trait DeepLinkHandler {
    fn handle_deep_link(&self, url: &str) -> Result<(), NavigationError>;
}

#[cfg(feature = "web")]
impl DeepLinkHandler for WebHistoryBackend {
    fn handle_deep_link(&self, url: &str) -> Result<(), NavigationError> {
        // Handle URL changes, parse parameters
        self.navigate_to_url(url)
    }
}

#[cfg(feature = "native")]
impl DeepLinkHandler for NativeStackBackend {
    fn handle_deep_link(&self, url: &str) -> Result<(), NavigationError> {
        // Handle app intents, custom URL schemes
        self.navigate_from_intent(url)
    }
}
```

## 6. Transition Animations and Gesture Support

### Animation System

```rust
#[derive(Clone)]
pub enum TransitionType {
    Push,
    Pop,
    Replace,
    Modal,
}

#[derive(Clone)]
pub struct TransitionConfig {
    duration: Duration,
    easing: EasingFunction,
    direction: TransitionDirection,
}

trait AnimationBackend {
    fn animate_transition(
        &self,
        from_view: View,
        to_view: View,
        transition_type: TransitionType,
        config: TransitionConfig,
    ) -> BoxFuture<'static, ()>;
}

// Web implementation with CSS transitions
#[cfg(feature = "web")]
struct WebAnimationBackend;

impl AnimationBackend for WebAnimationBackend {
    fn animate_transition(
        &self,
        from_view: View,
        to_view: View,
        transition_type: TransitionType,
        config: TransitionConfig,
    ) -> BoxFuture<'static, ()> {
        Box::pin(async move {
            match transition_type {
                TransitionType::Push => {
                    // Slide in from right
                    apply_css_animation("slide-in-right", &to_view, config).await;
                },
                TransitionType::Pop => {
                    // Slide out to right
                    apply_css_animation("slide-out-right", &from_view, config).await;
                },
                _ => {}
            }
        })
    }
}

// Native implementation with platform animations
#[cfg(feature = "native")]
struct NativeAnimationBackend;

impl AnimationBackend for NativeAnimationBackend {
    fn animate_transition(
        &self,
        from_view: View,
        to_view: View,
        transition_type: TransitionType,
        config: TransitionConfig,
    ) -> BoxFuture<'static, ()> {
        Box::pin(async move {
            #[cfg(target_os = "ios")]
            {
                use_core_animation_transition(from_view, to_view, transition_type).await;
            }
            
            #[cfg(target_os = "android")]
            {
                use_fragment_transaction_animation(from_view, to_view, transition_type).await;
            }
        })
    }
}
```

## 7. Guards and Middleware Patterns

### Route Guards

```rust
trait RouteGuard {
    type Context;
    
    fn can_activate(&self, context: &Self::Context, route: &Route) -> GuardResult;
}

struct AuthGuard {
    auth_service: AuthService,
}

impl RouteGuard for AuthGuard {
    type Context = AppContext;
    
    fn can_activate(&self, context: &Self::Context, route: &Route) -> GuardResult {
        if self.auth_service.is_authenticated() {
            GuardResult::Allow
        } else {
            GuardResult::Redirect("/login".to_string())
        }
    }
}

// Usage in route definition
let protected_routes = routes![
    route("/admin", view: admin_panel)
        .with_guard(AuthGuard::new())
        .with_guard(AdminRoleGuard::new()),
        
    route("/profile", view: user_profile)
        .with_guard(AuthGuard::new()),
];
```

### Middleware Pattern

```rust
trait NavigationMiddleware {
    fn before_navigate(&self, from: &Route, to: &Route) -> MiddlewareResult;
    fn after_navigate(&self, from: &Route, to: &Route) -> MiddlewareResult;
}

struct AnalyticsMiddleware {
    tracker: AnalyticsTracker,
}

impl NavigationMiddleware for AnalyticsMiddleware {
    fn before_navigate(&self, from: &Route, to: &Route) -> MiddlewareResult {
        self.tracker.track_navigation_start(from.path(), to.path());
        MiddlewareResult::Continue
    }
    
    fn after_navigate(&self, from: &Route, to: &Route) -> MiddlewareResult {
        self.tracker.track_navigation_complete(from.path(), to.path());
        MiddlewareResult::Continue
    }
}

// Middleware registration
let router = Router::new(routes)
    .with_middleware(AnalyticsMiddleware::new())
    .with_middleware(ErrorReportingMiddleware::new());
```

## 8. Code Examples for Common Patterns

### Master-Detail Navigation

```rust
// Master-detail pattern with responsive layout
fn user_master_detail() -> impl View {
    let is_desktop = use_media_query("(min-width: 768px)");
    let selected_user = use_signal(Option::<u64>::None);
    
    view! {
        div(class: "master-detail-container") {
            // Master list (always visible on desktop, conditional on mobile)
            Show(
                when: move || is_desktop.get() || selected_user.get().is_none(),
                fallback: || view! {}
            ) {
                div(class: "master-panel") {
                    UserList(on_select: move |id| {
                        selected_user.set(Some(id));
                        if !is_desktop.get() {
                            // Navigate to detail on mobile
                            use_navigator().push(&format!("/users/{}", id));
                        }
                    })
                }
            }
            
            // Detail panel (always visible on desktop, conditional on mobile)
            Show(
                when: move || is_desktop.get() || selected_user.get().is_some(),
                fallback: || view! { div(class: "placeholder") { "Select a user" } }
            ) {
                div(class: "detail-panel") {
                    Outlet
                }
            }
        }
    }
}
```

### Modal Navigation

```rust
// Modal routes that overlay current content
let routes_with_modals = routes![
    route("/", view: home, children: [
        route("/users", view: user_list, children: [
            // Modal route - doesn't change URL structure but shows modal
            modal_route("/create", view: create_user_modal),
            route("/:id", view: user_detail, children: [
                modal_route("/edit", view: edit_user_modal),
                modal_route("/delete", view: delete_user_modal),
            ]),
        ]),
    ])
];

// Modal implementation
fn create_user_modal() -> impl View {
    let navigator = use_navigator();
    
    view! {
        Modal(
            on_close: move || navigator.back(),
            class: "user-create-modal"
        ) {
            UserCreateForm(
                on_submit: move |user| {
                    // Create user logic
                    navigator.back(); // Close modal
                },
                on_cancel: move || navigator.back(),
            )
        }
    }
}
```

### Tab Navigation

```rust
// Tab-based navigation with nested routes
fn settings_tabs() -> impl View {
    let current_tab = use_route_match("/settings/:tab");
    
    view! {
        div(class: "settings-container") {
            TabNav(
                tabs: vec![
                    ("general", "General"),
                    ("privacy", "Privacy"),
                    ("notifications", "Notifications"),
                ],
                active_tab: current_tab.map(|m| m.params.tab),
                on_tab_change: move |tab| {
                    use_navigator().replace(&format!("/settings/{}", tab));
                }
            )
            
            div(class: "tab-content") {
                Outlet
            }
        }
    }
}

// Route configuration for tabs
let tab_routes = routes![
    route("/settings", view: settings_tabs, children: [
        route("/general", view: general_settings),
        route("/privacy", view: privacy_settings),  
        route("/notifications", view: notification_settings),
        // Redirect root to default tab
        redirect("/", "/settings/general"),
    ])
];
```

### Breadcrumb Navigation

```rust
// Auto-generating breadcrumbs from route hierarchy
fn breadcrumb_nav() -> impl View {
    let route_matches = use_route_matches();
    
    let breadcrumbs = create_memo(move |_| {
        route_matches.get()
            .into_iter()
            .filter(|m| m.route.breadcrumb.is_some())
            .map(|m| Breadcrumb {
                title: m.route.breadcrumb.unwrap(),
                path: m.pathname,
                params: m.params.clone(),
            })
            .collect::<Vec<_>>()
    });
    
    view! {
        nav(class: "breadcrumb") {
            For(
                each: breadcrumbs,
                key: |bc| bc.path.clone(),
                children: move |bc| {
                    view! {
                        Link(to: bc.path.clone()) { bc.title }
                        Show(when: !bc.is_last) {
                            span(class: "separator") { " / " }
                        }
                    }
                }
            )
        }
    }
}

// Route with breadcrumb metadata
let routes_with_breadcrumbs = routes![
    route("/", view: home)
        .with_breadcrumb("Home"),
        
    route("/users", view: user_list)
        .with_breadcrumb("Users"),
        
    route("/:id", view: user_detail)
        .with_breadcrumb_fn(|params| format!("User {}", params.id)),
];
```

## 9. Implementation Recommendations

### Phase 1: Core Infrastructure
1. Define the `NavigationBackend` trait and basic `Router` struct
2. Implement type-safe route parameter system with derive macros
3. Create basic web backend using History API
4. Implement route matching and nested route resolution

### Phase 2: Data Loading
1. Add loader and action pattern support
2. Implement caching and prefetching
3. Add error handling and loading states
4. Create integration with Shylem's reactive system

### Phase 3: Platform Backends
1. Implement native stack navigation backend
2. Add platform-specific gesture support
3. Create animation system abstraction
4. Add deep linking support for both platforms

### Phase 4: Advanced Features
1. Route guards and middleware system
2. Modal and tab navigation patterns
3. Advanced caching strategies
4. Developer tooling and debugging support

### Phase 5: Optimization and Polish
1. Bundle splitting and lazy loading
2. Performance optimization
3. Accessibility features
4. Comprehensive testing suite

## 10. Conclusion

The proposed unified routing system combines the best aspects of React Router's data loading patterns, Leptos Router's type safety, and native navigation's gesture support. By abstracting platform differences behind a unified API while providing platform-specific implementations, Shylem can offer developers a consistent, type-safe routing experience across web and native platforms.

The key innovations include:

- **Type-safe routing** with compile-time verification of routes and parameters
- **Cross-platform abstraction** that works identically on web and native
- **Integrated data loading** tied directly to route definitions
- **Flexible animation system** that adapts to platform conventions
- **Nested layout composition** supporting complex UI hierarchies
- **Progressive enhancement** starting simple and adding features as needed

This routing system will provide Shylem developers with a powerful, type-safe foundation for building complex navigation patterns while maintaining the simplicity that makes Rust development productive.