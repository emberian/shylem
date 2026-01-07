# Shylem Design Documentation

## Overview

This directory contains comprehensive design documentation for Shylem, a production-ready component library and reactive framework built on top of Xilem, inspired by Leptos and other modern UI frameworks.

## Documents

### Core Design
1. **[Vision & Requirements](01-vision-requirements.md)** - Project goals, problem statement, and requirements
2. **[Architecture](02-architecture.md)** - System architecture, layers, and integration strategy
3. **[Component API](03-component-api.md)** - Component model, props, and composition patterns

### Technical Design
4. **[Theming & Styling](04-theming-styling.md)** - Design tokens, theming system, and styling approaches
5. **[State & Reactivity](05-state-reactivity.md)** - Reactive primitives, signals, effects, and state management
6. **[Cross-Platform](06-cross-platform.md)** - Platform abstraction layer and adaptive components

### Implementation
7. **[Implementation Roadmap](07-implementation-roadmap.md)** - Phased development plan with milestones

## Key Insights from Analysis

### Xilem's Strengths
- Solid reactive architecture
- Type-safe throughout
- Good performance characteristics
- Clean separation of concerns

### Xilem's Limitations (What Shylem Addresses)
1. **Limited Component Library** - Shylem provides 50+ production-ready components
2. **No Theming System** - Shylem adds comprehensive theming with design tokens
3. **Basic State Management** - Shylem adds signals, stores, and context API
4. **No Router** - Shylem includes type-safe routing
5. **Limited Developer Experience** - Shylem adds hot reload, better errors, and tooling

### Leptos Patterns Adopted
- **Fine-grained reactivity** with signals and effects
- **Resource pattern** for async data loading
- **Suspense boundaries** for loading states
- **Server functions** (future)
- **Component macro** for ergonomic syntax

### Unique Shylem Innovations
1. **True cross-platform** - Single codebase for native/web/mobile
2. **Adaptive components** - Platform-aware UI that follows guidelines
3. **Incremental adoption** - Works alongside raw Xilem code
4. **Design token system** - Consistent theming across platforms
5. **Built-in accessibility** - A11y as a first-class concern

## Architecture Summary

```
┌─────────────────────────────────┐
│      User Applications          │
├─────────────────────────────────┤
│    Shylem Component Library     │  50+ production components
├─────────────────────────────────┤
│    Shylem Reactive Core         │  Signals, Effects, Resources
├─────────────────────────────────┤
│   Platform Abstraction Layer    │  Native/Web/Mobile
├─────────────────────────────────┤
│         Xilem Core              │  View system, layout
└─────────────────────────────────┘
```

## Getting Started (Future)

```rust
// Install Shylem
cargo add shylem

// Create your first component
use shylem::prelude::*;

#[component]
fn App() -> impl View {
    let (count, set_count) = create_signal(0);
    
    view! {
        <Card title="Welcome to Shylem!">
            <Text>"Count: " {count}</Text>
            <Button 
                variant=ButtonVariant::Primary
                on_click=move |_| set_count.update(|n| *n + 1)
            >
                "Increment"
            </Button>
        </Card>
    }
}

// Run on any platform
fn main() {
    shylem::run(App);
}
```

## Design Principles

1. **Developer First** - Excellent DX with clear APIs and helpful errors
2. **Type Safety** - Leverage Rust's type system for correctness
3. **Performance** - Fast by default, optimize where needed
4. **Accessibility** - Built-in a11y support, not an afterthought
5. **Progressive** - Start simple, scale to complex
6. **Flexible** - Escape hatches when needed
7. **Community** - Open development, welcoming to contributors

## Comparison with Alternatives

| Feature | Xilem (Raw) | Shylem | Leptos | Dioxus | Yew |
|---------|------------|---------|---------|---------|-----|
| Component Library | ❌ | ✅ 50+ | ❌ | ⚠️ Basic | ⚠️ Basic |
| Reactive System | ⚠️ Basic | ✅ Signals | ✅ Signals | ✅ Hooks | ⚠️ Basic |
| Cross-Platform | ⚠️ Native | ✅ All | ❌ Web | ⚠️ Some | ❌ Web |
| Theming | ❌ | ✅ Tokens | ❌ | ⚠️ Basic | ❌ |
| Router | ❌ | ✅ | ✅ | ✅ | ✅ |
| Hot Reload | ❌ | ✅ | ✅ | ✅ | ⚠️ |
| Type Safety | ✅ | ✅ | ✅ | ✅ | ✅ |
| Learning Curve | 😐 | 😊 | 😊 | 😊 | 😐 |

## Status

This is a comprehensive design phase. Implementation will begin following the roadmap outlined in the documentation.

## Contributing

We welcome contributions! Please read through the design documents to understand the architecture and vision. Key areas needing help:

1. Component implementations
2. Platform adaptations
3. Testing infrastructure
4. Documentation and examples
5. Performance optimization

## License

MIT - See LICENSE file for details