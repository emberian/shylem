# Shylem State Management & Reactivity

## Core Reactive System

### Signal Implementation

```rust
use std::rc::{Rc, Weak};
use std::cell::RefCell;

// Core signal types
pub struct Signal<T> {
    inner: Rc<SignalInner<T>>,
}

struct SignalInner<T> {
    id: SignalId,
    value: RefCell<T>,
    subscribers: RefCell<Vec<Weak<dyn Subscriber>>>,
    sources: RefCell<Vec<SignalId>>,
}

// Separate read/write signals for better control
pub struct ReadSignal<T> {
    signal: Signal<T>,
}

pub struct WriteSignal<T> {
    signal: Signal<T>,
}

pub struct RwSignal<T> {
    signal: Signal<T>,
}

impl<T: 'static> Signal<T> {
    pub fn new(value: T) -> (ReadSignal<T>, WriteSignal<T>) {
        let signal = Signal {
            inner: Rc::new(SignalInner {
                id: SignalId::new(),
                value: RefCell::new(value),
                subscribers: RefCell::new(Vec::new()),
                sources: RefCell::new(Vec::new()),
            }),
        };
        
        (
            ReadSignal { signal: signal.clone() },
            WriteSignal { signal },
        )
    }
    
    pub fn new_rw(value: T) -> RwSignal<T> {
        RwSignal {
            signal: Signal {
                inner: Rc::new(SignalInner {
                    id: SignalId::new(),
                    value: RefCell::new(value),
                    subscribers: RefCell::new(Vec::new()),
                    sources: RefCell::new(Vec::new()),
                }),
            },
        }
    }
}

impl<T: Clone> ReadSignal<T> {
    pub fn get(&self) -> T {
        // Track this read in the current reactive scope
        if let Some(observer) = current_observer() {
            self.signal.inner.subscribers.borrow_mut().push(observer);
        }
        self.signal.inner.value.borrow().clone()
    }
    
    pub fn get_untracked(&self) -> T {
        self.signal.inner.value.borrow().clone()
    }
    
    pub fn with<R>(&self, f: impl FnOnce(&T) -> R) -> R {
        if let Some(observer) = current_observer() {
            self.signal.inner.subscribers.borrow_mut().push(observer);
        }
        f(&*self.signal.inner.value.borrow())
    }
}

impl<T> WriteSignal<T> {
    pub fn set(&self, value: T) {
        *self.signal.inner.value.borrow_mut() = value;
        self.notify_subscribers();
    }
    
    pub fn update(&self, f: impl FnOnce(&mut T)) {
        f(&mut *self.signal.inner.value.borrow_mut());
        self.notify_subscribers();
    }
    
    fn notify_subscribers(&self) {
        let subscribers = self.signal.inner.subscribers.borrow();
        for subscriber in subscribers.iter() {
            if let Some(s) = subscriber.upgrade() {
                s.notify();
            }
        }
    }
}
```

### Effect System

```rust
pub struct Effect {
    id: EffectId,
    f: Rc<RefCell<Box<dyn FnMut()>>>,
    dependencies: RefCell<Vec<SignalId>>,
    cleanup: RefCell<Option<Box<dyn FnOnce()>>>,
}

impl Effect {
    pub fn new<F>(f: F) -> Self
    where
        F: FnMut() + 'static,
    {
        let effect = Self {
            id: EffectId::new(),
            f: Rc::new(RefCell::new(Box::new(f))),
            dependencies: RefCell::new(Vec::new()),
            cleanup: RefCell::new(None),
        };
        
        // Run immediately to establish dependencies
        effect.run();
        effect
    }
    
    fn run(&self) {
        // Clean up previous run
        if let Some(cleanup) = self.cleanup.borrow_mut().take() {
            cleanup();
        }
        
        // Set as current observer
        set_current_observer(Rc::downgrade(&(self as &dyn Subscriber)));
        
        // Run the effect
        (self.f.borrow_mut())();
        
        // Clear observer
        clear_current_observer();
    }
}

impl Subscriber for Effect {
    fn notify(&self) {
        self.run();
    }
}

// Public API
pub fn create_effect<F>(f: F) -> Effect
where
    F: FnMut() + 'static,
{
    Effect::new(f)
}

pub fn create_effect_with_deps<F, D, const N: usize>(deps: [D; N], f: F) -> Effect
where
    F: FnMut() + 'static,
    D: Dependency,
{
    let mut prev_deps = deps.clone();
    Effect::new(move || {
        let changed = deps.iter().zip(&prev_deps)
            .any(|(curr, prev)| curr.has_changed(prev));
        
        if changed {
            f();
            prev_deps = deps.clone();
        }
    })
}
```

### Memo (Computed Values)

```rust
pub struct Memo<T> {
    signal: RwSignal<Option<T>>,
    compute: Rc<RefCell<Box<dyn Fn() -> T>>>,
    effect: Effect,
}

impl<T: Clone + 'static> Memo<T> {
    pub fn new<F>(compute: F) -> Self
    where
        F: Fn() -> T + 'static,
    {
        let signal = RwSignal::new(None);
        let compute = Rc::new(RefCell::new(Box::new(compute) as Box<dyn Fn() -> T>));
        
        let signal_clone = signal.clone();
        let compute_clone = compute.clone();
        
        let effect = create_effect(move || {
            let value = (compute_clone.borrow())();
            signal_clone.set(Some(value));
        });
        
        Self { signal, compute, effect }
    }
    
    pub fn get(&self) -> T {
        self.signal.with(|opt| {
            opt.clone().unwrap_or_else(|| {
                let value = (self.compute.borrow())();
                self.signal.set(Some(value.clone()));
                value
            })
        })
    }
}

pub fn create_memo<T, F>(compute: F) -> Memo<T>
where
    T: Clone + 'static,
    F: Fn() -> T + 'static,
{
    Memo::new(compute)
}

// Selector for efficient list updates
pub struct Selector<T> {
    source: Signal<Vec<T>>,
    selected: Signal<HashSet<usize>>,
}

impl<T: PartialEq + Clone> Selector<T> {
    pub fn new(source: Signal<Vec<T>>) -> Self {
        Self {
            source,
            selected: Signal::new_rw(HashSet::new()),
        }
    }
    
    pub fn is_selected(&self, index: usize) -> Signal<bool> {
        create_memo(move || self.selected.get().contains(&index))
    }
}
```

### Resource System (Async Data)

```rust
use futures::Future;

pub struct Resource<T, S = ()> {
    source: Signal<S>,
    fetcher: Rc<dyn Fn(S) -> Pin<Box<dyn Future<Output = Result<T, Error>>>>>,
    value: RwSignal<ResourceState<T>>,
    version: RwSignal<u64>,
}

#[derive(Clone)]
pub enum ResourceState<T> {
    Idle,
    Loading,
    Ready(T),
    Error(String),
}

impl<T: Clone + 'static, S: Clone + 'static> Resource<T, S> {
    pub fn new<Fut, F>(source: Signal<S>, fetcher: F) -> Self
    where
        Fut: Future<Output = Result<T, Error>> + 'static,
        F: Fn(S) -> Fut + 'static,
    {
        let value = RwSignal::new(ResourceState::Idle);
        let version = RwSignal::new(0);
        
        let resource = Self {
            source: source.clone(),
            fetcher: Rc::new(move |s| Box::pin(fetcher(s))),
            value: value.clone(),
            version: version.clone(),
        };
        
        // Create effect to refetch when source changes
        create_effect({
            let resource = resource.clone();
            move || {
                let source_value = source.get();
                resource.refetch_with(source_value);
            }
        });
        
        resource
    }
    
    pub fn read(&self) -> ResourceState<T> {
        self.value.get()
    }
    
    pub fn loading(&self) -> Signal<bool> {
        create_memo(move || matches!(self.value.get(), ResourceState::Loading))
    }
    
    pub fn refetch(&self) {
        let source_value = self.source.get_untracked();
        self.refetch_with(source_value);
    }
    
    fn refetch_with(&self, source: S) {
        let version = self.version.get() + 1;
        self.version.set(version);
        self.value.set(ResourceState::Loading);
        
        let value = self.value.clone();
        let version_signal = self.version.clone();
        let future = (self.fetcher)(source);
        
        spawn_local(async move {
            match future.await {
                Ok(data) => {
                    // Only update if this is still the latest request
                    if version_signal.get() == version {
                        value.set(ResourceState::Ready(data));
                    }
                }
                Err(err) => {
                    if version_signal.get() == version {
                        value.set(ResourceState::Error(err.to_string()));
                    }
                }
            }
        });
    }
}

pub fn create_resource<T, S, Fut, F>(
    source: impl Fn() -> S + 'static,
    fetcher: F,
) -> Resource<T, S>
where
    T: Clone + 'static,
    S: Clone + 'static,
    Fut: Future<Output = Result<T, Error>> + 'static,
    F: Fn(S) -> Fut + 'static,
{
    let source_signal = create_memo(source);
    Resource::new(source_signal, fetcher)
}
```

## Store Pattern

### Reactive Store Implementation

```rust
// Store trait for nested reactive state
pub trait Store {
    fn subscribe(&self, path: StorePath, subscriber: Weak<dyn Subscriber>);
    fn unsubscribe(&self, path: StorePath, subscriber: &Weak<dyn Subscriber>);
    fn trigger(&self, path: StorePath);
}

#[derive(Store)]
pub struct AppStore {
    pub user: UserStore,
    pub settings: SettingsStore,
    pub notifications: RwSignal<Vec<Notification>>,
    pub theme: RwSignal<Theme>,
}

#[derive(Store)]
pub struct UserStore {
    pub id: RwSignal<Option<UserId>>,
    pub name: RwSignal<String>,
    pub email: RwSignal<String>,
    pub preferences: PreferencesStore,
}

// Generated by derive macro
impl Store for AppStore {
    fn subscribe(&self, path: StorePath, subscriber: Weak<dyn Subscriber>) {
        match path.segment(0) {
            Some("user") => self.user.subscribe(path.slice(1..), subscriber),
            Some("settings") => self.settings.subscribe(path.slice(1..), subscriber),
            Some("notifications") => self.notifications.signal.subscribe(subscriber),
            Some("theme") => self.theme.signal.subscribe(subscriber),
            _ => {}
        }
    }
    
    // ... other methods
}

// Store access with path
impl AppStore {
    pub fn select<T>(&self, path: &str) -> Signal<T> 
    where
        T: FromStore,
    {
        // Parse path and return signal for that path
        // e.g., "user.preferences.language" -> Signal<String>
    }
    
    pub fn update<T>(&self, path: &str, f: impl FnOnce(&mut T))
    where
        T: FromStore,
    {
        // Update value at path and trigger subscribers
    }
}

// Derive macro for automatic store field access
#[derive(StoreField)]
pub struct TodoItem {
    pub id: RwSignal<TodoId>,
    pub text: RwSignal<String>,
    pub completed: RwSignal<bool>,
    pub tags: RwSignal<Vec<String>>,
}

// Usage
let store = AppStore::new();
let user_name = store.user.name.get();
store.user.preferences.theme.set(Theme::Dark);

// Reactive list store
pub struct ListStore<T> {
    items: RwSignal<Vec<T>>,
    selection: RwSignal<HashSet<usize>>,
    filter: RwSignal<Option<Box<dyn Fn(&T) -> bool>>>,
}

impl<T: Clone> ListStore<T> {
    pub fn filtered_items(&self) -> Memo<Vec<T>> {
        create_memo(move || {
            let items = self.items.get();
            if let Some(filter) = &*self.filter.get() {
                items.into_iter().filter(filter).collect()
            } else {
                items
            }
        })
    }
}
```

## Context API

### Provider/Consumer Pattern

```rust
use std::any::{Any, TypeId};

// Context storage
thread_local! {
    static CONTEXTS: RefCell<HashMap<TypeId, Rc<dyn Any>>> = RefCell::new(HashMap::new());
}

// Context provider
#[component]
pub fn Provider<T, V>(
    value: T,
    children: Children,
) -> impl View
where
    T: Clone + 'static,
    V: View,
{
    CONTEXTS.with(|contexts| {
        contexts.borrow_mut().insert(
            TypeId::of::<T>(),
            Rc::new(value) as Rc<dyn Any>,
        );
    });
    
    children()
}

// Context consumer
pub fn use_context<T: Clone + 'static>() -> Option<T> {
    CONTEXTS.with(|contexts| {
        contexts
            .borrow()
            .get(&TypeId::of::<T>())
            .and_then(|rc| rc.downcast_ref::<T>())
            .cloned()
    })
}

// Reactive context
pub fn provide_context<T: 'static>(value: T) -> ScopeDisposer {
    let type_id = TypeId::of::<T>();
    CONTEXTS.with(|contexts| {
        contexts.borrow_mut().insert(type_id, Rc::new(value) as Rc<dyn Any>);
    });
    
    ScopeDisposer::new(move || {
        CONTEXTS.with(|contexts| {
            contexts.borrow_mut().remove(&type_id);
        });
    })
}

// Example usage
#[component]
pub fn App() -> impl View {
    let theme = Theme::default();
    let auth = AuthState::new();
    
    view! {
        <Provider value=theme>
            <Provider value=auth>
                <Router />
            </Provider>
        </Provider>
    }
}

#[component]
pub fn ThemedComponent() -> impl View {
    let theme = use_context::<Theme>().expect("Theme not provided");
    
    view! {
        <div style=theme.container_style()>
            // ...
        </div>
    }
}
```

## Action System

### Async Actions

```rust
pub struct Action<I, O> {
    input: RwSignal<Option<I>>,
    output: RwSignal<Option<Result<O, Error>>>,
    pending: RwSignal<bool>,
    version: RwSignal<u64>,
}

impl<I: Clone + 'static, O: Clone + 'static> Action<I, O> {
    pub fn new<F, Fut>(action_fn: F) -> Self
    where
        F: Fn(I) -> Fut + 'static,
        Fut: Future<Output = Result<O, Error>> + 'static,
    {
        let action = Self {
            input: RwSignal::new(None),
            output: RwSignal::new(None),
            pending: RwSignal::new(false),
            version: RwSignal::new(0),
        };
        
        create_effect({
            let action = action.clone();
            let action_fn = Rc::new(action_fn);
            
            move || {
                if let Some(input) = action.input.get() {
                    action.dispatch_with(input, action_fn.clone());
                }
            }
        });
        
        action
    }
    
    pub fn dispatch(&self, input: I) {
        self.input.set(Some(input));
    }
    
    fn dispatch_with(&self, input: I, action_fn: Rc<impl Fn(I) -> impl Future<Output = Result<O, Error>>>) {
        let version = self.version.get() + 1;
        self.version.set(version);
        self.pending.set(true);
        
        let output = self.output.clone();
        let pending = self.pending.clone();
        let version_signal = self.version.clone();
        
        spawn_local(async move {
            let result = action_fn(input).await;
            
            // Only update if this is still the latest action
            if version_signal.get() == version {
                output.set(Some(result));
                pending.set(false);
            }
        });
    }
    
    pub fn pending(&self) -> ReadSignal<bool> {
        self.pending.read_only()
    }
    
    pub fn value(&self) -> ReadSignal<Option<Result<O, Error>>> {
        self.output.read_only()
    }
}

// Usage
let save_action = create_action(|data: FormData| async move {
    api::save_form(data).await
});

// In component
view! {
    <form on:submit=move |e| {
        e.prevent_default();
        let data = get_form_data(&e);
        save_action.dispatch(data);
    }>
        // form fields...
        <button 
            type="submit"
            disabled=move || save_action.pending()
        >
            {move || if save_action.pending() {
                "Saving..."
            } else {
                "Save"
            }}
        </button>
    </form>
    
    {move || save_action.value().get().map(|result| match result {
        Ok(_) => view! { <Alert variant=Success>"Saved successfully!"</Alert> },
        Err(e) => view! { <Alert variant=Error>{e.to_string()}</Alert> },
    })}
}
```

## Derived State Patterns

### Computed Collections

```rust
pub struct DerivedList<T> {
    source: Signal<Vec<T>>,
    filter: Signal<Box<dyn Fn(&T) -> bool>>,
    sort: Signal<Box<dyn Fn(&T, &T) -> Ordering>>,
    items: Memo<Vec<T>>,
}

impl<T: Clone + 'static> DerivedList<T> {
    pub fn new(source: Signal<Vec<T>>) -> Self {
        let filter = Signal::new_rw(Box::new(|_: &T| true) as Box<dyn Fn(&T) -> bool>);
        let sort = Signal::new_rw(Box::new(|_: &T, _: &T| Ordering::Equal) as Box<dyn Fn(&T, &T) -> Ordering>);
        
        let items = create_memo({
            let source = source.clone();
            let filter = filter.clone();
            let sort = sort.clone();
            
            move || {
                let mut items: Vec<T> = source
                    .get()
                    .into_iter()
                    .filter(|item| (filter.get())(item))
                    .collect();
                
                items.sort_by(|a, b| (sort.get())(a, b));
                items
            }
        });
        
        Self { source, filter, sort, items }
    }
    
    pub fn set_filter(&self, f: impl Fn(&T) -> bool + 'static) {
        self.filter.set(Box::new(f));
    }
    
    pub fn set_sort(&self, f: impl Fn(&T, &T) -> Ordering + 'static) {
        self.sort.set(Box::new(f));
    }
    
    pub fn items(&self) -> Vec<T> {
        self.items.get()
    }
}

// Aggregate computations
pub fn create_aggregation<T, R>(
    source: Signal<Vec<T>>,
    aggregate: impl Fn(&[T]) -> R + 'static,
) -> Memo<R>
where
    T: Clone + 'static,
    R: Clone + 'static,
{
    create_memo(move || aggregate(&source.get()))
}

// Usage
let total = create_aggregation(items, |items| {
    items.iter().map(|i| i.price).sum::<f64>()
});

let average = create_aggregation(items, |items| {
    if items.is_empty() {
        0.0
    } else {
        items.iter().map(|i| i.score).sum::<f64>() / items.len() as f64
    }
});
```

## Persistence Layer

### Local Storage Integration

```rust
pub struct PersistedSignal<T> {
    signal: RwSignal<T>,
    key: String,
}

impl<T> PersistedSignal<T>
where
    T: Serialize + DeserializeOwned + Clone + 'static,
{
    pub fn new(key: impl Into<String>, initial: T) -> Self {
        let key = key.into();
        
        // Load from storage or use initial
        let value = load_from_storage(&key).unwrap_or(initial);
        let signal = RwSignal::new(value);
        
        // Save on changes
        create_effect({
            let signal = signal.clone();
            let key = key.clone();
            move || {
                let value = signal.get();
                save_to_storage(&key, &value);
            }
        });
        
        Self { signal, key }
    }
    
    pub fn get(&self) -> T {
        self.signal.get()
    }
    
    pub fn set(&self, value: T) {
        self.signal.set(value);
    }
}

// Storage abstraction
trait StorageBackend {
    fn get(&self, key: &str) -> Option<String>;
    fn set(&self, key: &str, value: &str);
    fn remove(&self, key: &str);
}

struct LocalStorageBackend;

impl StorageBackend for LocalStorageBackend {
    fn get(&self, key: &str) -> Option<String> {
        window()
            .local_storage()
            .ok()
            .flatten()
            .and_then(|s| s.get_item(key).ok())
            .flatten()
    }
    
    fn set(&self, key: &str, value: &str) {
        let _ = window()
            .local_storage()
            .ok()
            .flatten()
            .and_then(|s| s.set_item(key, value).ok());
    }
    
    fn remove(&self, key: &str) {
        let _ = window()
            .local_storage()
            .ok()
            .flatten()
            .and_then(|s| s.remove_item(key).ok());
    }
}
```

## Performance Optimizations

### Batching Updates

```rust
pub struct BatchedUpdates {
    pending: RefCell<Vec<Box<dyn FnOnce()>>>,
    scheduled: Cell<bool>,
}

impl BatchedUpdates {
    pub fn new() -> Self {
        Self {
            pending: RefCell::new(Vec::new()),
            scheduled: Cell::new(false),
        }
    }
    
    pub fn batch<R>(&self, f: impl FnOnce() -> R) -> R {
        // Collect updates
        let result = f();
        
        // Schedule flush if not already scheduled
        if !self.scheduled.get() {
            self.scheduled.set(true);
            request_animation_frame(|| {
                self.flush();
            });
        }
        
        result
    }
    
    fn flush(&self) {
        let updates = self.pending.borrow_mut().drain(..).collect::<Vec<_>>();
        for update in updates {
            update();
        }
        self.scheduled.set(false);
    }
}

// Usage
batch(|| {
    signal1.set(value1);
    signal2.set(value2);
    signal3.set(value3);
    // All updates happen together
});
```