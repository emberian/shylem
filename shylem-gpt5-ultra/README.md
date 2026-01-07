## Shylem GPT‑5 Ultra Design

An integrated, renderer-agnostic UI framework design for Rust that:
- Treats all application state (including transient UI state) as serializable by default
- Supports deterministic action logs for simulation, replay, time travel, and hot reloading with state retention
- Provides a fine‑grained reactive core inspired by Leptos with explicit ownership and context
- Uses a platform‑neutral `Node` tree with tokenized styling and a headless+skin component model
- Includes routing, forms, a11y, and a production‑ready component library plan

This spec folds in insights from `core_desc/*` and `shylem-thoughts/*` and intentionally does not depend on Xilem at runtime.



