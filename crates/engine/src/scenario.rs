use std::collections::{BTreeMap, BTreeSet};

use super::model::*;
use super::plan::Plan;
use super::rng::Rng;

pub fn default_red_profile() -> RedProfile {
    RedProfile {
        id: "red-standard".to_string(),
        name: "常规防御".to_string(),
        commit_radius: 8,
        withdraw_ratio: 35,
    }
}

pub fn build_scenario(seed: u64) -> World {
    build_scenario_with_profile(seed, default_red_profile())
}

pub fn build_scenario_with_profile(seed: u64, profile: RedProfile) -> World {
    let mut world = World {
        tick: 0,
        seed,
        rng: Rng::new(seed),
        terrain: build_terrain(),
        units: build_units(),
        events: Vec::new(),
        next_event_id: 0,
        hash: String::new(),
        status: RunStatus::Ready,
        pending_commands: Vec::new(),
        plan: None,
        branches: Vec::new(),
        decision_points: Vec::new(),
        activated_branches: BTreeSet::new(),
        active_branch: None,
        injected_events: BTreeSet::new(),
        signals: BTreeSet::new(),
        red_agent: RedAgentState {
            reserve_committed: false,
            posture: RedPosture::Hold,
        },
        red_profile: profile,
        blue_contacts: BTreeMap::new(),
        red_contacts: BTreeMap::new(),
        objective_holder: None,
        hold_ticks: 0,
        outcome: None,
        reinforcements_spawned: BTreeSet::new(),
        coa: None,
        coa_plans: Vec::new(),
    };

    world.push_event(
        EventKind::Status,
        "演习开始：蓝方奉命夺取 3 号高地，红方组织防御。",
        None,
    );
    world.push_event(
        EventKind::Status,
        "蓝方第 1 坦克排沿道路向高地机动。",
        Some("blue-1"),
    );
    world.push_event(
        EventKind::Status,
        "蓝方第 2 机步排从东侧接近，保障分队在后跟进。",
        Some("blue-2"),
    );

    world.hash = world.compute_hash();
    world
}

pub fn apply_plan(world: &mut World, plan: &Plan) {
    let compiled = crate::plan::compile(plan, world);
    world.plan = Some(compiled.view());
    world.pending_commands = compiled.commands;
    world.branches = compiled.branches;
    world.decision_points = compiled.decision_points;
    world.push_event(
        EventKind::Status,
        format!(
            "计划发布：{} 个任务，{} 处排程冲突。",
            compiled.total_tasks,
            compiled.conflicts.len()
        ),
        None,
    );
    world.hash = world.compute_hash();
}

pub fn build_demo_world(seed: u64) -> World {
    let mut world = build_scenario(seed);
    let generated = crate::staff::generate_plan(&world);
    let report = generated.report;
    apply_plan(&mut world, &generated.selected);
    world.coa_plans = generated.plans;
    world.push_event(
        EventKind::Status,
        format!(
            "参谋模型生成方案：{}，评分 {}。",
            report.selected, report.selected_score
        ),
        None,
    );
    world.coa = Some(report);
    world.hash = world.compute_hash();
    world
}

pub fn spawn_reinforcement(world: &mut World, side: Side) {
    let (id, name, x, y) = match side {
        Side::Blue => ("blue-reinforcement", "蓝方增援坦克排", 3, 13),
        Side::Red => ("red-reinforcement", "红方增援坦克连", 27, 5),
    };

    if world.units.iter().any(|unit| unit.id == id) {
        return;
    }

    world.units.push(unit(
        id,
        name,
        side,
        Echelon::Platoon,
        (x, y),
        OrderKind::Move,
        (OBJECTIVE_X, OBJECTIVE_Y),
        &[ElementKind::Tank, ElementKind::Tank],
    ));
    world.push_event(
        EventKind::Status,
        format!("{name}进入战场，向 3 号高地机动。"),
        Some(id),
    );
}

fn build_terrain() -> Vec<Terrain> {
    let mut cells = vec![Terrain::Plain; (MAP_W * MAP_H) as usize];
    for y in 0..MAP_H {
        for x in 0..MAP_W {
            cells[(y * MAP_W + x) as usize] = classify(x, y);
        }
    }
    cells
}

fn classify(x: i32, y: i32) -> Terrain {
    if y == 10 || x == 15 {
        return Terrain::Road;
    }
    if (x - OBJECTIVE_X).abs() <= 2 && (y - OBJECTIVE_Y).abs() <= 2 {
        return Terrain::Hill;
    }
    if x >= 24 && y <= 4 {
        return Terrain::Forest;
    }
    if (18..=20).contains(&x) && (14..=16).contains(&y) {
        return Terrain::Forest;
    }
    if (7..=10).contains(&x) && (12..=15).contains(&y) {
        return Terrain::Town;
    }
    if x <= 2 && (7..=12).contains(&y) {
        return Terrain::Water;
    }
    Terrain::Plain
}

fn build_units() -> Vec<Unit> {
    vec![
        unit(
            "blue-1",
            "蓝方第 1 坦克排",
            Side::Blue,
            Echelon::Platoon,
            (4, 15),
            OrderKind::Move,
            (20, 7),
            &[ElementKind::Tank, ElementKind::Tank, ElementKind::Tank],
        ),
        unit(
            "blue-2",
            "蓝方第 2 机步排",
            Side::Blue,
            Echelon::Platoon,
            (6, 13),
            OrderKind::Move,
            (19, 9),
            &[
                ElementKind::Ifv,
                ElementKind::Ifv,
                ElementKind::Ifv,
                ElementKind::Infantry,
            ],
        ),
        unit(
            "blue-log",
            "蓝方保障分队",
            Side::Blue,
            Echelon::Platoon,
            (3, 17),
            OrderKind::Hold,
            (3, 17),
            &[ElementKind::Truck, ElementKind::Truck],
        ),
        unit(
            "red-1",
            "红方第 1 坦克连",
            Side::Red,
            Echelon::Company,
            (24, 7),
            OrderKind::Hold,
            (24, 7),
            &[ElementKind::Tank, ElementKind::Tank, ElementKind::Tank],
        ),
        unit(
            "red-2",
            "红方第 2 机步连",
            Side::Red,
            Echelon::Company,
            (25, 12),
            OrderKind::Hold,
            (25, 12),
            &[
                ElementKind::Ifv,
                ElementKind::Ifv,
                ElementKind::Ifv,
                ElementKind::Infantry,
                ElementKind::Infantry,
            ],
        ),
        unit(
            "blue-reserve",
            "蓝方预备队坦克排",
            Side::Blue,
            Echelon::Platoon,
            (3, 19),
            OrderKind::Hold,
            (3, 19),
            &[ElementKind::Tank, ElementKind::Tank],
        ),
        unit(
            "red-reserve",
            "红方预备队坦克连",
            Side::Red,
            Echelon::Company,
            (27, 17),
            OrderKind::Hold,
            (27, 17),
            &[ElementKind::Tank, ElementKind::Tank, ElementKind::Tank],
        ),
        unit(
            "red-log",
            "红方保障排",
            Side::Red,
            Echelon::Platoon,
            (26, 16),
            OrderKind::Hold,
            (26, 16),
            &[ElementKind::Truck],
        ),
    ]
}

#[allow(clippy::too_many_arguments)] // Scenario literals read better as positional arguments.
fn unit(
    id: &str,
    name: &str,
    side: Side,
    echelon: Echelon,
    at: (i32, i32),
    order: OrderKind,
    target: (i32, i32),
    kinds: &[ElementKind],
) -> Unit {
    let elements = kinds
        .iter()
        .enumerate()
        .map(|(index, kind)| element(id, index, *kind, at.0, at.1))
        .collect();

    Unit {
        id: id.to_string(),
        name: name.to_string(),
        side,
        echelon,
        x: at.0,
        y: at.1,
        elements,
        order,
        target,
        suppression: 0,
        cohesion: Cohesion::Steady,
        target_unit: None,
        under_fire: false,
    }
}

fn element(unit_id: &str, index: usize, kind: ElementKind, x: i32, y: i32) -> Element {
    let id = format!("{unit_id}-e{index}");
    let roles: &[CrewRole] = match kind {
        ElementKind::Tank | ElementKind::Ifv => {
            &[CrewRole::Commander, CrewRole::Gunner, CrewRole::Driver]
        }
        ElementKind::Infantry => &[
            CrewRole::Commander,
            CrewRole::Rifleman,
            CrewRole::Rifleman,
            CrewRole::Rifleman,
            CrewRole::Rifleman,
            CrewRole::Rifleman,
        ],
        ElementKind::Truck => &[CrewRole::Driver, CrewRole::Loader],
        ElementKind::Atgm => &[CrewRole::Commander, CrewRole::Gunner],
    };

    let crew = roles
        .iter()
        .enumerate()
        .map(|(crew_index, role)| CrewMember {
            id: format!("{id}-c{crew_index}"),
            role: *role,
            state: CrewState::Ok,
        })
        .collect();

    let mut ammo = BTreeMap::new();
    match kind {
        ElementKind::Tank => {
            ammo.insert("ap".to_string(), 14);
            ammo.insert("he".to_string(), 6);
        }
        ElementKind::Ifv => {
            ammo.insert("ap".to_string(), 10);
            ammo.insert("he".to_string(), 8);
        }
        ElementKind::Infantry => {
            ammo.insert("rifle".to_string(), 900);
            ammo.insert("atgm".to_string(), 2);
        }
        ElementKind::Atgm => {
            ammo.insert("atgm".to_string(), 4);
        }
        ElementKind::Truck => {
            ammo.insert("supply".to_string(), 100);
        }
    }

    let fuel = match kind {
        ElementKind::Tank => 500,
        ElementKind::Ifv => 350,
        ElementKind::Truck => 600,
        ElementKind::Infantry | ElementKind::Atgm => 0,
    };

    Element {
        id,
        kind,
        x,
        y,
        mobility: SubsystemState::Ok,
        firepower: SubsystemState::Ok,
        sensors: SubsystemState::Ok,
        comms: SubsystemState::Ok,
        crew,
        ammo,
        fuel,
        destroyed: false,
        last_event: None,
    }
}
