## Open Questions

- Node vs. trait-object rendering perf tradeoffs? Inline enums for common primitives?
- How far to go with SSR early on?
- What minimal reactive core suffices without macros? Integrate with existing crates?
- Charting: build in-house primitives vs. integrate with `plotters`/`chartistry`?
- Theming overrides API shape: props vs. style builders vs. classnames (web)?
- Internationalization: baseline direction (LTR/RTL) and number/date formatting hooks
- Async runtime assumptions: `wasm_bindgen_futures` on web, `tokio` on native?


