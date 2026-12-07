//! Print the compiled demo plan; useful for checking schedule and explanations.
//!
//! cargo run --example dump_plan

use jointstaff_engine::{build_demo_world, compile_demo};

fn main() {
    let world = build_demo_world(42);
    let compiled = compile_demo(&world);

    println!(
        "plan {} v{} hash {} tasks {}/{}",
        compiled.id,
        compiled.version,
        &compiled.hash[..12],
        compiled.entries.len(),
        compiled.total_tasks
    );

    for entry in &compiled.entries {
        println!(
            "{:<4} {:<10} {:<12} {:>3}-{:<3} slack={:<4} dist={:<2} travel={:<2} fuel={:<3} | {}",
            entry.task_id,
            entry.unit_id,
            entry.task_name,
            entry.start,
            entry.end,
            entry
                .slack
                .map(|slack| slack.to_string())
                .unwrap_or_else(|| "-".to_string()),
            entry.distance,
            entry.travel_time,
            entry.fuel,
            entry.binding.join(" + ")
        );
    }

    if compiled.conflicts.is_empty() {
        println!("conflicts: none");
    } else {
        for conflict in &compiled.conflicts {
            println!("conflict [{}] {}", conflict.kind, conflict.message);
        }
    }
}
