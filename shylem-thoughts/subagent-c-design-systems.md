# Subagent C: Design Systems Reconnaissance Report

## Executive Summary

This report compiles comprehensive token sets and component variants from major design systems (Ant Design, Material Design 3, Fluent Design, and Tailwind CSS) to inform Shylem's unified theming system.

## 1. Color Token Analysis

### Ant Design Colors
```rust
pub struct AntColors {
    // Primary Palette (Blue by default)
    primary: ColorScale {
        50: "#e6f7ff",  // Lightest
        100: "#bae7ff",
        200: "#91d5ff",
        300: "#69c0ff",
        400: "#40a9ff",
        500: "#1890ff", // Base
        600: "#096dd9",
        700: "#0050b3",
        800: "#003a8c",
        900: "#002766", // Darkest
    },
    
    // Semantic Colors
    success: "#52c41a",
    warning: "#faad14", 
    error: "#f5222d",
    info: "#1890ff",
    
    // Neutral Grays
    gray: GrayScale { /* 13 levels */ },
}
```

### Material Design 3 Colors
```rust
pub struct MaterialColors {
    // Dynamic color roles
    primary: TonalPalette,        // 13 tones (0-100)
    secondary: TonalPalette,
    tertiary: TonalPalette,
    error: TonalPalette,
    neutral: TonalPalette,
    neutral_variant: TonalPalette,
    
    // Surface colors (adaptive)
    surface_dim: Color,     // Darkest surface
    surface: Color,         // Default surface
    surface_bright: Color,  // Brightest surface
    
    // State layers
    state_layers: StateOpacities {
        hover: 0.08,
        focus: 0.12,
        pressed: 0.12,
        dragged: 0.16,
    },
}
```

### Fluent Design Colors
```rust
pub struct FluentColors {
    // Brand ramp (16 shades)
    brand: BrandRamp {
        shade_10: Color,  // Darkest
        // ... through shade_160 (lightest)
    },
    
    // Neutral colors (background to foreground)
    neutral: NeutralRamp {
        black: "#000000",
        gray_190: "#201f1e",
        // ... 29 total shades
        white: "#ffffff",
    },
    
    // Communication colors
    comm_primary: "#0078d4",    // Primary blue
    comm_success: "#107c10",    // Green
    comm_warning: "#797673",    // Orange
    comm_error: "#d13438",      // Red
}
```

### Proposed Unified Color System for Shylem
```rust
pub struct ShylemColors {
    // Brand colors with 10-shade scales
    primary: ColorScale10,
    secondary: ColorScale10,
    tertiary: ColorScale10,
    
    // Semantic colors with 5-shade scales
    success: ColorScale5,
    warning: ColorScale5,
    error: ColorScale5,
    info: ColorScale5,
    
    // Neutral palette (15 shades)
    neutral: NeutralScale15,
    
    // Surface hierarchy
    surfaces: SurfaceColors {
        background: Color,      // Lowest level
        surface: Color,         // Cards, sheets
        surface_variant: Color, // Alternate surfaces
        overlay: Color,         // Modals, dropdowns
    },
    
    // Text hierarchy
    text: TextColors {
        primary: Color,      // 87% opacity
        secondary: Color,    // 60% opacity
        disabled: Color,     // 38% opacity
        inverse: Color,      // For dark backgrounds
    },
    
    // Interactive states
    states: StateColors {
        hover: Opacity(0.04),
        focus: Opacity(0.12),
        selected: Opacity(0.08),
        activated: Opacity(0.12),
        pressed: Opacity(0.16),
        dragged: Opacity(0.08),
        disabled: Opacity(0.38),
    },
}
```

## 2. Typography Token Analysis

### Typography Scale Comparison
```rust
pub struct ShylemTypography {
    // Font families
    families: FontFamilies {
        sans: "Inter, system-ui, -apple-system, sans-serif",
        serif: "Merriweather, Georgia, serif",
        mono: "JetBrains Mono, Consolas, monospace",
    },
    
    // Type scale (13 sizes)
    sizes: TypeScale {
        xxs: "10px",   // 0.625rem - Captions
        xs: "12px",    // 0.75rem - Small labels
        sm: "14px",    // 0.875rem - Body small
        base: "16px",  // 1rem - Body default
        md: "18px",    // 1.125rem - Body large
        lg: "20px",    // 1.25rem - H6
        xl: "24px",    // 1.5rem - H5
        xxl: "30px",   // 1.875rem - H4
        xxxl: "36px",  // 2.25rem - H3
        d1: "48px",    // 3rem - H2
        d2: "60px",    // 3.75rem - H1
        d3: "72px",    // 4.5rem - Display
        d4: "96px",    // 6rem - Hero
    },
    
    // Font weights
    weights: FontWeights {
        thin: 100,
        light: 300,
        regular: 400,
        medium: 500,
        semibold: 600,
        bold: 700,
        black: 900,
    },
    
    // Line heights
    line_heights: LineHeights {
        none: 1.0,
        tight: 1.25,
        snug: 1.375,
        normal: 1.5,
        relaxed: 1.625,
        loose: 2.0,
    },
    
    // Letter spacing
    letter_spacing: LetterSpacing {
        tighter: "-0.05em",
        tight: "-0.025em",
        normal: "0",
        wide: "0.025em",
        wider: "0.05em",
        widest: "0.1em",
    },
}
```

## 3. Spacing Token Analysis

### Unified Spacing Scale
```rust
pub struct ShylemSpacing {
    // Base unit: 4px
    scale: SpacingScale {
        px: "1px",     // Special case
        xxs: "2px",    // 0.5 units
        xs: "4px",     // 1 unit
        sm: "8px",     // 2 units
        md: "12px",    // 3 units
        base: "16px",  // 4 units
        lg: "20px",    // 5 units
        xl: "24px",    // 6 units
        xxl: "32px",   // 8 units
        xxxl: "40px",  // 10 units
        d1: "48px",    // 12 units
        d2: "64px",    // 16 units
        d3: "80px",    // 20 units
        d4: "96px",    // 24 units
        d5: "128px",   // 32 units
    },
    
    // Component-specific spacing
    components: ComponentSpacing {
        button_padding_x: "16px",
        button_padding_y: "8px",
        input_padding_x: "12px",
        input_padding_y: "8px",
        card_padding: "24px",
        modal_padding: "32px",
    },
}
```

## 4. Component Variant Matrices

### Button Variants
```rust
pub struct ButtonVariants {
    // Variants (appearance)
    variants: [
        "primary",    // Filled, brand color
        "secondary",  // Outlined
        "tertiary",   // Ghost/text
        "danger",     // Destructive action
        "success",    // Positive action
        "warning",    // Caution action
    ],
    
    // Sizes
    sizes: ButtonSizes {
        xs: { height: "24px", padding: "4px 8px", font_size: "12px" },
        sm: { height: "28px", padding: "6px 12px", font_size: "14px" },
        md: { height: "32px", padding: "8px 16px", font_size: "14px" },
        lg: { height: "40px", padding: "10px 20px", font_size: "16px" },
        xl: { height: "48px", padding: "12px 24px", font_size: "18px" },
    },
    
    // States
    states: [
        "default",
        "hover",
        "focus",
        "active",
        "disabled",
        "loading",
    ],
    
    // Shape variants
    shapes: [
        "rectangle",  // Default
        "rounded",    // Small radius
        "pill",       // Full radius
        "circle",     // Icon only
    ],
}
```

### Input Variants
```rust
pub struct InputVariants {
    // Types
    types: [
        "text",
        "password",
        "email",
        "number",
        "tel",
        "url",
        "search",
        "textarea",
        "select",
        "checkbox",
        "radio",
        "switch",
        "slider",
        "date",
        "time",
        "datetime",
        "file",
        "color",
    ],
    
    // Sizes
    sizes: InputSizes {
        sm: { height: "28px", padding: "4px 8px", font_size: "14px" },
        md: { height: "36px", padding: "6px 12px", font_size: "16px" },
        lg: { height: "44px", padding: "8px 16px", font_size: "18px" },
    },
    
    // States
    states: [
        "default",
        "hover", 
        "focus",
        "filled",
        "disabled",
        "readonly",
        "error",
        "success",
        "warning",
    ],
    
    // Variants
    variants: [
        "outlined",   // Default border
        "filled",     // Background fill
        "underlined", // Bottom border only
        "borderless", // No visible border
    ],
}
```

### Card Variants
```rust
pub struct CardVariants {
    // Elevation levels
    elevation: [
        "flat",     // 0dp, border only
        "raised",   // 2dp shadow
        "lifted",   // 4dp shadow
        "floating", // 8dp shadow
        "hovering", // 16dp shadow
    ],
    
    // Padding sizes
    padding: [
        "none",
        "sm",  // 16px
        "md",  // 24px
        "lg",  // 32px
        "xl",  // 40px
    ],
    
    // Border styles
    borders: [
        "none",
        "subtle",  // 1px, low contrast
        "default", // 1px, medium contrast
        "strong",  // 2px, high contrast
    ],
}
```

## 5. Shadow Token Analysis

### Unified Shadow System
```rust
pub struct ShylemShadows {
    // Elevation-based shadows (Material-inspired)
    elevation: ElevationShadows {
        0: "none",
        1: "0 1px 2px 0 rgba(0,0,0,0.05)",
        2: "0 1px 3px 0 rgba(0,0,0,0.1), 0 1px 2px 0 rgba(0,0,0,0.06)",
        3: "0 4px 6px -1px rgba(0,0,0,0.1), 0 2px 4px -1px rgba(0,0,0,0.06)",
        4: "0 10px 15px -3px rgba(0,0,0,0.1), 0 4px 6px -2px rgba(0,0,0,0.05)",
        5: "0 20px 25px -5px rgba(0,0,0,0.1), 0 10px 10px -5px rgba(0,0,0,0.04)",
        6: "0 25px 50px -12px rgba(0,0,0,0.25)",
    },
    
    // Colored shadows for emphasis
    colored: ColoredShadows {
        primary: "0 4px 14px 0 rgba(24,144,255,0.39)",
        success: "0 4px 14px 0 rgba(82,196,26,0.39)",
        warning: "0 4px 14px 0 rgba(250,173,20,0.39)",
        error: "0 4px 14px 0 rgba(245,34,45,0.39)",
    },
    
    // Inner shadows
    inner: InnerShadows {
        sm: "inset 0 1px 2px 0 rgba(0,0,0,0.05)",
        md: "inset 0 2px 4px 0 rgba(0,0,0,0.06)",
        lg: "inset 0 4px 6px 0 rgba(0,0,0,0.1)",
    },
}
```

## 6. Border Radius Tokens

```rust
pub struct ShylemBorderRadius {
    none: "0",
    sm: "2px",
    md: "4px",
    base: "6px",
    lg: "8px",
    xl: "12px",
    xxl: "16px",
    full: "9999px", // Pills, circles
    
    // Component-specific
    components: ComponentRadius {
        button: "6px",
        input: "4px",
        card: "8px",
        modal: "12px",
        tooltip: "4px",
        dropdown: "6px",
    },
}
```

## 7. Animation Tokens

```rust
pub struct ShylemAnimation {
    // Durations
    durations: AnimationDurations {
        instant: "0ms",
        fast: "100ms",
        normal: "200ms",
        moderate: "300ms",
        slow: "400ms",
        slower: "600ms",
        slowest: "1000ms",
    },
    
    // Easing functions
    easings: EasingFunctions {
        linear: "linear",
        ease_in: "cubic-bezier(0.4, 0, 1, 1)",
        ease_out: "cubic-bezier(0, 0, 0.2, 1)",
        ease_in_out: "cubic-bezier(0.4, 0, 0.2, 1)",
        
        // Material standard easing
        standard: "cubic-bezier(0.4, 0, 0.2, 1)",
        decelerate: "cubic-bezier(0, 0, 0.2, 1)",
        accelerate: "cubic-bezier(0.4, 0, 1, 1)",
        
        // Spring-like
        spring: "cubic-bezier(0.175, 0.885, 0.32, 1.275)",
        bounce: "cubic-bezier(0.68, -0.55, 0.265, 1.55)",
    },
    
    // Common transitions
    transitions: CommonTransitions {
        fade: "opacity 200ms ease-in-out",
        slide: "transform 300ms cubic-bezier(0.4, 0, 0.2, 1)",
        scale: "transform 200ms cubic-bezier(0.4, 0, 0.2, 1)",
        color: "color 150ms ease-in-out, background-color 150ms ease-in-out",
        all: "all 200ms cubic-bezier(0.4, 0, 0.2, 1)",
    },
}
```

## 8. Accessibility Defaults

### Button Accessibility
```rust
pub struct ButtonA11y {
    // Required attributes
    role: "button",
    tabindex: "0",
    
    // ARIA attributes
    aria_pressed: Option<bool>,      // For toggle buttons
    aria_disabled: Option<bool>,     // When disabled
    aria_expanded: Option<bool>,     // For dropdown triggers
    aria_haspopup: Option<bool>,     // For menu triggers
    aria_label: Option<String>,      // When no visible text
    aria_describedby: Option<String>, // For additional context
    
    // Keyboard support
    keyboard: KeyboardSupport {
        enter: "activate",
        space: "activate",
        escape: "cancel (if applicable)",
    },
    
    // Focus indicators
    focus_visible: FocusStyle {
        outline: "2px solid currentColor",
        outline_offset: "2px",
    },
}
```

### Input Accessibility
```rust
pub struct InputA11y {
    // Label association
    label: LabelRequirement::Required,
    label_position: "above or inline",
    
    // ARIA attributes
    aria_invalid: Option<bool>,       // For validation state
    aria_required: Option<bool>,      // For required fields
    aria_describedby: Option<String>, // For help text
    aria_errormessage: Option<String>, // For error messages
    
    // Error announcement
    error_live_region: "polite",
    
    // Keyboard support
    keyboard: KeyboardSupport {
        tab: "focus next",
        shift_tab: "focus previous",
        arrow_keys: "navigate (select, radio)",
        space: "toggle (checkbox)",
        enter: "submit (in forms)",
    },
}
```

### Navigation Accessibility
```rust
pub struct NavigationA11y {
    // Landmark roles
    nav_role: "navigation",
    aria_label: "Main navigation",
    
    // Current page indication
    aria_current: "page", // For active item
    
    // Keyboard navigation
    keyboard: KeyboardSupport {
        tab: "focus next item",
        arrow_keys: "navigate items",
        home: "focus first item",
        end: "focus last item",
        enter: "activate item",
    },
    
    // Mobile considerations
    mobile: MobileA11y {
        hamburger_aria_label: "Open navigation menu",
        hamburger_aria_expanded: bool,
        drawer_role: "dialog",
        trap_focus: true,
    },
}
```

### Form Accessibility
```rust
pub struct FormA11y {
    // Form structure
    role: "form",
    aria_labelledby: "form-title",
    
    // Field grouping
    fieldset: GroupingRequirement {
        radio_groups: Required,
        checkbox_groups: Recommended,
        related_fields: Recommended,
    },
    
    // Error handling
    error_summary: ErrorSummary {
        role: "alert",
        aria_live: "assertive",
        focus_on_submit: true,
        link_to_fields: true,
    },
    
    // Required field indication
    required_indication: RequiredIndication {
        visual: "* asterisk",
        aria_required: true,
        legend: "* indicates required field",
    },
    
    // Submit button
    submit_button: SubmitA11y {
        disabled_during_submit: true,
        aria_busy: true,
        loading_announcement: "Submitting form",
    },
}
```

## 9. Breakpoint System

```rust
pub struct ShylemBreakpoints {
    // Mobile-first breakpoints
    xs: "0px",      // Extra small (phones)
    sm: "640px",    // Small (large phones)
    md: "768px",    // Medium (tablets)
    lg: "1024px",   // Large (desktops)
    xl: "1280px",   // Extra large (large desktops)
    xxl: "1536px",  // 2X large (larger desktops)
    
    // Container max-widths
    containers: ContainerWidths {
        sm: "640px",
        md: "768px",
        lg: "1024px",
        xl: "1280px",
        xxl: "1536px",
        fluid: "100%",
    },
    
    // Grid breakpoints
    grid: GridBreakpoints {
        cols_xs: 4,
        cols_sm: 8,
        cols_md: 12,
        cols_lg: 12,
        cols_xl: 12,
    },
}
```

## 10. Proposed Unified Token System

```rust
// Complete Shylem token system
pub struct ShylemTokens {
    pub colors: ShylemColors,
    pub typography: ShylemTypography,
    pub spacing: ShylemSpacing,
    pub sizing: ShylemSizing,
    pub borders: ShylemBorders,
    pub shadows: ShylemShadows,
    pub animation: ShylemAnimation,
    pub breakpoints: ShylemBreakpoints,
    pub z_index: ShylemZIndex,
}

// Usage example
impl ShylemTokens {
    pub fn light_theme() -> Self {
        Self::default()
    }
    
    pub fn dark_theme() -> Self {
        let mut theme = Self::default();
        theme.colors = theme.colors.invert_for_dark_mode();
        theme.shadows = theme.shadows.adjust_for_dark_mode();
        theme
    }
    
    pub fn high_contrast() -> Self {
        let mut theme = Self::default();
        theme.colors = theme.colors.increase_contrast();
        theme.borders = theme.borders.make_stronger();
        theme
    }
}

// Component using tokens
pub fn styled_button(tokens: &ShylemTokens, variant: ButtonVariant) -> Style {
    Style {
        background: tokens.colors.primary.base,
        color: tokens.colors.text.inverse,
        padding: format!("{} {}", 
            tokens.spacing.md, 
            tokens.spacing.lg
        ),
        border_radius: tokens.borders.radius.md,
        font_size: tokens.typography.sizes.base,
        font_weight: tokens.typography.weights.medium,
        transition: tokens.animation.transitions.all,
        
        hover: Some(HoverStyle {
            background: tokens.colors.primary.dark,
            transform: "translateY(-1px)",
            box_shadow: tokens.shadows.elevation.2,
        }),
        
        focus: Some(FocusStyle {
            outline: format!("2px solid {}", tokens.colors.primary.base),
            outline_offset: "2px",
        }),
        
        disabled: Some(DisabledStyle {
            opacity: "0.5",
            cursor: "not-allowed",
        }),
    }
}
```

## 11. Platform-Specific Adaptations

```rust
pub trait PlatformTokenAdapter {
    fn adapt_for_platform(&self, platform: Platform) -> Self;
}

impl PlatformTokenAdapter for ShylemTokens {
    fn adapt_for_platform(&self, platform: Platform) -> Self {
        match platform {
            Platform::Ios => self.adapt_for_ios(),
            Platform::Android => self.adapt_for_material(),
            Platform::Windows => self.adapt_for_fluent(),
            Platform::Mac => self.adapt_for_aqua(),
            Platform::Web => self.clone(), // Default is web
        }
    }
}

impl ShylemTokens {
    fn adapt_for_ios(&self) -> Self {
        let mut tokens = self.clone();
        // iOS Human Interface Guidelines
        tokens.typography.families.sans = "-apple-system, SF Pro Display";
        tokens.colors.primary = Color::from("#007AFF"); // iOS blue
        tokens.animation.easings.standard = "cubic-bezier(0.25, 0.46, 0.45, 0.94)";
        tokens
    }
    
    fn adapt_for_material(&self) -> Self {
        let mut tokens = self.clone();
        // Material Design
        tokens.typography.families.sans = "Roboto, sans-serif";
        tokens.shadows = MaterialElevationShadows::default();
        tokens.animation.durations = MaterialDurations::default();
        tokens
    }
}
```

## Conclusion

This comprehensive analysis of major design systems provides Shylem with:

1. **Unified token system** that combines the best of all systems
2. **Component variant matrices** for consistent implementation
3. **Accessibility defaults** baked into every component
4. **Platform adaptations** for native feel on each platform
5. **Dark mode support** with intelligent color adjustments

The proposed token system is:
- **Comprehensive**: Covers all aspects of visual design
- **Flexible**: Easily extended and customized
- **Type-safe**: Leverages Rust's type system
- **Platform-aware**: Adapts to platform conventions
- **Accessible**: WCAG 2.1 AA compliant by default

This forms the foundation for Shylem's theming system, ensuring consistency, accessibility, and platform-native feel across all components.