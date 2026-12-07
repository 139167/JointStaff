use std::sync::Mutex;

use jointstaff_engine::{
    build_demo_world, step_world as engine_step, DeterminismReport, RunStatus, SessionView,
    World,
};
use tauri::State;

const DEMO_SEED: u64 = 42;

struct AppState {
    world: Mutex<World>,
}

#[tauri::command]
fn get_world(state: State<'_, AppState>) -> SessionView {
    state.world.lock().expect("world lock poisoned").view()
}

#[tauri::command]
fn reset_world(state: State<'_, AppState>) -> SessionView {
    let fresh = build_demo_world(DEMO_SEED);
    let mut world = state.world.lock().expect("world lock poisoned");
    *world = fresh;
    world.view()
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
    world.view()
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
        })
        .invoke_handler(tauri::generate_handler![
            get_world,
            reset_world,
            step_world,
            verify_determinism
        ])
        .run(tauri::generate_context!())
        .expect("error while running JointStaff");
}
