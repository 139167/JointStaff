//! Print the staff model's generated COAs and selected plan.
//!
//! cargo run --example dump_coa

use jointstaff_engine::build_demo_world;

fn main() {
    let world = build_demo_world(42);
    let report = world.coa.as_ref().expect("coa report");

    println!(
        "selected: {} score={}",
        report.selected, report.selected_score
    );
    for candidate in &report.candidates {
        println!(
            "{} {:<22} robust={:<5} win_rate={:<4} worst={:<5} blue_losses={} red_losses={} runs={} conflicts={}",
            if candidate.selected { "*" } else { " " },
            candidate.name,
            candidate.robust_score,
            candidate.win_rate,
            candidate.worst_score,
            candidate.blue_losses,
            candidate.red_losses,
            candidate.runs,
            candidate.conflicts
        );
    }

    if let Some(plan) = &world.plan {
        println!("plan author={} tasks={}", plan.author, plan.total_tasks);
        for entry in &plan.entries {
            println!(
                "  {:<4} {:<12} {:>3}-{:<3} {}",
                entry.task_id, entry.unit_id, entry.start, entry.end, entry.task_name
            );
        }
    }
}
