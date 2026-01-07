# Shylem Component API Design

## Component Definition

### Basic Component Pattern

```rust
use shylem::prelude::*;

// Simple functional component
#[component]
pub fn Counter() -> impl View {
    let (count, set_count) = create_signal(0);
    
    view! {
        <div>
            <p>"Count: " {count}</p>
            <Button on_click=move |_| set_count.update(|n| *n + 1)>
                "Increment"
            </Button>
        </div>
    }
}

// Component with props
#[component]
pub fn Greeting(
    #[prop(into)] name: String,
    #[prop(default = "Hello")] greeting: &'static str,
    #[prop(optional)] title: Option<String>,
) -> impl View {
    view! {
        <div>
            {title.map(|t| view! { <h1>{t}</h1> })}
            <p>{greeting} ", " {name} "!"</p>
        </div>
    }
}

// Component with children
#[component]
pub fn Card(
    children: Children,
    #[prop(optional)] title: Option<String>,
) -> impl View {
    view! {
        <div class="card">
            {title.map(|t| view! { <h3 class="card-title">{t}</h3> })}
            <div class="card-body">
                {children()}
            </div>
        </div>
    }
}
```

### Class-based Component Pattern

```rust
// For complex stateful components
pub struct DataTable {
    data: Resource<Vec<Item>>,
    selected: RwSignal<HashSet<usize>>,
    sort_by: RwSignal<SortConfig>,
    filter: RwSignal<FilterConfig>,
}

impl DataTable {
    pub fn new(data_source: impl Fn() -> Future<Vec<Item>> + 'static) -> Self {
        Self {
            data: create_resource(|| (), move |_| data_source()),
            selected: create_rw_signal(HashSet::new()),
            sort_by: create_rw_signal(SortConfig::default()),
            filter: create_rw_signal(FilterConfig::default()),
        }
    }
}

impl Component for DataTable {
    fn view(&self) -> impl View {
        let data = self.data.read();
        let selected = self.selected.read();
        
        view! {
            <Suspense fallback=|| view! { <Spinner /> }>
                {move || match data.get() {
                    None => view! { <div>"Loading..."</div> },
                    Some(items) => self.render_table(items),
                }}
            </Suspense>
        }
    }
}
```

## Component Props

### Prop Types and Attributes

```rust
#[derive(Props)]
pub struct ButtonProps {
    // Required props
    pub label: String,
    
    // Optional with default
    #[prop(default = ButtonVariant::Default)]
    pub variant: ButtonVariant,
    
    // Optional
    #[prop(optional)]
    pub icon: Option<Icon>,
    
    // Generic with Into conversion
    #[prop(into)]
    pub class: String,
    
    // Callback
    pub on_click: Callback<MouseEvent>,
    
    // Builder pattern setter
    #[prop(strip_option)]
    pub disabled: Option<bool>,
}

// Usage with builder pattern
Button::builder()
    .label("Submit")
    .variant(ButtonVariant::Primary)
    .icon(Icon::Check)
    .on_click(|_| submit_form())
    .disabled(form_invalid)
    .build()
```

## Reactive Primitives

### Signals

```rust
// Creating signals
let (read, write) = create_signal(0);
let rw_signal = create_rw_signal("Hello");

// Reading signals
let value = read.get();
let value_untracked = read.get_untracked();

// Writing signals
write.set(5);
write.update(|n| *n + 1);

// Derived signals
let doubled = create_memo(move |_| read.get() * 2);
```

### Effects

```rust
// Basic effect
create_effect(move |_| {
    println!("Count is: {}", count.get());
});

// Effect with cleanup
create_effect(move |prev| {
    let handler = window().set_interval(|| {
        set_count.update(|n| *n + 1);
    }, 1000);
    
    // Cleanup function
    on_cleanup(move || {
        window().clear_interval(handler);
    });
});

// Conditional effect
create_effect(move |_| {
    if enabled.get() {
        start_animation();
    } else {
        stop_animation();
    }
});
```

### Resources

```rust
// Basic resource
let user = create_resource(
    || user_id.get(),
    |id| async move {
        fetch_user(id).await
    },
);

// Resource with error handling
let data = create_resource(
    || query.get(),
    |q| async move {
        api::search(q).await
            .map_err(|e| format!("Search failed: {}", e))
    },
);

// Using resources in views
view! {
    <Suspense fallback=|| view! { <Spinner /> }>
        <ErrorBoundary fallback=|err| view! { <Alert>{err}</Alert> }>
            {move || user.read().map(|u| view! {
                <UserProfile user=u />
            })}
        </ErrorBoundary>
    </Suspense>
}
```

## Component Library Examples

### Button Component

```rust
#[component]
pub fn Button(
    #[prop(into)] label: MaybeSignal<String>,
    #[prop(default = ButtonVariant::Default)] variant: ButtonVariant,
    #[prop(default = ButtonSize::Medium)] size: ButtonSize,
    #[prop(optional)] icon: Option<Icon>,
    #[prop(optional)] loading: Option<Signal<bool>>,
    #[prop(optional)] disabled: Option<Signal<bool>>,
    on_click: Callback<MouseEvent>,
) -> impl View {
    let is_loading = loading.unwrap_or_else(|| create_signal(false).0);
    let is_disabled = disabled.unwrap_or_else(|| create_signal(false).0);
    
    view! {
        <button
            class=move || {
                classes![
                    "btn",
                    variant.class(),
                    size.class(),
                    is_loading.get().then_some("btn-loading"),
                    is_disabled.get().then_some("btn-disabled"),
                ]
            }
            disabled=move || is_disabled.get() || is_loading.get()
            on:click=move |e| {
                if !is_disabled.get() && !is_loading.get() {
                    on_click.call(e);
                }
            }
        >
            {move || if is_loading.get() {
                view! { <Spinner size=SpinnerSize::Small /> }
            } else {
                view! {
                    <>
                        {icon.map(|i| view! { <Icon icon=i /> })}
                        <span>{label.get()}</span>
                    </>
                }
            }}
        </button>
    }
}
```

### Input Component

```rust
#[component]
pub fn Input(
    #[prop(optional)] value: Option<RwSignal<String>>,
    #[prop(optional)] placeholder: Option<String>,
    #[prop(optional)] input_type: Option<InputType>,
    #[prop(optional)] error: Option<Signal<Option<String>>>,
    #[prop(optional)] on_change: Option<Callback<String>>,
    #[prop(optional)] on_blur: Option<Callback<FocusEvent>>,
    #[prop(optional)] validators: Option<Vec<Box<dyn Validator>>>,
) -> impl View {
    let input_type = input_type.unwrap_or(InputType::Text);
    let value = value.unwrap_or_else(|| create_rw_signal(String::new()));
    let error = error.unwrap_or_else(|| create_signal(None).0);
    
    view! {
        <div class="input-wrapper">
            <input
                type=input_type.as_str()
                class=move || {
                    classes![
                        "input",
                        error.get().is_some().then_some("input-error")
                    ]
                }
                placeholder=placeholder
                value=value
                on:input=move |e| {
                    let new_value = event_target_value(&e);
                    value.set(new_value.clone());
                    
                    if let Some(on_change) = &on_change {
                        on_change.call(new_value);
                    }
                    
                    // Run validators
                    if let Some(validators) = &validators {
                        for validator in validators {
                            if let Err(err) = validator.validate(&new_value) {
                                set_error.set(Some(err.to_string()));
                                return;
                            }
                        }
                        set_error.set(None);
                    }
                }
                on:blur=move |e| {
                    if let Some(on_blur) = &on_blur {
                        on_blur.call(e);
                    }
                }
            />
            {move || error.get().map(|err| view! {
                <span class="input-error-message">{err}</span>
            })}
        </div>
    }
}
```

### Modal Component

```rust
#[component]
pub fn Modal(
    show: Signal<bool>,
    #[prop(optional)] title: Option<String>,
    #[prop(optional)] size: Option<ModalSize>,
    #[prop(optional)] closable: Option<bool>,
    #[prop(optional)] on_close: Option<Callback<()>>,
    children: Children,
) -> impl View {
    let size = size.unwrap_or(ModalSize::Medium);
    let closable = closable.unwrap_or(true);
    
    // Handle escape key
    create_effect(move |_| {
        if show.get() && closable {
            let handle = window().on_keydown(move |e: KeyboardEvent| {
                if e.key() == "Escape" {
                    if let Some(on_close) = &on_close {
                        on_close.call(());
                    }
                }
            });
            
            on_cleanup(move || handle.remove());
        }
    });
    
    view! {
        <Portal>
            <Show when=show fallback=|| ()>
                <div 
                    class="modal-backdrop"
                    on:click=move |_| {
                        if closable {
                            if let Some(on_close) = &on_close {
                                on_close.call(());
                            }
                        }
                    }
                >
                    <div 
                        class=move || classes!["modal", size.class()]
                        on:click=|e| e.stop_propagation()
                    >
                        {title.map(|t| view! {
                            <div class="modal-header">
                                <h2>{t}</h2>
                                {closable.then(|| view! {
                                    <button 
                                        class="modal-close"
                                        on:click=move |_| {
                                            if let Some(on_close) = &on_close {
                                                on_close.call(());
                                            }
                                        }
                                    >
                                        <Icon icon=Icon::Close />
                                    </button>
                                })}
                            </div>
                        })}
                        <div class="modal-body">
                            {children()}
                        </div>
                    </div>
                </div>
            </Show>
        </Portal>
    }
}
```

### Table Component

```rust
#[component]
pub fn Table<T: TableRow + 'static>(
    data: Signal<Vec<T>>,
    columns: Vec<Column<T>>,
    #[prop(optional)] selectable: Option<bool>,
    #[prop(optional)] sortable: Option<bool>,
    #[prop(optional)] pagination: Option<PaginationConfig>,
    #[prop(optional)] on_row_click: Option<Callback<T>>,
) -> impl View {
    let selected = create_rw_signal(HashSet::<usize>::new());
    let sort_config = create_rw_signal(SortConfig::default());
    let current_page = create_rw_signal(0);
    
    let sorted_data = create_memo(move |_| {
        let mut data = data.get();
        if let Some(config) = sort_config.get() {
            data.sort_by(|a, b| config.compare(a, b));
        }
        data
    });
    
    let paginated_data = create_memo(move |_| {
        if let Some(config) = pagination {
            let start = current_page.get() * config.page_size;
            let end = start + config.page_size;
            sorted_data.get()[start..end.min(sorted_data.get().len())].to_vec()
        } else {
            sorted_data.get()
        }
    });
    
    view! {
        <div class="table-container">
            <table class="table">
                <thead>
                    <tr>
                        {selectable.then(|| view! {
                            <th>
                                <Checkbox
                                    checked=move || {
                                        selected.get().len() == data.get().len()
                                    }
                                    on_change=move |checked| {
                                        if checked {
                                            selected.set((0..data.get().len()).collect());
                                        } else {
                                            selected.set(HashSet::new());
                                        }
                                    }
                                />
                            </th>
                        })}
                        {columns.iter().map(|col| view! {
                            <th
                                class=move || {
                                    classes![
                                        sortable.then_some("sortable"),
                                        (sort_config.get().column == col.key)
                                            .then_some("sorted")
                                    ]
                                }
                                on:click=move |_| {
                                    if sortable {
                                        sort_config.update(|config| {
                                            config.toggle_column(&col.key);
                                        });
                                    }
                                }
                            >
                                {col.title}
                                {sortable.then(|| view! {
                                    <SortIndicator config=sort_config column=col.key />
                                })}
                            </th>
                        }).collect_view()}
                    </tr>
                </thead>
                <tbody>
                    <For
                        each=move || paginated_data.get().into_iter().enumerate()
                        key=|(i, item)| (*i, item.key())
                        children=move |(i, item)| view! {
                            <tr
                                class=move || {
                                    classes![
                                        selected.get().contains(&i).then_some("selected"),
                                        "table-row"
                                    ]
                                }
                                on:click=move |_| {
                                    if let Some(on_row_click) = &on_row_click {
                                        on_row_click.call(item.clone());
                                    }
                                }
                            >
                                {selectable.then(|| view! {
                                    <td>
                                        <Checkbox
                                            checked=move || selected.get().contains(&i)
                                            on_change=move |checked| {
                                                selected.update(|s| {
                                                    if checked {
                                                        s.insert(i);
                                                    } else {
                                                        s.remove(&i);
                                                    }
                                                });
                                            }
                                        />
                                    </td>
                                })}
                                {columns.iter().map(|col| view! {
                                    <td>{col.render(&item)}</td>
                                }).collect_view()}
                            </tr>
                        }
                    />
                </tbody>
            </table>
            {pagination.map(|config| view! {
                <Pagination
                    total=move || data.get().len()
                    page_size=config.page_size
                    current=current_page
                />
            })}
        </div>
    }
}
```

## Hooks and Utilities

### Custom Hooks

```rust
// useLocalStorage hook
pub fn use_local_storage<T: Serialize + DeserializeOwned>(
    key: &'static str,
    initial: T,
) -> (Signal<T>, WriteSignal<T>) {
    let (read, write) = create_signal(
        window()
            .local_storage()
            .and_then(|s| s.get_item(key).ok())
            .and_then(|s| s.and_then(|v| serde_json::from_str(&v).ok()))
            .unwrap_or(initial)
    );
    
    create_effect(move |_| {
        let value = read.get();
        if let Ok(json) = serde_json::to_string(&value) {
            let _ = window()
                .local_storage()
                .and_then(|s| s.set_item(key, &json).ok());
        }
    });
    
    (read, write)
}

// useDebounce hook
pub fn use_debounce<T: Clone + 'static>(
    value: Signal<T>,
    delay_ms: u64,
) -> Signal<T> {
    let (debounced, set_debounced) = create_signal(value.get_untracked());
    
    create_effect(move |prev_handle: Option<TimeoutHandle>| {
        if let Some(handle) = prev_handle {
            handle.clear();
        }
        
        let current = value.get();
        let handle = set_timeout(
            move || set_debounced.set(current),
            Duration::from_millis(delay_ms),
        );
        
        Some(handle)
    });
    
    debounced
}

// useMediaQuery hook
pub fn use_media_query(query: &'static str) -> Signal<bool> {
    let (matches, set_matches) = create_signal(
        window()
            .match_media(query)
            .map(|mq| mq.matches())
            .unwrap_or(false)
    );
    
    create_effect(move |_| {
        if let Some(mq) = window().match_media(query) {
            let listener = Closure::wrap(Box::new(move |e: MediaQueryListEvent| {
                set_matches.set(e.matches());
            }) as Box<dyn FnMut(_)>);
            
            mq.add_listener_with_opt_callback(Some(listener.as_ref().unchecked_ref()));
            
            on_cleanup(move || {
                mq.remove_listener_with_opt_callback(Some(listener.as_ref().unchecked_ref()));
            });
        }
    });
    
    matches
}
```

## Platform-Specific APIs

### Adaptive Components

```rust
#[component]
pub fn AdaptiveButton(
    label: String,
    on_click: Callback<()>,
) -> impl View {
    let platform = use_platform();
    
    match platform {
        Platform::Ios => view! {
            <IosButton label=label on_tap=on_click />
        },
        Platform::Android => view! {
            <MaterialButton label=label on_click=on_click />
        },
        Platform::Web => view! {
            <Button label=label on_click=on_click />
        },
        Platform::Desktop => view! {
            <NativeButton label=label on_click=on_click />
        },
    }
}

// Platform-aware styling
#[component]
pub fn PlatformContainer(children: Children) -> impl View {
    let platform = use_platform();
    
    view! {
        <div class=platform.container_class()>
            {children()}
        </div>
    }
}
```