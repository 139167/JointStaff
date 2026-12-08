use std::sync::Mutex;

use jointstaff_engine::{
    DeterminismReport, EventKind, RunStatus, SessionView, Side, World, activate_due_branches,
    apply_plan, build_demo_world, build_scenario, step_world as engine_step,
};
use tauri::State;

const DEMO_SEED: u64 = 42;

struct AppState {
    world: Mutex<World>,
    view_side: Mutex<Option<Side>>,
}

fn parse_side(value: &str) -> Option<Side> {
    match value {
        "blue" => Some(Side::Blue),
        "red" => Some(Side::Red),
        _ => None,
    }
}

#[tauri::command]
fn get_world(state: State<'_, AppState>) -> SessionView {
    let side = *state.view_side.lock().expect("view lock poisoned");
    state
        .world
        .lock()
        .expect("world lock poisoned")
        .view_for(side)
}

#[tauri::command]
fn set_view(state: State<'_, AppState>, side: String) -> SessionView {
    let parsed = parse_side(&side);
    *state.view_side.lock().expect("view lock poisoned") = parsed;
    state
        .world
        .lock()
        .expect("world lock poisoned")
        .view_for(parsed)
}

#[tauri::command]
fn reset_world(state: State<'_, AppState>) -> SessionView {
    let fresh = build_demo_world(DEMO_SEED);
    let side = *state.view_side.lock().expect("view lock poisoned");
    let mut world = state.world.lock().expect("world lock poisoned");
    *world = fresh;
    world.view_for(side)
}

#[tauri::command]
fn step_world(state: State<'_, AppState>, steps: u32) -> SessionView {
    let mut world = state.world.lock().expect("world lock poisoned");
    for _ in 0..steps.min(120) {
        if world.status == RunStatus::Finished {
            break;
        }
        engine_step(&mut world);
    }
    let side = *state.view_side.lock().expect("view lock poisoned");
    world.view_for(side)
}

#[tauri::command]
fn inject_event(state: State<'_, AppState>, key: String) -> SessionView {
    let mut world = state.world.lock().expect("world lock poisoned");
    if world.injected_events.insert(key.clone()) {
        world.push_event(EventKind::Status, format!("导调注入：{key}"), None);
        activate_due_branches(&mut world);
    }
    let side = *state.view_side.lock().expect("view lock poisoned");
    world.view_for(side)
}

#[tauri::command]
fn load_coa(state: State<'_, AppState>, coa_id: String) -> SessionView {
    let mut world = state.world.lock().expect("world lock poisoned");
    let Some(plan) = world
        .coa_plans
        .iter()
        .find(|plan| plan.id == coa_id)
        .cloned()
    else {
        let side = *state.view_side.lock().expect("view lock poisoned");
        return world.view_for(side);
    };

    let report = world.coa.clone();
    let plans = world.coa_plans.clone();
    let seed = world.seed;
    let side = *state.view_side.lock().expect("view lock poisoned");

    let mut fresh = build_scenario(seed);
    apply_plan(&mut fresh, &plan);
    fresh.coa = report;
    fresh.coa_plans = plans;
    *world = fresh;
    world.view_for(side)
}

#[tauri::command]
fn verify_determinism(steps: u32) -> DeterminismReport {
    jointstaff_engine::verify_determinism(DEMO_SEED, steps)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState {
            world: Mutex::new(build_demo_world(DEMO_SEED)),
            view_side: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            get_world,
            set_view,
            reset_world,
            step_world,
            inject_event,
            load_coa,
            verify_determinism
        ])
        .run(tauri::generate_context!())
        .expect("error while running JointStaff");
}
