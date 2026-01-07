## Renderers & Platforms

### Web
- DOM renderer that maps `Node` → DOM elements
- Event adapters (on_click, on_input, on_change, key/focus)
- Optional SSR story later (static preregistration of elements + hydration)

### Native (Desktop)
- Renderer backed by a widget toolkit (potentially winit + skia or a light wrapper)
- Translate layout primitives to flex/grid constraints; map tokens to platform colors/fonts

### Mobile (Later)
- iOS/Android backends; reuse component model; platform idioms for touch/gestures

### Layout Engine
- Flex and Grid primitives in `Node` props; renderers translate to CSS flex/grid on web and appropriate native layout constructs

### Assets & Icons
- Icon registry with platform-specific rendering (SVG on web, vector/bitmap on native)


