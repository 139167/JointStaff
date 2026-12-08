//! JointStaff deterministic adjudication core.
//!
//! The core is intentionally free of Tauri, networking, file system and wall
//! clock access. It consumes a scenario, advances fixed one-minute ticks and
//! produces events plus a reproducible state hash. The platform layer is
//! responsible for I/O, plans, collaboration and replay.

pub mod demo_pack;
pub mod model;
pub mod plan;
pub mod planning;
pub mod red;
pub mod rng;
pub mod scenario;
pub mod sensing;
pub mod staff;
pub mod tick;

pub use model::*;
pub use plan::{
    Branch, BranchTask, DecisionPoint, Plan, PlanView, Task, TaskKind, Trigger,
    activate_due_branches, compile, compile_branch, compile_demo, demo_plan,
};
pub use red::step_red;
pub use scenario::{apply_plan, build_demo_world, build_scenario};
pub use sensing::update_contacts;
pub use staff::generate_plan;
pub use tick::{step_world, verify_determinism};
