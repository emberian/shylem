## Vision

Shylem is a modern Rust UI toolkit that makes building real apps (native + web, mobile later) pleasant and productive. It prioritizes:

- Developer ergonomics: simple, composable components and predictable state flows
- Cross‑platform reach: web and desktop first; mobile via future backends
- Design systems: theming, tokens, variants, and accessibility baked in
- Performance: zero-cost abstractions where practical; compile-time safety
- Progressive enhancement: start simple, opt into advanced features

We do not aim to interop with Xilem; instead, we provide our own component abstraction and renderers. We will, however, borrow good ideas from Xilem/SwiftUI/React/Leptos.

## Primary Goals

- Single codebase, multiple targets (web, native; mobile later)
- Headless + styled component pairs: logic separated from presentation; easy to replace skins
- Uniform theming: design tokens, light/dark/auto, color roles, density, radius, typography
- Predictable state: unidirectional data flow with signals/derived selectors; async-friendly actions
- First-class navigation/routing and page/layout composition
- Forms: validation, error boundaries, async submit, progressive disclosure
- Accessibility: focus management, keyboard nav, ARIA by default
- Data‑viz primitives and composition (charts, metrics, progress)
- Good DX: hot reload/devtools where possible; story/gallery; type-safe APIs

## Non-Goals (for now)

- Full CSS cascade or browser-level layout engine
- Pixel‑perfect parity with any specific design system
- Animations beyond simple transitions initially
- Immediate mobile renderers (can be a phase 2)

## Initial Deliverables

- Core component model and renderer abstraction
- Foundational components: layout, typography, inputs, buttons, cards, lists, nav
- Theming with tokens and variants; global theme provider; per-tree overrides
- Router (web/native abstraction), layout shells, breadcrumbs, sidebar/bottom nav
- Forms (inputs, form provider, validation, submission state)
- Data‑viz: simple stat tiles, progress bars, histograms/lines (headless + simple skins)

## Success Criteria

- Build a small sample app (Dashboard → Learning → Analytics) for both web and native from same code
- Theme switch (light/dark/auto) affects all built-ins consistently
- Component gallery with props/controls demonstrates coverage


