## Current State Notes (Repo `src/`)

Observed patterns in `src/components/*` and `src/example/*`:

- Components facade: `AppComponents` trait with dual backends (`web_components`, `native_components`). High-level functions in `builders.rs` re-export convenience builders.
- Output types are renderer-specific (`WebComponent`, `NativeComponent`), both wrapping an erased view (`AnyDomView`/`AnyWidgetView`).
- Layout relies on flex/grid primitives in the backend. Some native code uses tuples → potential arity limits.
- Theming: `AppColor`, `AppTheme` enums exist; mapping to renderer colors happens in each backend; no global theme/tokens layer yet.
- State: events are closures over `&mut AppState` (simple and pragmatic). No general reactive primitives; app flows are imperative.
- Navigation: `navigation.rs` builds sidebar/bottom nav using `Components::nav_button` and `state.navigate(...)`.
- Examples show: dashboard/learning/auth/settings/progress/analytics/social; useful coverage to define MVP surface.
- Viz: `viz/*` includes chart composition concepts; could be adapted into headless + skins model.

Gaps / Opportunities:

- Unify styling via tokens and variants to avoid duplicating color/size rules per backend.
- Replace tuple-assembled layouts with `Node` trees to remove arity constraints and simplify composition.
- Introduce headless components for accessibility and testability.
- Add router abstraction to unify web/native nav semantics.
- Basic reactive layer (signals/actions) to reduce manual state plumbing.


