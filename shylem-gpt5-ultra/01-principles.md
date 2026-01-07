## Principles

- Serializable by default: application state, UI/transient state, router state, form state, and effect state are designed to be (de)serializable with clear escape hatches.
- Determinism-first: user-visible state changes occur via typed Actions logged in an append-only journal; random/time/IO are isolated behind injectable providers.
- Headless-first components: logic, ARIA, and interaction models are separate from skins; skins use theme tokens and variants.
- Fine-grained reactivity: signals/memos/effects with explicit ownership and context; actions integrate cleanly with async.
- Renderer-agnostic: a `Node` tree with layout/style props resolves to Web/Native/Mobile; no reliance on specific widget stacks.
- Production features built-in: routing, forms/validation, error boundaries, suspense/transition, a11y, and testing hooks.



