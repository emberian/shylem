# Shylem Theming & Styling System

## Overview

Shylem's theming system provides a comprehensive, type-safe approach to styling that works across platforms while maintaining consistency and allowing customization.

## Design Token System

### Core Token Structure

```rust
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DesignTokens {
    pub colors: ColorTokens,
    pub typography: TypographyTokens,
    pub spacing: SpacingTokens,
    pub sizing: SizingTokens,
    pub borders: BorderTokens,
    pub shadows: ShadowTokens,
    pub animation: AnimationTokens,
    pub breakpoints: BreakpointTokens,
}

#[derive(Clone, Debug)]
pub struct ColorTokens {
    // Semantic colors
    pub primary: ColorScale,
    pub secondary: ColorScale,
    pub neutral: ColorScale,
    pub success: ColorScale,
    pub warning: ColorScale,
    pub error: ColorScale,
    pub info: ColorScale,
    
    // Surface colors
    pub background: Color,
    pub surface: Color,
    pub overlay: Color,
    
    // Text colors
    pub text: TextColorScale,
    
    // Special colors
    pub focus: Color,
    pub divider: Color,
    pub disabled: Color,
}

#[derive(Clone, Debug)]
pub struct ColorScale {
    pub lightest: Color,  // 50
    pub lighter: Color,   // 100
    pub light: Color,     // 200
    pub base_light: Color,// 300
    pub base: Color,      // 400 (main)
    pub base_dark: Color, // 500
    pub dark: Color,      // 600
    pub darker: Color,    // 700
    pub darkest: Color,   // 800
    pub contrast: Color,  // 900
}

#[derive(Clone, Debug)]
pub struct TypographyTokens {
    // Font families
    pub font_family: FontFamily,
    
    // Font sizes
    pub sizes: FontSizeScale,
    
    // Font weights
    pub weights: FontWeightScale,
    
    // Line heights
    pub line_heights: LineHeightScale,
    
    // Letter spacing
    pub letter_spacing: LetterSpacingScale,
}

#[derive(Clone, Debug)]
pub struct SpacingTokens {
    pub xxs: Length,  // 2px
    pub xs: Length,   // 4px
    pub sm: Length,   // 8px
    pub md: Length,   // 16px
    pub lg: Length,   // 24px
    pub xl: Length,   // 32px
    pub xxl: Length,  // 48px
    pub xxxl: Length, // 64px
}
```

### Theme Definition

```rust
#[derive(Clone)]
pub struct Theme {
    pub name: String,
    pub mode: ThemeMode,
    pub tokens: DesignTokens,
    pub components: ComponentThemes,
    pub custom: HashMap<String, Value>,
}

#[derive(Clone, Copy, Debug)]
pub enum ThemeMode {
    Light,
    Dark,
    Auto,
    HighContrast,
}

impl Theme {
    pub fn default_light() -> Self {
        Self {
            name: "Light".to_string(),
            mode: ThemeMode::Light,
            tokens: DesignTokens::light_defaults(),
            components: ComponentThemes::default(),
            custom: HashMap::new(),
        }
    }
    
    pub fn default_dark() -> Self {
        Self {
            name: "Dark".to_string(),
            mode: ThemeMode::Dark,
            tokens: DesignTokens::dark_defaults(),
            components: ComponentThemes::default(),
            custom: HashMap::new(),
        }
    }
    
    // Theme composition
    pub fn extend(mut self, overrides: PartialTheme) -> Self {
        self.tokens.merge(overrides.tokens);
        self.components.merge(overrides.components);
        self
    }
}
```

## Styling API

### Style Objects

```rust
#[derive(Clone, Debug, Default)]
pub struct Style {
    // Layout
    pub display: Option<Display>,
    pub position: Option<Position>,
    pub flex: Option<FlexStyle>,
    pub grid: Option<GridStyle>,
    
    // Box model
    pub width: Option<Size>,
    pub height: Option<Size>,
    pub margin: Option<Edges>,
    pub padding: Option<Edges>,
    
    // Visual
    pub background: Option<Background>,
    pub border: Option<Border>,
    pub shadow: Option<Shadow>,
    pub opacity: Option<f32>,
    
    // Typography
    pub font: Option<Font>,
    pub text: Option<TextStyle>,
    
    // Transform & Animation
    pub transform: Option<Transform>,
    pub transition: Option<Transition>,
    pub animation: Option<Animation>,
    
    // Interaction
    pub cursor: Option<Cursor>,
    pub user_select: Option<UserSelect>,
    pub pointer_events: Option<PointerEvents>,
}

impl Style {
    // Builder methods
    pub fn bg(mut self, color: impl Into<Color>) -> Self {
        self.background = Some(Background::Color(color.into()));
        self
    }
    
    pub fn p(mut self, spacing: impl Into<Length>) -> Self {
        let spacing = spacing.into();
        self.padding = Some(Edges::all(spacing));
        self
    }
    
    pub fn m(mut self, spacing: impl Into<Length>) -> Self {
        let spacing = spacing.into();
        self.margin = Some(Edges::all(spacing));
        self
    }
    
    pub fn rounded(mut self, radius: impl Into<Length>) -> Self {
        self.border = Some(Border {
            radius: Some(radius.into()),
            ..self.border.unwrap_or_default()
        });
        self
    }
}
```

### Styled Components

```rust
// CSS-in-Rust approach
pub fn styled<V: View>(view: V) -> StyledBuilder<V> {
    StyledBuilder::new(view)
}

pub struct StyledBuilder<V: View> {
    view: V,
    base_style: Style,
    hover_style: Option<Style>,
    active_style: Option<Style>,
    focus_style: Option<Style>,
    disabled_style: Option<Style>,
    responsive_styles: HashMap<Breakpoint, Style>,
}

impl<V: View> StyledBuilder<V> {
    pub fn style(mut self, style: Style) -> Self {
        self.base_style = style;
        self
    }
    
    pub fn hover(mut self, style: Style) -> Self {
        self.hover_style = Some(style);
        self
    }
    
    pub fn responsive(mut self, breakpoint: Breakpoint, style: Style) -> Self {
        self.responsive_styles.insert(breakpoint, style);
        self
    }
    
    pub fn build(self) -> StyledView<V> {
        StyledView {
            view: self.view,
            styles: ComputedStyles::from_builder(self),
        }
    }
}

// Usage example
let button = styled(Button::new("Click me"))
    .style(Style::default()
        .bg(theme.colors.primary.base)
        .text_color(Color::WHITE)
        .p(theme.spacing.md)
        .rounded(theme.borders.radius.md))
    .hover(Style::default()
        .bg(theme.colors.primary.dark))
    .responsive(Breakpoint::Mobile, Style::default()
        .p(theme.spacing.sm))
    .build();
```

### Tailwind-like Utility Classes

```rust
// Utility class system
pub struct Classes(Vec<String>);

impl Classes {
    pub fn new() -> Self {
        Self(Vec::new())
    }
    
    pub fn add(mut self, class: impl Into<String>) -> Self {
        self.0.push(class.into());
        self
    }
    
    pub fn add_if(mut self, condition: bool, class: impl Into<String>) -> Self {
        if condition {
            self.0.push(class.into());
        }
        self
    }
}

// Macro for easier class composition
macro_rules! classes {
    ($($class:expr),* $(,)?) => {{
        Classes::new()
            $(.add($class))*
    }};
}

// Usage
view! {
    <div class=classes![
        "flex",
        "items-center",
        "p-4",
        "bg-primary-500",
        "hover:bg-primary-600",
        is_active.then_some("border-2"),
        is_disabled.then_some("opacity-50"),
    ]>
        {content}
    </div>
}
```

### Theme Provider

```rust
#[component]
pub fn ThemeProvider(
    theme: Theme,
    children: Children,
) -> impl View {
    provide_context(theme.clone());
    
    // Apply global styles
    create_effect(move |_| {
        apply_global_styles(&theme);
    });
    
    view! {
        <div class="theme-provider" data-theme=theme.name>
            {children()}
        </div>
    }
}

// Using theme in components
#[component]
pub fn ThemedButton(label: String) -> impl View {
    let theme = use_theme();
    
    view! {
        <button style=Style::default()
            .bg(theme.colors.primary.base)
            .text_color(theme.colors.primary.contrast)
            .p(theme.spacing.md)
            .rounded(theme.borders.radius.sm)
        >
            {label}
        </button>
    }
}
```

## Component-Specific Theming

### Component Theme Configuration

```rust
#[derive(Clone)]
pub struct ComponentThemes {
    pub button: ButtonTheme,
    pub input: InputTheme,
    pub card: CardTheme,
    pub modal: ModalTheme,
    pub table: TableTheme,
    // ... more components
}

#[derive(Clone)]
pub struct ButtonTheme {
    pub variants: HashMap<ButtonVariant, ButtonVariantStyle>,
    pub sizes: HashMap<ButtonSize, ButtonSizeStyle>,
    pub default_variant: ButtonVariant,
    pub default_size: ButtonSize,
}

#[derive(Clone)]
pub struct ButtonVariantStyle {
    pub background: Color,
    pub text: Color,
    pub border: Option<Border>,
    pub hover: ButtonHoverStyle,
    pub active: ButtonActiveStyle,
    pub disabled: ButtonDisabledStyle,
}

// Usage in component
impl Button {
    fn themed_style(&self, theme: &Theme) -> Style {
        let variant_style = &theme.components.button.variants[&self.variant];
        let size_style = &theme.components.button.sizes[&self.size];
        
        Style::default()
            .bg(variant_style.background)
            .text_color(variant_style.text)
            .padding(size_style.padding)
            .font_size(size_style.font_size)
    }
}
```

## Responsive Design

### Breakpoint System

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Breakpoint {
    Mobile,     // < 640px
    Tablet,     // 640px - 1024px
    Desktop,    // 1024px - 1440px
    Wide,       // > 1440px
}

impl Breakpoint {
    pub fn from_width(width: f32) -> Self {
        match width {
            w if w < 640.0 => Self::Mobile,
            w if w < 1024.0 => Self::Tablet,
            w if w < 1440.0 => Self::Desktop,
            _ => Self::Wide,
        }
    }
}

// Responsive utilities
pub fn use_breakpoint() -> Signal<Breakpoint> {
    let (breakpoint, set_breakpoint) = create_signal(
        Breakpoint::from_width(window().inner_width())
    );
    
    create_effect(move |_| {
        let handle = window().on_resize(move |_| {
            set_breakpoint(Breakpoint::from_width(window().inner_width()));
        });
        
        on_cleanup(move || handle.remove());
    });
    
    breakpoint
}

// Responsive component
#[component]
pub fn ResponsiveGrid(children: Children) -> impl View {
    let breakpoint = use_breakpoint();
    
    view! {
        <div class=move || match breakpoint.get() {
            Breakpoint::Mobile => "grid-cols-1",
            Breakpoint::Tablet => "grid-cols-2",
            Breakpoint::Desktop => "grid-cols-3",
            Breakpoint::Wide => "grid-cols-4",
        }>
            {children()}
        </div>
    }
}
```

## Animation System

### Animation Tokens

```rust
#[derive(Clone, Debug)]
pub struct AnimationTokens {
    pub durations: DurationScale,
    pub easings: EasingFunctions,
    pub keyframes: HashMap<String, Keyframes>,
}

#[derive(Clone, Debug)]
pub struct DurationScale {
    pub instant: Duration,    // 0ms
    pub fast: Duration,       // 150ms
    pub normal: Duration,     // 300ms
    pub slow: Duration,       // 500ms
    pub slower: Duration,     // 700ms
}

#[derive(Clone, Debug)]
pub struct EasingFunctions {
    pub linear: Easing,
    pub ease_in: Easing,
    pub ease_out: Easing,
    pub ease_in_out: Easing,
    pub spring: Easing,
    pub bounce: Easing,
}

// Animation builder
pub struct AnimationBuilder {
    keyframes: Vec<Keyframe>,
    duration: Duration,
    easing: Easing,
    delay: Option<Duration>,
    iterations: AnimationIterations,
}

impl AnimationBuilder {
    pub fn from(style: Style) -> Self { /* ... */ }
    pub fn to(mut self, style: Style) -> Self { /* ... */ }
    pub fn duration(mut self, duration: Duration) -> Self { /* ... */ }
    pub fn easing(mut self, easing: Easing) -> Self { /* ... */ }
}
```

## Platform-Specific Styling

### Platform Adaptations

```rust
pub trait PlatformStyle {
    fn to_native(&self) -> NativeStyle;
    fn to_web(&self) -> WebStyle;
    fn to_mobile(&self) -> MobileStyle;
}

impl PlatformStyle for Style {
    fn to_native(&self) -> NativeStyle {
        // Convert to platform-native style format
        NativeStyle {
            background: self.background.map(|bg| bg.to_native_paint()),
            layout: self.to_native_layout(),
            // ...
        }
    }
    
    fn to_web(&self) -> WebStyle {
        // Convert to CSS properties
        WebStyle {
            css: self.to_css_string(),
            inline_styles: self.to_inline_styles(),
        }
    }
}

// Platform-aware theming
#[component]
pub fn PlatformThemedApp(children: Children) -> impl View {
    let platform = use_platform();
    let theme = match platform {
        Platform::Ios => Theme::ios_default(),
        Platform::Android => Theme::material_default(),
        Platform::Windows => Theme::fluent_default(),
        Platform::Mac => Theme::aqua_default(),
        Platform::Web => Theme::web_default(),
    };
    
    view! {
        <ThemeProvider theme=theme>
            {children()}
        </ThemeProvider>
    }
}
```

## CSS Generation

### Static CSS Generation

```rust
pub fn generate_css(theme: &Theme) -> String {
    let mut css = String::new();
    
    // Generate CSS variables
    css.push_str(":root {\n");
    css.push_str(&theme.tokens.to_css_variables());
    css.push_str("}\n\n");
    
    // Generate utility classes
    css.push_str(&generate_utility_classes(&theme.tokens));
    
    // Generate component styles
    css.push_str(&generate_component_styles(&theme.components));
    
    css
}

// Example output
/*
:root {
    --color-primary-base: #3b82f6;
    --color-primary-dark: #2563eb;
    --spacing-sm: 8px;
    --spacing-md: 16px;
    --font-size-base: 16px;
    --border-radius-sm: 4px;
}

.bg-primary { background-color: var(--color-primary-base); }
.p-sm { padding: var(--spacing-sm); }
.rounded-sm { border-radius: var(--border-radius-sm); }
*/
```

## Theme Customization

### Creating Custom Themes

```rust
// Define custom theme
let custom_theme = Theme::default_light()
    .extend(PartialTheme {
        tokens: Some(PartialTokens {
            colors: Some(PartialColors {
                primary: Some(ColorScale::from_base("#8b5cf6")),
                ..Default::default()
            }),
            typography: Some(PartialTypography {
                font_family: Some(FontFamily::Custom("Inter".to_string())),
                ..Default::default()
            }),
            ..Default::default()
        }),
        ..Default::default()
    });

// Brand-specific theme
pub fn create_brand_theme() -> Theme {
    ThemeBuilder::new()
        .name("MyBrand")
        .mode(ThemeMode::Light)
        .primary_color("#FF6B6B")
        .secondary_color("#4ECDC4")
        .font_family("Helvetica Neue")
        .spacing_unit(8)
        .border_radius_base(8)
        .with_shadows(ShadowPreset::Material)
        .build()
}

// Component variant extension
custom_theme.components.button.variants.insert(
    ButtonVariant::Custom("gradient"),
    ButtonVariantStyle {
        background: Background::Gradient(/* ... */),
        // ...
    }
);
```

## Dark Mode Support

### Automatic Dark Mode

```rust
#[component]
pub fn AutoTheme(children: Children) -> impl View {
    let prefers_dark = use_media_query("(prefers-color-scheme: dark)");
    let theme = create_memo(move |_| {
        if prefers_dark.get() {
            Theme::default_dark()
        } else {
            Theme::default_light()
        }
    });
    
    view! {
        <ThemeProvider theme=theme.get()>
            {children()}
        </ThemeProvider>
    }
}

// Color scheme adaptation
impl ColorScale {
    pub fn adapt_for_dark_mode(&self) -> Self {
        // Intelligently adjust colors for dark mode
        Self {
            lightest: self.darkest.lighten(0.1),
            lighter: self.darker.lighten(0.2),
            // ... reverse/adjust the scale
        }
    }
}
```