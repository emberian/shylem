## Components: Headless + Skins

Example: Button

Headless state (serializable):
```rust
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct ButtonState { pub disabled: bool, pub loading: bool, pub focused: bool }
```

Headless behavior exposes parts (root, label, icon) and ARIA roles. Skin consumes `ButtonState + Theme` to produce `Node` with styles/variants.

Compound components (Tabs, Modal, Select, Table) expose contexts for coordination; all internal UI state lives in serializable structs.


