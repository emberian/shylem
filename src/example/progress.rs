// Progress tracking view

use crate::state::AppState;
use crate::components::{Components, AppComponents, AppColor, ComponentOutput};

pub fn progress_view(state: &mut AppState) -> ComponentOutput {
    let header = Components::header_bar(
        "Progress Tracking",
        |state| {
            state.navigate(crate::state::Screen::Settings);
        }
    );
    
    // Calculate overall progress metrics
    let (total_tasks, accuracy, streak, level) = if let Some(_user) = &state.user {
        let profile = state.get_current_user_profile();
        if let Some(profile) = profile {
            (
                profile.weekly_goals.tasks_completed as usize,
                95.0, // TODO: Calculate from actual session data
                profile.streak.current,
                profile.level,
            )
        } else {
            (0, 0.0, 0, 1)
        }
    } else {
        (0, 0.0, 0, 1)
    };
    
    // Weekly progress chart
    let weekly_progress = Components::progress_card(
        "Weekly Progress",
        0.7, // TODO: Calculate from actual data
        "70% Complete",
        AppColor::Primary,
    );
    
    // Stats grid
    let stats = vec![
        Components::stat_card(&format!("{}", total_tasks), "Total Tasks", AppColor::Info),
        Components::stat_card(&format!("{:.1}%", accuracy), "Accuracy", AppColor::Success),
        Components::stat_card(&format!("{} days", streak), "Streak", AppColor::Warning),
        Components::stat_card(&format!("Level {}", level), "Current Level", AppColor::Primary),
    ];
    
    // Learning curve visualization
    let learning_curve = if !state.response_times.is_empty() {
        Components::response_time_histogram(&state.response_times)
    } else {
        Components::empty_state("📊", "No Data Yet", "Complete some tasks to see your progress", None)
    };
    
    // Combine all components
    let content = Components::simple_flex_column(vec![
        weekly_progress,
        Components::stats_grid(stats),
        learning_curve,
    ]);
    
    Components::app_scaffold(header, content, None)
}