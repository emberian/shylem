// Analytics dashboard view

use crate::state::AppState;
use crate::components::{Components, AppComponents, AppColor, ComponentOutput};
use crate::models::Response;

pub fn analytics_view(state: &mut AppState) -> ComponentOutput {
    let header = Components::header_bar(
        "Analytics Dashboard",
        |state| {
            state.navigate(crate::state::Screen::Settings);
        }
    );
    
    // Gather analytics data
    let responses: Vec<Response> = Vec::new(); // TODO: Get from session history or cache
    
    // Performance metrics
    let (avg_time, accuracy, total_responses) = if !responses.is_empty() {
        let total_time: u128 = responses.iter().map(|r| r.response_time_ms).sum();
        let correct: usize = responses.iter().filter(|r| r.correct).count();
        (
            total_time / responses.len() as u128,
            (correct as f64 / responses.len() as f64) * 100.0,
            responses.len(),
        )
    } else {
        (0, 0.0, 0)
    };
    
    // Main performance chart
    let performance_chart = if total_responses > 0 {
        Components::performance_chart(
            accuracy,
            total_responses,
            (accuracy * total_responses as f64 / 100.0) as usize,
            avg_time as f64,
        )
    } else {
        Components::empty_state("📈", "No Analytics Data", "Start a learning session to see analytics", None)
    };
    
    // Error analysis
    let error_analysis = if !responses.is_empty() {
        Components::error_analysis_display(&responses)
    } else {
        Components::empty()
    };
    
    // Learning curve
    let learning_curve = if !responses.is_empty() {
        Components::learning_curve_display(&responses)
    } else {
        Components::empty()
    };
    
    // Strategy analysis (placeholder data for now)
    let strategies = vec![
        ("Pattern Recognition", 0.85),
        ("Memory Recall", 0.72),
        ("Sequential Processing", 0.90),
        ("Logical Reasoning", 0.68),
    ];
    let strategy_analysis = Components::strategy_analysis_display(strategies);
    
    // Combine all analytics components
    let content = Components::simple_flex_column(vec![
        performance_chart,
        error_analysis,
        learning_curve,
        strategy_analysis,
    ]);
    
    Components::app_scaffold(header, content, None)
}