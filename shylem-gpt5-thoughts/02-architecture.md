## High-Level Architecture

Shylem is split into layered crates (proposed):

- `shylem-core`: component trait, props/state patterns, event model, theme tokens, layout helpers, router interfaces.
- `shylem-web`: DOM renderer; DOM event adapters; SSR-friendly API later.
- `shylem-native`: desktop renderer (e.g., winit/skia or Xilem backend concepts but not coupled to Xilem types); platform shims.
- `shylem-mobile` (later): iOS/Android backends.
- `shylem-design`: default theme, tokens, component skins (Ant‑ish/Material‑ish), icons.
- `shylem-labs`: gallery, devtools, fixtures, visual tests.

## Component Model

- Components are structs with typed Props; return a platform-agnostic `Node` tree.
- Two layers:
  - Headless components expose state machines, ARIA roles, keyboard behavior.
  - Skins map headless parts to visual primitives (buttons, labels, layout) using theme tokens.
- Events are strongly typed closures. Async actions use `Action<T>` wrappers to carry pending/success/error states.

## Render Abstraction

- `trait Renderer`: builds `Node` trees to platform views.
- `Node` is a lightweight virtual element with:
  - tag/type (div/row/stack/button/label/svg)
  - props (attributes, styles resolved from tokens)
  - children
- The web renderer translates to DOM; the native renderer builds platform widgets.

## State and Reactivity

- Signals/Stores: lightweight reactive primitives inspired by Leptos but minimal (no macro requirement initially).
- Derived values and memoization; effects for subscriptions.
- Actions encapsulate async; reducers for complex flows.

## Routing

- `Router` trait with web/native backends. Supports layouts, nested routes, loaders/actions, transitions.
- Typed route params; navigation guards.

## Theming

- Theme = tokens + variants.
- Tokens: color roles, typography scale, spacing, radius, shadow, motion.
- Variants: size (sm/md/lg), emphasis (solid/outline/ghost), state (hover/active/disabled), tone (primary/success/warning/error/info/neutral).
- Theme provider at root; overrides per subtree.

## Files in this repo now

Current `src/components` shows an early trait‑based facade over web/native backends. We’ll evolve this into the headless/skin split and tokenized styles.


