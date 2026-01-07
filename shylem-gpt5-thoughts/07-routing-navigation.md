## Routing & Navigation

### Requirements
- Nested routes, layouts, and shared loaders
- Type-safe params; navigation guards
- Works on web (history API) and native (stack-based nav)

### API Sketch

```rust
let routes = routes![
  ("/", layout: app_shell, children: [
    ("/", view: dashboard),
    ("/learning", view: learning),
    ("/analytics", view: analytics),
  ])
];

Router::new(routes).with_not_found(not_found)
```

Navigation from components uses injected `Navigator` trait.


