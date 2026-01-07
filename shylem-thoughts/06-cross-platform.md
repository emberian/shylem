# Shylem Cross-Platform Architecture

## Platform Abstraction Layer

### Core Platform Trait

```rust
pub trait Platform: 'static {
    type View: PlatformView;
    type Event: PlatformEvent;
    type Window: PlatformWindow;
    type Context: PlatformContext;
    type Renderer: PlatformRenderer;
    
    fn create_window(&self, config: WindowConfig) -> Self::Window;
    fn create_renderer(&self, window: &Self::Window) -> Self::Renderer;
    fn run_event_loop(self, app: impl App<Self>);
    
    // Platform capabilities
    fn capabilities(&self) -> PlatformCapabilities;
    fn system_info(&self) -> SystemInfo;
}

pub struct PlatformCapabilities {
    pub has_touch: bool,
    pub has_keyboard: bool,
    pub has_mouse: bool,
    pub has_stylus: bool,
    pub has_gamepad: bool,
    pub has_accelerometer: bool,
    pub has_gyroscope: bool,
    pub has_camera: bool,
    pub has_microphone: bool,
    pub has_geolocation: bool,
    pub has_notifications: bool,
    pub has_clipboard: bool,
    pub has_share: bool,
    pub has_file_system: bool,
    pub has_webgl: bool,
    pub has_webgpu: bool,
}
```

### Platform Implementations

#### Native Platform (Desktop)

```rust
pub struct NativePlatform {
    runtime: XilemRuntime,
    window_manager: WindowManager,
}

impl Platform for NativePlatform {
    type View = XilemView;
    type Event = MasonryEvent;
    type Window = MasonryWindow;
    type Context = XilemContext;
    type Renderer = MasonryRenderer;
    
    fn create_window(&self, config: WindowConfig) -> Self::Window {
        masonry::WindowBuilder::new()
            .title(config.title)
            .size(config.size)
            .position(config.position)
            .resizable(config.resizable)
            .decorations(config.decorations)
            .transparent(config.transparent)
            .build()
    }
    
    fn run_event_loop(self, app: impl App<Self>) {
        xilem::event_loop::run(move |cx| {
            app.update(cx);
        });
    }
    
    fn capabilities(&self) -> PlatformCapabilities {
        PlatformCapabilities {
            has_touch: false,  // Unless touchscreen detected
            has_keyboard: true,
            has_mouse: true,
            has_stylus: self.detect_stylus(),
            has_gamepad: true,
            has_accelerometer: false,
            has_gyroscope: false,
            has_camera: true,
            has_microphone: true,
            has_geolocation: false,
            has_notifications: true,
            has_clipboard: true,
            has_share: false,  // OS-specific
            has_file_system: true,
            has_webgl: false,
            has_webgpu: true,
        }
    }
}
```

#### Web Platform

```rust
pub struct WebPlatform {
    document: web_sys::Document,
    window: web_sys::Window,
    root_element: web_sys::Element,
}

impl Platform for WebPlatform {
    type View = DomElement;
    type Event = web_sys::Event;
    type Window = web_sys::Window;
    type Context = WebContext;
    type Renderer = WebRenderer;
    
    fn create_window(&self, config: WindowConfig) -> Self::Window {
        // In web, window is the browser window
        self.window.clone()
    }
    
    fn run_event_loop(self, app: impl App<Self>) {
        // Set up RAF loop for web
        let app = Rc::new(RefCell::new(app));
        let closure = Closure::wrap(Box::new(move || {
            app.borrow_mut().update();
            request_animation_frame();
        }) as Box<dyn FnMut()>);
        
        request_animation_frame();
    }
    
    fn capabilities(&self) -> PlatformCapabilities {
        PlatformCapabilities {
            has_touch: self.detect_touch_support(),
            has_keyboard: true,
            has_mouse: !self.is_mobile(),
            has_stylus: false,
            has_gamepad: true,
            has_accelerometer: self.has_device_motion(),
            has_gyroscope: self.has_device_orientation(),
            has_camera: self.has_media_devices(),
            has_microphone: self.has_media_devices(),
            has_geolocation: self.has_geolocation_api(),
            has_notifications: self.has_notification_api(),
            has_clipboard: self.has_clipboard_api(),
            has_share: self.has_share_api(),
            has_file_system: self.has_file_api(),
            has_webgl: self.has_webgl_context(),
            has_webgpu: self.has_webgpu_support(),
        }
    }
}
```

#### Mobile Platforms

```rust
pub struct IosPlatform {
    ui_kit: UIKitRuntime,
    metal_renderer: MetalRenderer,
}

pub struct AndroidPlatform {
    activity: AndroidActivity,
    surface: Surface,
}

impl Platform for IosPlatform {
    type View = UIView;
    type Event = UIEvent;
    type Window = UIWindow;
    type Context = UIContext;
    type Renderer = MetalRenderer;
    
    fn capabilities(&self) -> PlatformCapabilities {
        PlatformCapabilities {
            has_touch: true,
            has_keyboard: true,  // Virtual keyboard
            has_mouse: false,
            has_stylus: self.detect_apple_pencil(),
            has_gamepad: self.detect_mfi_controller(),
            has_accelerometer: true,
            has_gyroscope: true,
            has_camera: true,
            has_microphone: true,
            has_geolocation: true,
            has_notifications: true,
            has_clipboard: true,
            has_share: true,
            has_file_system: true,  // Sandboxed
            has_webgl: false,
            has_webgpu: false,
        }
    }
}
```

## Unified Component API

### Platform-Agnostic Components

```rust
pub trait UniversalComponent {
    fn render(&self, platform: &dyn Platform) -> Box<dyn Any>;
}

pub struct Button {
    label: String,
    on_click: Callback<()>,
    style: ButtonStyle,
}

impl UniversalComponent for Button {
    fn render(&self, platform: &dyn Platform) -> Box<dyn Any> {
        match platform.type_id() {
            p if p == TypeId::of::<NativePlatform>() => {
                Box::new(self.render_native())
            }
            p if p == TypeId::of::<WebPlatform>() => {
                Box::new(self.render_web())
            }
            p if p == TypeId::of::<IosPlatform>() => {
                Box::new(self.render_ios())
            }
            p if p == TypeId::of::<AndroidPlatform>() => {
                Box::new(self.render_android())
            }
            _ => panic!("Unsupported platform"),
        }
    }
}

impl Button {
    fn render_native(&self) -> xilem::Button {
        xilem::button(self.label.clone())
            .on_click(self.on_click.clone())
            .style(self.style.to_native())
    }
    
    fn render_web(&self) -> web_sys::Element {
        let button = document().create_element("button").unwrap();
        button.set_text_content(Some(&self.label));
        button.set_class_name(&self.style.to_css_class());
        
        let callback = self.on_click.clone();
        button.add_event_listener_with_callback(
            "click",
            &Closure::wrap(Box::new(move |_| callback.call()) as Box<dyn Fn(_)>)
                .into_js_value()
                .into(),
        );
        
        button
    }
    
    fn render_ios(&self) -> UIButton {
        let button = UIButton::new();
        button.set_title(&self.label);
        button.add_target_action(self.on_click.as_selector());
        button.apply_style(&self.style.to_ios());
        button
    }
    
    fn render_android(&self) -> AndroidButton {
        let button = AndroidButton::new();
        button.set_text(&self.label);
        button.set_on_click_listener(self.on_click.to_android());
        button.apply_style(&self.style.to_material());
        button
    }
}
```

### Adaptive Components

```rust
#[component]
pub fn AdaptiveNavigation(
    items: Vec<NavItem>,
    current: Signal<NavItem>,
) -> impl View {
    let platform = use_platform();
    let device = use_device_info();
    
    match (platform.kind(), device.form_factor()) {
        (PlatformKind::Ios, FormFactor::Phone) => {
            // iOS tab bar
            view! {
                <IosTabBar items=items current=current />
            }
        }
        (PlatformKind::Ios, FormFactor::Tablet) => {
            // iOS sidebar
            view! {
                <IosSidebar items=items current=current />
            }
        }
        (PlatformKind::Android, _) => {
            // Material bottom navigation
            view! {
                <MaterialBottomNav items=items current=current />
            }
        }
        (PlatformKind::Web, FormFactor::Desktop) => {
            // Web navbar
            view! {
                <WebNavbar items=items current=current />
            }
        }
        (PlatformKind::Web, FormFactor::Phone) => {
            // Mobile web hamburger menu
            view! {
                <MobileWebNav items=items current=current />
            }
        }
        (PlatformKind::Desktop, _) => {
            // Desktop sidebar or menu bar
            view! {
                <DesktopSidebar items=items current=current />
            }
        }
    }
}

// Platform-specific styling
#[component]
pub fn AdaptiveCard(
    title: String,
    children: Children,
) -> impl View {
    let platform = use_platform();
    
    let style = match platform.kind() {
        PlatformKind::Ios => CardStyle::ios_default(),
        PlatformKind::Android => CardStyle::material_default(),
        PlatformKind::Windows => CardStyle::fluent_default(),
        PlatformKind::Mac => CardStyle::aqua_default(),
        PlatformKind::Web => CardStyle::web_default(),
        _ => CardStyle::default(),
    };
    
    view! {
        <div class="card" style=style>
            <h3 class="card-title">{title}</h3>
            <div class="card-content">
                {children()}
            </div>
        </div>
    }
}
```

## Platform Services

### Service Abstraction

```rust
pub trait PlatformService {
    type Error: std::error::Error;
}

// File System Service
pub trait FileSystemService: PlatformService {
    async fn read_file(&self, path: &Path) -> Result<Vec<u8>, Self::Error>;
    async fn write_file(&self, path: &Path, data: &[u8]) -> Result<(), Self::Error>;
    async fn list_directory(&self, path: &Path) -> Result<Vec<PathBuf>, Self::Error>;
    async fn create_directory(&self, path: &Path) -> Result<(), Self::Error>;
    async fn delete(&self, path: &Path) -> Result<(), Self::Error>;
    async fn file_picker(&self, options: FilePickerOptions) -> Result<Vec<PathBuf>, Self::Error>;
}

// Network Service
pub trait NetworkService: PlatformService {
    async fn fetch(&self, request: Request) -> Result<Response, Self::Error>;
    async fn websocket(&self, url: &str) -> Result<WebSocket, Self::Error>;
    async fn server_events(&self, url: &str) -> Result<EventSource, Self::Error>;
}

// Notification Service
pub trait NotificationService: PlatformService {
    async fn request_permission(&self) -> Result<Permission, Self::Error>;
    async fn show(&self, notification: Notification) -> Result<(), Self::Error>;
    async fn schedule(&self, notification: Notification, when: DateTime) -> Result<NotificationId, Self::Error>;
    async fn cancel(&self, id: NotificationId) -> Result<(), Self::Error>;
}

// Storage Service
pub trait StorageService: PlatformService {
    async fn get(&self, key: &str) -> Result<Option<String>, Self::Error>;
    async fn set(&self, key: &str, value: &str) -> Result<(), Self::Error>;
    async fn remove(&self, key: &str) -> Result<(), Self::Error>;
    async fn clear(&self) -> Result<(), Self::Error>;
    async fn keys(&self) -> Result<Vec<String>, Self::Error>;
}

// Camera Service
pub trait CameraService: PlatformService {
    async fn request_permission(&self) -> Result<Permission, Self::Error>;
    async fn capture_photo(&self, options: PhotoOptions) -> Result<Photo, Self::Error>;
    async fn capture_video(&self, options: VideoOptions) -> Result<Video, Self::Error>;
    async fn start_preview(&self) -> Result<CameraStream, Self::Error>;
}
```

### Platform-Specific Implementations

```rust
// Native file system
struct NativeFileSystem;

impl FileSystemService for NativeFileSystem {
    type Error = std::io::Error;
    
    async fn read_file(&self, path: &Path) -> Result<Vec<u8>, Self::Error> {
        tokio::fs::read(path).await
    }
    
    async fn file_picker(&self, options: FilePickerOptions) -> Result<Vec<PathBuf>, Self::Error> {
        // Use native file dialog
        let dialog = rfd::FileDialog::new();
        
        if let Some(filters) = options.filters {
            dialog.add_filters(&filters);
        }
        
        Ok(dialog.pick_files().unwrap_or_default())
    }
}

// Web file system
struct WebFileSystem;

impl FileSystemService for WebFileSystem {
    type Error = JsValue;
    
    async fn read_file(&self, path: &Path) -> Result<Vec<u8>, Self::Error> {
        // Use File API
        let file = web_sys::File::new(path.to_str().unwrap())?;
        let array_buffer = JsFuture::from(file.array_buffer()).await?;
        let uint8_array = js_sys::Uint8Array::new(&array_buffer);
        Ok(uint8_array.to_vec())
    }
    
    async fn file_picker(&self, options: FilePickerOptions) -> Result<Vec<PathBuf>, Self::Error> {
        // Create file input element
        let input = document().create_element("input")?;
        input.set_attribute("type", "file")?;
        
        if options.multiple {
            input.set_attribute("multiple", "true")?;
        }
        
        if let Some(accept) = options.accept {
            input.set_attribute("accept", &accept)?;
        }
        
        // Trigger click and wait for change event
        input.click();
        
        // Return selected files
        // ...
    }
}
```

## Build Configuration

### Platform-Specific Features

```toml
[features]
default = ["native"]
native = ["xilem", "masonry", "rfd", "tokio"]
web = ["web-sys", "wasm-bindgen", "js-sys", "wasm-bindgen-futures"]
ios = ["objc", "metal", "core-foundation"]
android = ["jni", "ndk", "android-activity"]

[target.'cfg(target_arch = "wasm32")'.dependencies]
web-sys = { version = "0.3", features = [
    "Document", "Element", "Window", "Event",
    "HtmlElement", "HtmlButtonElement"
]}
wasm-bindgen = "0.2"
js-sys = "0.3"

[target.'cfg(not(target_arch = "wasm32"))'.dependencies]
xilem = { path = "../xilem" }
masonry = { path = "../masonry" }
tokio = { version = "1.0", features = ["full"] }
```

### Conditional Compilation

```rust
#[cfg(target_arch = "wasm32")]
pub use web_platform::*;

#[cfg(all(not(target_arch = "wasm32"), target_os = "ios"))]
pub use ios_platform::*;

#[cfg(all(not(target_arch = "wasm32"), target_os = "android"))]
pub use android_platform::*;

#[cfg(all(
    not(target_arch = "wasm32"),
    not(target_os = "ios"),
    not(target_os = "android")
))]
pub use native_platform::*;

// Platform-specific modules
#[cfg(feature = "native")]
mod native_platform;

#[cfg(feature = "web")]
mod web_platform;

#[cfg(feature = "ios")]
mod ios_platform;

#[cfg(feature = "android")]
mod android_platform;
```

## Performance Optimization

### Platform-Specific Rendering

```rust
pub trait RenderOptimization {
    fn should_use_gpu(&self) -> bool;
    fn should_cache_layers(&self) -> bool;
    fn should_use_virtual_scrolling(&self) -> bool;
    fn max_texture_size(&self) -> usize;
    fn preferred_frame_rate(&self) -> u32;
}

impl RenderOptimization for NativePlatform {
    fn should_use_gpu(&self) -> bool {
        // Check GPU availability
        true
    }
    
    fn should_cache_layers(&self) -> bool {
        true
    }
    
    fn should_use_virtual_scrolling(&self) -> bool {
        true
    }
    
    fn max_texture_size(&self) -> usize {
        8192 // Typical desktop GPU limit
    }
    
    fn preferred_frame_rate(&self) -> u32 {
        match self.detect_display_refresh_rate() {
            Some(rate) => rate,
            None => 60,
        }
    }
}

impl RenderOptimization for WebPlatform {
    fn should_use_gpu(&self) -> bool {
        // Check WebGL/WebGPU support
        self.has_webgl_context() || self.has_webgpu_support()
    }
    
    fn should_cache_layers(&self) -> bool {
        // Use CSS will-change
        true
    }
    
    fn should_use_virtual_scrolling(&self) -> bool {
        // Check viewport size and device memory
        self.device_memory() < 4 || self.is_mobile()
    }
    
    fn max_texture_size(&self) -> usize {
        if self.is_mobile() {
            2048 // Mobile GPU limit
        } else {
            4096 // Desktop browser limit
        }
    }
    
    fn preferred_frame_rate(&self) -> u32 {
        60 // Browser standard
    }
}
```

## Testing Across Platforms

### Platform Test Harness

```rust
#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_button_all_platforms() {
        let button = Button::new("Test");
        
        // Test native rendering
        #[cfg(feature = "native")]
        {
            let native = NativePlatform::new();
            let native_view = button.render(&native);
            assert!(native_view.is::<xilem::Button>());
        }
        
        // Test web rendering
        #[cfg(feature = "web")]
        {
            let web = WebPlatform::new();
            let web_view = button.render(&web);
            assert!(web_view.is::<web_sys::Element>());
        }
        
        // Test iOS rendering
        #[cfg(feature = "ios")]
        {
            let ios = IosPlatform::new();
            let ios_view = button.render(&ios);
            assert!(ios_view.is::<UIButton>());
        }
    }
    
    #[test]
    fn test_platform_capabilities() {
        let platforms = vec![
            Box::new(NativePlatform::new()) as Box<dyn Platform>,
            Box::new(WebPlatform::new()) as Box<dyn Platform>,
        ];
        
        for platform in platforms {
            let caps = platform.capabilities();
            
            // All platforms should have basic input
            assert!(caps.has_keyboard || caps.has_touch);
            
            // Verify mutually exclusive capabilities
            if caps.has_webgl {
                assert!(!caps.has_webgpu);
            }
        }
    }
}
```