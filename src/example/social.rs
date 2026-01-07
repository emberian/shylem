// Social features views - Leaderboard, Challenges, Friends

use crate::state::{AppState, Screen};
use crate::components::{Components, AppComponents, AppColor, ComponentOutput};

pub fn leaderboard_view(state: &mut AppState) -> ComponentOutput {
    let header = Components::header_bar(
        "Leaderboard",
        |state| {
            state.navigate(Screen::Settings);
        }
    );
    
    // Mock leaderboard data
    let leaderboard_items = vec![
        leaderboard_entry("Alice", 1, 2500, "Master"),
        leaderboard_entry("Bob", 2, 2350, "Expert"),
        leaderboard_entry("You", 3, 2100, "Advanced"),
        leaderboard_entry("Charlie", 4, 1950, "Advanced"),
        leaderboard_entry("Diana", 5, 1800, "Intermediate"),
    ];
    
    let content = Components::simple_flex_column(vec![
        Components::label("Weekly Leaderboard"),
        Components::simple_flex_column(leaderboard_items),
    ]);
    
    Components::app_scaffold(header, content, None)
}

pub fn challenges_view(state: &mut AppState) -> ComponentOutput {
    let header = Components::header_bar(
        "Challenges",
        |state| {
            state.navigate(Screen::Settings);
        }
    );
    
    // Active challenges
    let challenges = vec![
        challenge_card(
            "Speed Demon",
            "Complete 50 tasks in under 2 seconds each",
            30,
            50,
            AppColor::Warning,
        ),
        challenge_card(
            "Perfect Week",
            "Maintain 100% accuracy for 7 days",
            5,
            7,
            AppColor::Success,
        ),
        challenge_card(
            "Marathon",
            "Complete 1000 tasks this month",
            450,
            1000,
            AppColor::Primary,
        ),
    ];
    
    let content = Components::simple_flex_column(vec![
        Components::label("Active Challenges"),
        Components::simple_flex_column(challenges),
    ]);
    
    Components::app_scaffold(header, content, None)
}

pub fn friends_view(state: &mut AppState) -> ComponentOutput {
    let header = Components::header_bar(
        "Friends",
        |state| {
            state.navigate(Screen::Settings);
        }
    );
    
    // Friend list
    let friends = vec![
        friend_card("Emma", "Level 15", true),
        friend_card("James", "Level 12", true),
        friend_card("Sophie", "Level 18", false),
        friend_card("Oliver", "Level 10", true),
    ];
    
    let add_friend_button = Components::action_button(
        "Add Friend",
        AppColor::Primary,
        |_state| {
            // TODO: Implement add friend functionality
        },
    );
    
    let content = Components::simple_flex_column(vec![
        add_friend_button,
        Components::label("Your Friends"),
        Components::simple_flex_column(friends),
    ]);
    
    Components::app_scaffold(header, content, None)
}

// Helper functions for creating social components
fn leaderboard_entry(name: &str, rank: u32, xp: u32, tier: &str) -> ComponentOutput {
    let text = format!("#{} {} - {} XP ({})", rank, name, xp, tier);
    let color = match rank {
        1 => AppColor::Warning, // Gold
        2 => AppColor::Secondary, // Silver
        3 => AppColor::Info, // Bronze
        _ => AppColor::Text,
    };
    Components::metric_display(&text, "", color)
}

fn challenge_card(
    title: &str,
    description: &str,
    current: u32,
    total: u32,
    color: AppColor,
) -> ComponentOutput {
    Components::progress_card(
        title,
        current as f32 / total as f32,
        &format!("{}/{} - {}", current, total, description),
        color,
    )
}

fn friend_card(name: &str, level: &str, online: bool) -> ComponentOutput {
    let status = if online { "🟢" } else { "⚫" };
    let text = format!("{} {} - {}", status, name, level);
    Components::activity_card(&text, "", online)
}