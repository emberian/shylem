// Navigation components for the app

use crate::state::{AppState, Screen};
use crate::components::{AppColor, AppComponents, ComponentOutput, Components};

/// Create a responsive navigation sidebar for desktop/tablet
pub fn navigation_sidebar(state: &mut AppState) -> ComponentOutput {
    let current_screen = state.current_screen.clone();
    
    // Build navigation items grouped by category
    let main_nav = vec![
        nav_item("Dashboard", Screen::Dashboard, &current_screen, state),
        nav_item("Learning", Screen::Learning, &current_screen, state),
        nav_item("Training", Screen::Training, &current_screen, state),
    ];
    
    let analytics_nav = vec![
        nav_item("Progress", Screen::Progress, &current_screen, state),
        nav_item("Analytics", Screen::Analytics, &current_screen, state),
        nav_item("Visualizations", Screen::Visualizations, &current_screen, state),
    ];
    
    let social_nav = vec![
        nav_item("Leaderboard", Screen::Leaderboard, &current_screen, state),
        nav_item("Challenges", Screen::Challenges, &current_screen, state),
        nav_item("Friends", Screen::Friends, &current_screen, state),
    ];
    
    let user_nav = vec![
        nav_item("Profile", Screen::Profile, &current_screen, state),
        nav_item("Settings", Screen::Settings, &current_screen, state),
    ];
    
    // Build sidebar sections
    let sections = vec![
        nav_section("Main", main_nav),
        nav_section("Analytics", analytics_nav),
        nav_section("Social", social_nav),
        nav_section("Account", user_nav),
    ];
    
    // Add special developer section if in dev mode
    let sections = if cfg!(debug_assertions) {
        let mut sections = sections;
        sections.push(nav_section("Developer", vec![
            nav_item("Widget Gallery", Screen::WidgetGallery, &current_screen, state),
        ]));
        sections
    } else {
        sections
    };
    
    // Combine all sections
    Components::simple_flex_column(sections)
}

/// Create a single navigation item
fn nav_item(label: &str, screen: Screen, current: &Screen, state: &mut AppState) -> ComponentOutput {
    let is_active = current == &screen;
    let screen_clone = screen.clone();
    
    Components::nav_button(
        label,
        screen,
        is_active,
        move |state| {
            state.navigate(screen_clone.clone());
        }
    )
}

/// Create a navigation section with title
fn nav_section(title: &str, items: Vec<ComponentOutput>) -> ComponentOutput {
    let title = Components::label(title);
    let mut all_items = vec![title];
    all_items.extend(items);
    Components::simple_flex_column(all_items)
}

/// Create a responsive app layout with sidebar for desktop/tablet
pub fn responsive_app_layout(
    state: &mut AppState,
    content: ComponentOutput,
) -> ComponentOutput {
    // Determine if we should show sidebar based on screen width
    // For now, we'll always show it on desktop/tablet
    let show_sidebar = true; // TODO: Make this responsive based on actual window width
    
    if show_sidebar {
        // Desktop/tablet layout with sidebar
        let sidebar = navigation_sidebar(state);
        let sidebar_container = Components::centered_container(250.0, sidebar);
        
        Components::simple_flex_row(vec![
            sidebar_container,
            content,
        ])
    } else {
        // Mobile layout with bottom navigation
        let bottom_nav = Components::bottom_nav_bar(
            state.current_screen.clone(),
            |state, screen| {
                state.navigate(screen);
            }
        );
        
        Components::app_scaffold(
            Components::empty(),
            content,
            Some(bottom_nav),
        )
    }
}

/// Create a breadcrumb navigation component
pub fn breadcrumb_navigation(state: &AppState) -> ComponentOutput {
    let mut breadcrumbs = vec![];
    
    // Always start with Dashboard
    breadcrumbs.push(Components::label("Dashboard"));
    
    // Add current screen if not dashboard
    if state.current_screen != Screen::Dashboard {
        breadcrumbs.push(Components::label(" > "));
        breadcrumbs.push(Components::label(state.current_screen.title()));
    }
    
    Components::simple_flex_row(breadcrumbs)
}

/// Create a quick action bar for common actions
pub fn quick_action_bar(state: &mut AppState) -> ComponentOutput {
    let actions = vec![
        Components::action_button(
            "Start Learning",
            AppColor::Primary,
            |state| {
                state.navigate(Screen::Learning);
            }
        ),
        Components::action_button(
            "View Progress",
            AppColor::Success,
            |state| {
                state.navigate(Screen::Progress);
            }
        ),
        Components::action_button(
            "Demo Mode",
            AppColor::Info,
            |state| {
                // Start demo if controller exists
                if let Some(demo) = &mut state.demo_controller {
                    let _ = demo.start_scenario("main_tour");
                }
            }
        ),
    ];
    
    Components::simple_flex_row(actions)
}