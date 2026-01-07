## Subagent Briefs

### Subagent A: Leptos Core Survey
- Goal: Extract the minimum viable reactive primitives and component composition patterns we can adopt without macros.
- Focus Files: `leptos/src`, `leptos_dom/src`, `leptos_macro` (skim), `server_fn/*` (defer), `leptos-use` patterns.
- Deliverables: Summary of signal/memo/effect ergonomics; pitfalls; ideas to port as minimal traits/types.

### Subagent B: Xilem/Masonry Review
- Goal: Identify useful layout and rendering concepts we can mirror without coupling to Xilem types.
- Focus: `xilem/*`, `masonry_*/*` for layout constraints, flex/grid, text measurement.
- Deliverables: Notes on layout API that maps well to both DOM and native; pitfalls with tuple composition.

### Subagent C: Design Systems Recon
- Goal: Compile token sets and component variants from Ant Design/Material/Fluent.
- Deliverables: Token tables (colors/typography/spacing/radius/shadow), component variant matrices (button/input/select/card/nav), accessibility defaults.

### Subagent D: Router Patterns
- Goal: Compare React Router, Leptos Router, and native stack navigation.
- Deliverables: API sketch for nested layouts, loaders/actions, transitions; web/native backends.

### Subagent E: Forms & Validation
- Goal: Survey form libs (web and Rust domains), propose a simple validation DSL and async submit pattern with `Action<T>`.
- Deliverables: API + examples; a11y checklist (labels, errors, aria-live).

Each subagent should produce a short `.md` report in this folder and propose API snippets consistent with `Node` + tokens + variants.


