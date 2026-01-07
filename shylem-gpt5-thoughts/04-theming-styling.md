## Theming & Styling

### Design Tokens

- Color roles: `primary, secondary, success, warning, error, info, surface, background, text, text_muted`
- Typography: font families, scale steps, weights
- Spacing: 0, 2, 4, 8, 12, 16, 24, 32
- Radius: none, sm, md, lg, full
- Shadows: sm, md, lg
- Motion: durations and easings

Tokens are resolved into concrete styles per renderer (CSS on web, native colors/fonts elsewhere).

### Variants

Controls have variants: `solid | outline | ghost` and sizes: `sm | md | lg`.

### Theme Provider

```rust
pub struct Theme { /* tokens + scales */ }
pub struct ThemeProvider; // places Theme in context

ThemeProvider::with(theme, app())
```

### Styling Strategy

- No full cascade. Styles are computed from tokens + variants per component.
- Allow overrides via style props and per-subtree theme overrides.
- Optional CSS class emission on web for easy user overrides.

### Dark/Light/Auto

- Built-in themes for light/dark; `Auto` respects system setting (web prefers-color-scheme; native OS).


