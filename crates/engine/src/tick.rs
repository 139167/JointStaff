use super::model::*;
use super::rng::Rng;
use super::scenario::build_demo_world;

struct Shot {
    shooter_unit: usize,
    shooter_element: usize,
    target_unit: usize,
    target_element: usize,
    distance: i32,
}

pub fn step_world(world: &mut World) {
    if world.status == RunStatus::Finished {
        return;
    }

    world.tick += 1;
    world.status = RunStatus::Running;

    for unit in &mut world.units {
        unit.under_fire = false;
    }

    apply_commands(world);
    crate::red::step_red(world);
    crate::plan::activate_due_branches(world);
    apply_commands(world);
    movement(world);
    crate::sensing::update_contacts(world);
    let shots = collect_shots(world);
    apply_shots(world, shots);
    morale(world);
    logistics(world);
    decay_suppression(world);

    check_end_conditions(world);
    world.hash = world.compute_hash();
}

pub fn verify_determinism(seed: u64, steps: u32) -> DeterminismReport {
    let steps = steps.min(600);
    let mut a = build_demo_world(seed);
    let mut b = build_demo_world(seed);

    for _ in 0..steps {
        step_world(&mut a);
        step_world(&mut b);
    }

    DeterminismReport {
        equal: a.hash == b.hash,
        hash_a: a.hash,
        hash_b: b.hash,
        steps,
        events_a: a.events.len(),
        events_b: b.events.len(),
    }
}

fn apply_commands(world: &mut World) {
    if world.pending_commands.is_empty() {
        return;
    }

    let now = world.tick;
    let mut due = Vec::new();
    world.pending_commands.retain(|command| {
        if command.tick <= now {
            due.push(command.clone());
            false
        } else {
            true
        }
    });

    due.sort_by(|a, b| a.tick.cmp(&b.tick).then_with(|| a.task_id.cmp(&b.task_id)));

    for command in due {
        let applied = world
            .units
            .iter_mut()
            .find(|unit| unit.id == command.unit_id)
            .map(|unit| {
                unit.order = command.order;
                unit.target = command.target;
                (
                    unit.name.clone(),
                    unit.id.clone(),
                    command.order,
                    command.target,
                )
            });

        if let Some((name, unit_id, order, (x, y))) = applied {
            let text = match order {
                OrderKind::Move => {
                    format!(
                        "{name} 受领任务：{}，向 ({x}, {y}) 机动。",
                        command.task_name
                    )
                }
                OrderKind::Hold => {
                    format!("{name} 受领任务：{}，就地组织防御。", command.task_name)
                }
            };
            world.push_event(EventKind::Status, text, Some(&unit_id));
        }
    }
}

const HOLD_TICKS: u32 = 30;

fn check_end_conditions(world: &mut World) {
    if world.status == RunStatus::Finished {
        return;
    }

    let blue_combat = combat_elements(world, Side::Blue);
    let red_combat = combat_elements(world, Side::Red);
    let blue_control = controls_objective(world, Side::Blue);
    let red_control = controls_objective(world, Side::Red);

    let holder = match (blue_control, red_control) {
        (true, false) => Some(Side::Blue),
        (false, true) => Some(Side::Red),
        _ => None,
    };

    match holder {
        Some(side) if world.objective_holder == Some(side) => {
            world.hold_ticks += 1;
        }
        Some(side) => {
            world.objective_holder = Some(side);
            world.hold_ticks = 1;
        }
        None => {
            world.objective_holder = None;
            world.hold_ticks = 0;
        }
    }

    if blue_combat == 0 && red_combat == 0 {
        finish(world, None, "双方均失去战斗力。".to_string());
        return;
    }
    if blue_combat == 0 {
        finish(world, Some(Side::Red), "蓝方完全失去战斗力。".to_string());
        return;
    }
    if red_combat == 0 {
        finish(world, Some(Side::Blue), "红方完全失去战斗力。".to_string());
        return;
    }

    if let Some(side) = holder
        && world.hold_ticks >= HOLD_TICKS
        && !world.reinforcements_spawned.contains(&side)
    {
        crate::scenario::spawn_reinforcement(world, side);
        world.reinforcements_spawned.insert(side);
    }

    if let Some(side) = holder {
        let reinforcement_id = match side {
            Side::Blue => "blue-reinforcement",
            Side::Red => "red-reinforcement",
        };
        let arrived = world.units.iter().any(|unit| {
            unit.id == reinforcement_id
                && unit.has_operational()
                && (unit.x - OBJECTIVE_X).abs() <= 1
                && (unit.y - OBJECTIVE_Y).abs() <= 1
        });
        if arrived {
            finish(
                world,
                Some(side),
                format!("{}增援部队到达并接防 3 号高地。", side_label(side)),
            );
        }
    }
}

fn finish(world: &mut World, winner: Option<Side>, reason: String) {
    world.status = RunStatus::Finished;
    world.outcome = Some(Outcome {
        winner,
        reason: reason.clone(),
        ended_at: world.tick,
    });
    world.push_event(EventKind::Status, format!("演习结束：{reason}"), None);
}

fn combat_elements(world: &World, side: Side) -> u32 {
    world
        .units
        .iter()
        .filter(|unit| unit.side == side)
        .flat_map(|unit| unit.elements.iter())
        .filter(|element| !element.destroyed && element.kind.weapon_range() > 0)
        .count() as u32
}

fn controls_objective(world: &World, side: Side) -> bool {
    world.units.iter().any(|unit| {
        unit.side == side
            && unit.has_operational()
            && (unit.x - OBJECTIVE_X).abs() <= 1
            && (unit.y - OBJECTIVE_Y).abs() <= 1
    })
}

fn side_label(side: Side) -> &'static str {
    match side {
        Side::Blue => "蓝方",
        Side::Red => "红方",
    }
}

fn movement(world: &mut World) {
    let mut events: Vec<(EventKind, String, Option<String>)> = Vec::new();

    for index in 0..world.units.len() {
        if world.units[index].order != OrderKind::Move {
            continue;
        }
        if world.units[index].cohesion == Cohesion::Broken {
            continue;
        }
        if world.units[index].suppression >= 2 {
            continue;
        }

        let has_mobility = world.units[index]
            .elements
            .iter()
            .any(|e| !e.destroyed && e.mobility.is_usable());
        if !has_mobility {
            continue;
        }

        let has_fuel = world.units[index]
            .elements
            .iter()
            .any(|e| !e.destroyed && e.has_fuel());
        if !has_fuel {
            world.units[index].order = OrderKind::Hold;
            events.push((
                EventKind::Status,
                format!("{} 油料耗尽，停止机动。", world.units[index].name),
                Some(world.units[index].id.clone()),
            ));
            continue;
        }

        let degraded = world.units[index]
            .elements
            .iter()
            .any(|e| !e.destroyed && e.mobility == SubsystemState::Degraded);
        if degraded && world.tick.is_multiple_of(2) {
            continue;
        }

        let (x, y) = (world.units[index].x, world.units[index].y);
        let (tx, ty) = world.units[index].target;

        if x == tx && y == ty {
            world.units[index].order = OrderKind::Hold;
            events.push((
                EventKind::Status,
                format!("{} 到达目标位置，转入防御。", world.units[index].name),
                Some(world.units[index].id.clone()),
            ));
            continue;
        }

        if let Some((nx, ny)) = next_cell(world, x, y, tx, ty) {
            world.units[index].x = nx;
            world.units[index].y = ny;
            for element in &mut world.units[index].elements {
                element.x = nx;
                element.y = ny;
                if element.kind.is_vehicle() && element.fuel > 0 {
                    element.fuel = element.fuel.saturating_sub(2);
                }
            }
            if world.tick.is_multiple_of(15) {
                events.push((
                    EventKind::Move,
                    format!("{} 机动至 ({}, {})。", world.units[index].name, nx, ny),
                    Some(world.units[index].id.clone()),
                ));
            }
        }
    }

    for (kind, text, unit_id) in events {
        world.push_event(kind, text, unit_id.as_deref());
    }
}

fn next_cell(world: &World, x: i32, y: i32, tx: i32, ty: i32) -> Option<(i32, i32)> {
    let dx = (tx - x).signum();
    let dy = (ty - y).signum();
    let candidates = [(x + dx, y + dy), (x + dx, y), (x, y + dy)];

    for (nx, ny) in candidates {
        if nx == x && ny == y {
            continue;
        }
        if nx < 0 || ny < 0 || nx >= MAP_W || ny >= MAP_H {
            continue;
        }
        let terrain = world.terrain[(ny * MAP_W + nx) as usize];
        if terrain != Terrain::Water {
            return Some((nx, ny));
        }
    }

    None
}

fn collect_shots(world: &World) -> Vec<Shot> {
    let mut shots = Vec::new();

    for (shooter_unit, unit) in world.units.iter().enumerate() {
        if unit.cohesion == Cohesion::Broken {
            continue;
        }
        for (shooter_element, element) in unit.elements.iter().enumerate() {
            if !element.can_fire() {
                continue;
            }

            let mut best: Option<(i32, usize)> = None;
            for contact in world.contacts(unit.side).values() {
                if world.tick.saturating_sub(contact.last_seen_tick) > 2 {
                    continue;
                }
                let Some((target_unit, enemy)) = world
                    .units
                    .iter()
                    .enumerate()
                    .find(|(_, candidate)| candidate.id == contact.unit_id)
                else {
                    continue;
                };
                if enemy.side == unit.side || !enemy.has_operational() {
                    continue;
                }
                let distance = (enemy.x - unit.x).abs() + (enemy.y - unit.y).abs();
                if distance > element.kind.weapon_range() {
                    continue;
                }
                if !has_line_of_sight(&world.terrain, (unit.x, unit.y), (enemy.x, enemy.y)) {
                    continue;
                }
                if best.is_none_or(|(best_distance, _)| distance < best_distance) {
                    best = Some((distance, target_unit));
                }
            }

            let Some((distance, target_unit)) = best else {
                continue;
            };

            let alive: Vec<usize> = world.units[target_unit]
                .elements
                .iter()
                .enumerate()
                .filter(|(_, e)| e.is_operational())
                .map(|(index, _)| index)
                .collect();
            if alive.is_empty() {
                continue;
            }
            let pick = (world.tick as usize + shooter_unit + shooter_element) % alive.len();

            shots.push(Shot {
                shooter_unit,
                shooter_element,
                target_unit,
                target_element: alive[pick],
                distance,
            });
        }
    }

    shots
}

fn apply_shots(world: &mut World, shots: Vec<Shot>) {
    for shot in shots {
        let fired = {
            let element = &mut world.units[shot.shooter_unit].elements[shot.shooter_element];
            element.expend_round()
        };
        if !fired {
            continue;
        }

        let chance = hit_chance(world, &shot);
        if !world.rng.chance(chance) {
            continue;
        }

        let old_suppression = world.units[shot.target_unit].suppression;
        let old_state = world.units[shot.target_unit].suppression_state();
        world.units[shot.target_unit].suppression = (old_suppression + 1).min(5);
        world.units[shot.target_unit].under_fire = true;
        let new_state = world.units[shot.target_unit].suppression_state();

        let shooter_label = world.units[shot.shooter_unit].elements[shot.shooter_element]
            .kind
            .label();
        let target_name = world.units[shot.target_unit].name.clone();
        let target_id = world.units[shot.target_unit].id.clone();
        let target_element_id = world.units[shot.target_unit].elements[shot.target_element]
            .id
            .clone();

        let (kind, detail) = {
            let rng = &mut world.rng;
            let element = &mut world.units[shot.target_unit].elements[shot.target_element];
            resolve_damage(element, rng)
        };

        world.push_event(
            kind,
            format!("{} 命中 {}：{}", shooter_label, target_element_id, detail),
            Some(&target_id),
        );

        if old_state != new_state {
            world.push_event(
                EventKind::Suppress,
                format!("{} 压制状态升为 {:?}。", target_name, new_state),
                Some(&target_id),
            );
        }
    }
}

fn hit_chance(world: &World, shot: &Shot) -> u32 {
    let shooter = &world.units[shot.shooter_unit];
    let element = &shooter.elements[shot.shooter_element];
    let target = &world.units[shot.target_unit];

    let mut chance = element.kind.base_hit() as i32;
    chance -= shot.distance * 25;

    if target.order == OrderKind::Move {
        chance -= 80;
    }
    chance -= i32::from(target.suppression) * 35;
    chance -= i32::from(shooter.suppression) * 30;

    if element.sensors != SubsystemState::Ok {
        chance -= 120;
    }
    if element.firepower == SubsystemState::Degraded {
        chance -= 100;
    }

    chance += (element.crew_fit() as i32 - 3) * 25;

    match target.cohesion {
        Cohesion::Shaken => chance += 40,
        Cohesion::Broken => chance += 90,
        Cohesion::Steady => {}
    }

    chance.clamp(60, 940) as u32
}

fn resolve_damage(element: &mut Element, rng: &mut Rng) -> (EventKind, String) {
    let roll = rng.below(1000);

    if roll < 420 {
        let which = rng.below(4);
        let (name, state): (&str, &mut SubsystemState) = match which {
            0 => ("机动", &mut element.mobility),
            1 => ("火力", &mut element.firepower),
            2 => ("观瞄", &mut element.sensors),
            _ => ("通信", &mut element.comms),
        };
        let next = degrade(*state);
        *state = next;
        element.last_event = Some(format!("{name}{}", state_label(next)));
        (
            EventKind::Damage,
            format!("{name}{}（{}）", state_label(next), element.kind.label()),
        )
    } else if roll < 680 {
        let candidates: Vec<usize> = element
            .crew
            .iter()
            .enumerate()
            .filter(|(_, c)| matches!(c.state, CrewState::Ok | CrewState::Wounded))
            .map(|(index, _)| index)
            .collect();

        if candidates.is_empty() {
            element.destroyed = true;
            element.last_event = Some("乘员全部失去战斗力".to_string());
            return (
                EventKind::Destroyed,
                "乘员全部失去战斗力，装备弃置".to_string(),
            );
        }

        let index = candidates[rng.below(candidates.len() as u32) as usize];
        let lethal = rng.chance(350);
        let state = if lethal {
            CrewState::Killed
        } else {
            CrewState::Wounded
        };
        element.crew[index].state = state;
        let role = role_label(element.crew[index].role);
        let text = format!("{role}{}", if lethal { "阵亡" } else { "负伤" });
        element.last_event = Some(text.clone());

        if element.crew_fit() == 0 {
            element.destroyed = true;
            element.last_event = Some("乘员失去战斗力".to_string());
            return (EventKind::Destroyed, "乘员失去战斗力，装备弃置".to_string());
        }

        (EventKind::Casualty, text)
    } else if roll < 830 {
        element.destroyed = true;
        element.mobility = SubsystemState::Destroyed;
        element.firepower = SubsystemState::Destroyed;
        element.sensors = SubsystemState::Destroyed;
        element.comms = SubsystemState::Destroyed;
        element.last_event = Some("弹药/油料殉爆".to_string());
        (EventKind::Destroyed, "弹药/油料殉爆，装备被毁".to_string())
    } else {
        element.last_event = Some("近失弹".to_string());
        (EventKind::Suppress, "近失弹，目标被压制".to_string())
    }
}

fn degrade(state: SubsystemState) -> SubsystemState {
    match state {
        SubsystemState::Ok => SubsystemState::Degraded,
        SubsystemState::Degraded => SubsystemState::Disabled,
        SubsystemState::Disabled => SubsystemState::Destroyed,
        SubsystemState::Destroyed => SubsystemState::Destroyed,
    }
}

fn state_label(state: SubsystemState) -> &'static str {
    match state {
        SubsystemState::Ok => "完好",
        SubsystemState::Degraded => "受损",
        SubsystemState::Disabled => "失效",
        SubsystemState::Destroyed => "被毁",
    }
}

fn role_label(role: CrewRole) -> &'static str {
    match role {
        CrewRole::Commander => "车长",
        CrewRole::Gunner => "炮手",
        CrewRole::Driver => "驾驶员",
        CrewRole::Loader => "装填手",
        CrewRole::Rifleman => "步枪手",
    }
}

fn morale(world: &mut World) {
    let mut changes = Vec::new();

    for unit in &mut world.units {
        let total = unit.elements.len() as u32;
        if total == 0 {
            continue;
        }
        let lost = unit.elements.iter().filter(|e| e.destroyed).count() as u32;
        let personnel_total: u32 = unit.elements.iter().map(|e| e.crew_total()).sum();
        let personnel_fit: u32 = unit.elements.iter().map(|e| e.crew_fit()).sum();

        let next = if lost * 100 >= total * 60
            || (personnel_total > 0 && personnel_fit * 100 <= personnel_total * 40)
        {
            Cohesion::Broken
        } else if lost * 100 >= total * 30
            || (personnel_total > 0 && personnel_fit * 100 <= personnel_total * 65)
        {
            Cohesion::Shaken
        } else {
            Cohesion::Steady
        };

        if next != unit.cohesion {
            let previous = unit.cohesion;
            unit.cohesion = next;
            if next == Cohesion::Broken && unit.order == OrderKind::Move {
                unit.order = OrderKind::Hold;
            }
            changes.push((unit.id.clone(), unit.name.clone(), previous, next));
        }
    }

    for (unit_id, name, previous, next) in changes {
        world.push_event(
            EventKind::Status,
            format!("{name} 凝聚力：{previous:?} → {next:?}"),
            Some(&unit_id),
        );
    }
}

fn logistics(world: &mut World) {
    let mut changes = Vec::new();

    for unit in &mut world.units {
        let (combat_count, dry) = {
            let combat_elements: Vec<&Element> = unit
                .elements
                .iter()
                .filter(|e| e.kind.weapon_range() > 0 && !e.destroyed)
                .collect();
            (
                combat_elements.len(),
                !combat_elements.is_empty() && combat_elements.iter().all(|e| e.ammo_left() == 0),
            )
        };
        if combat_count > 0 && dry && unit.order == OrderKind::Move {
            unit.order = OrderKind::Hold;
            changes.push((
                unit.id.clone(),
                unit.name.clone(),
                "弹药耗尽，停止进攻".to_string(),
            ));
        }
    }

    for (unit_id, _name, text) in changes {
        world.push_event(EventKind::Status, text, Some(&unit_id));
    }
}

fn decay_suppression(world: &mut World) {
    let mut changes = Vec::new();

    for unit in &mut world.units {
        if unit.under_fire || unit.suppression == 0 {
            continue;
        }
        let previous = unit.suppression_state();
        unit.suppression -= 1;
        let next = unit.suppression_state();
        if previous != next {
            changes.push((unit.id.clone(), unit.name.clone(), previous, next));
        }
    }

    for (unit_id, name, previous, next) in changes {
        world.push_event(
            EventKind::Suppress,
            format!("{name} 压制缓解：{previous:?} → {next:?}"),
            Some(&unit_id),
        );
    }
}

pub(crate) fn has_line_of_sight(terrain: &[Terrain], from: (i32, i32), to: (i32, i32)) -> bool {
    let (mut x, mut y) = from;
    let (x1, y1) = to;

    let dx = (x1 - x).abs();
    let sx = if x < x1 { 1 } else { -1 };
    let dy = -(y1 - y).abs();
    let sy = if y < y1 { 1 } else { -1 };
    let mut error = dx + dy;

    let endpoints_on_hill = on_hill(from) || on_hill(to);

    loop {
        if (x, y) == (x1, y1) {
            return true;
        }

        let doubled = 2 * error;
        if doubled >= dy {
            error += dy;
            x += sx;
        }
        if doubled <= dx {
            error += dx;
            y += sy;
        }

        if x < 0 || y < 0 || x >= MAP_W || y >= MAP_H {
            return false;
        }
        if (x, y) == (x1, y1) {
            return true;
        }

        let terrain = terrain[(y * MAP_W + x) as usize];
        if matches!(terrain, Terrain::Forest | Terrain::Town) {
            return false;
        }
        if terrain == Terrain::Hill && !endpoints_on_hill {
            return false;
        }
    }
}

fn on_hill((x, y): (i32, i32)) -> bool {
    (x - OBJECTIVE_X).abs() <= 2 && (y - OBJECTIVE_Y).abs() <= 2
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Element, EventKind, RunStatus, SubsystemState};

    #[test]
    fn two_independent_runs_reach_the_same_hash() {
        let report = verify_determinism(42, 60);
        assert!(
            report.equal,
            "two runs diverged: {} vs {}",
            report.hash_a, report.hash_b
        );
        assert_eq!(report.events_a, report.events_b);
    }

    #[test]
    fn full_run_produces_combat_events() {
        let mut world = build_demo_world(42);
        for _ in 0..300 {
            step_world(&mut world);
            if world.status == RunStatus::Finished {
                break;
            }
        }

        assert!(world.tick > 0);
        assert!(world.events.iter().any(|event| matches!(
            event.kind,
            EventKind::Damage | EventKind::Destroyed | EventKind::Casualty
        )));
        if world.status == RunStatus::Finished {
            assert!(world.outcome.is_some());
        }
    }

    #[test]
    fn annihilation_ends_the_run() {
        let mut world = build_demo_world(42);
        for unit in world.units.iter_mut().filter(|unit| unit.side == Side::Red) {
            for element in &mut unit.elements {
                element.destroyed = true;
            }
        }

        step_world(&mut world);

        assert_eq!(world.status, RunStatus::Finished);
        let outcome = world.outcome.as_ref().expect("outcome");
        assert_eq!(outcome.winner, Some(Side::Blue));
        assert!(outcome.reason.contains("失去战斗力"));
    }

    #[test]
    fn holding_the_objective_ends_with_reinforcements() {
        let mut world = build_demo_world(42);
        for unit in world.units.iter_mut() {
            unit.order = OrderKind::Hold;
            unit.target = (unit.x, unit.y);
        }
        if let Some(blue) = world.units.iter_mut().find(|unit| unit.id == "blue-1") {
            blue.x = OBJECTIVE_X;
            blue.y = OBJECTIVE_Y;
        }
        for unit in world.units.iter_mut().filter(|unit| unit.side == Side::Red) {
            unit.x = 29;
            unit.y = 19;
        }
        world.pending_commands.clear();

        let mut saw_reinforcement = false;
        for _ in 0..120 {
            step_world(&mut world);
            if world
                .units
                .iter()
                .any(|unit| unit.id == "blue-reinforcement")
            {
                saw_reinforcement = true;
            }
            if world.status == RunStatus::Finished {
                break;
            }
        }

        assert!(
            saw_reinforcement,
            "a reinforcement unit should enter the map"
        );
        assert_eq!(world.status, RunStatus::Finished);
        let outcome = world.outcome.as_ref().expect("outcome");
        assert_eq!(outcome.winner, Some(Side::Blue));
        assert!(outcome.reason.contains("增援部队到达"));
    }

    #[test]
    fn reinforcements_spawn_only_once() {
        let mut world = build_demo_world(42);
        for unit in world.units.iter_mut() {
            unit.order = OrderKind::Hold;
            unit.target = (unit.x, unit.y);
        }
        if let Some(blue) = world.units.iter_mut().find(|unit| unit.id == "blue-1") {
            blue.x = OBJECTIVE_X;
            blue.y = OBJECTIVE_Y;
        }
        for unit in world.units.iter_mut().filter(|unit| unit.side == Side::Red) {
            unit.x = 29;
            unit.y = 19;
        }
        world.pending_commands.clear();

        for _ in 0..35 {
            step_world(&mut world);
        }

        assert_eq!(
            world
                .units
                .iter()
                .filter(|unit| unit.id == "blue-reinforcement")
                .count(),
            1
        );

        for _ in 0..5 {
            step_world(&mut world);
        }
        assert_eq!(
            world
                .units
                .iter()
                .filter(|unit| unit.id == "blue-reinforcement")
                .count(),
            1
        );
    }

    #[test]
    fn a_quiet_scenario_does_not_end_at_120_minutes() {
        let mut world = build_demo_world(42);
        world.pending_commands.clear();
        for unit in &mut world.units {
            unit.order = OrderKind::Hold;
            unit.target = (unit.x, unit.y);
            for element in &mut unit.elements {
                element.sensors = SubsystemState::Disabled;
            }
        }
        if let Some(unit) = world.units.iter_mut().find(|unit| unit.id == "blue-1") {
            unit.x = 4;
            unit.y = 15;
        }

        for _ in 0..130 {
            step_world(&mut world);
        }

        assert!(world.tick > 120);
        assert_eq!(world.status, RunStatus::Running);
        assert!(world.outcome.is_none());
    }

    #[test]
    fn units_do_not_engage_without_contacts() {
        let mut world = build_demo_world(42);
        for unit in &mut world.units {
            for element in &mut unit.elements {
                element.sensors = SubsystemState::Disabled;
            }
        }

        for _ in 0..20 {
            step_world(&mut world);
        }

        assert!(world.blue_contacts.is_empty());
        assert!(world.red_contacts.is_empty());
        assert!(
            !world.events.iter().any(|event| matches!(
                event.kind,
                EventKind::Damage | EventKind::Casualty | EventKind::Destroyed
            )),
            "no sensors, no contacts, no combat"
        );
    }

    #[test]
    fn scheduled_plan_commands_drive_units() {
        let mut world = build_demo_world(42);
        let before = world
            .units
            .iter()
            .find(|unit| unit.id == "blue-1")
            .map(|unit| (unit.x, unit.y))
            .expect("blue-1");

        for _ in 0..5 {
            step_world(&mut world);
        }

        let after = world
            .units
            .iter()
            .find(|unit| unit.id == "blue-1")
            .map(|unit| (unit.x, unit.y))
            .expect("blue-1");

        assert_ne!(before, after, "the compiled plan should move blue-1");
        assert!(
            world
                .events
                .iter()
                .any(|event| event.text.contains("受领任务")),
            "plan commands should be logged as task issuances"
        );
    }

    #[test]
    fn multiple_horizons_are_reproducible() {
        for steps in [1_u32, 7, 30, 60, MAX_TICKS] {
            let mut a = build_demo_world(42);
            let mut b = build_demo_world(42);
            for _ in 0..steps {
                step_world(&mut a);
                step_world(&mut b);
            }
            assert_eq!(a.hash, b.hash, "diverged at {steps} steps");
        }
    }

    #[test]
    fn different_seeds_produce_different_battles() {
        let mut a = build_demo_world(42);
        let mut b = build_demo_world(7);
        for _ in 0..MAX_TICKS {
            step_world(&mut a);
            step_world(&mut b);
        }
        assert_ne!(
            a.hash, b.hash,
            "different seeds should not produce an identical state hash"
        );
    }

    #[test]
    fn units_never_enter_water() {
        let mut world = build_demo_world(42);
        for _ in 0..MAX_TICKS {
            step_world(&mut world);
            for unit in &world.units {
                let index = (unit.y * MAP_W + unit.x) as usize;
                assert_ne!(
                    world.terrain[index],
                    Terrain::Water,
                    "{} entered water at ({}, {})",
                    unit.id,
                    unit.x,
                    unit.y
                );
            }
        }
    }

    #[test]
    fn state_hash_changes_after_the_first_tick() {
        let mut world = build_demo_world(42);
        let initial = world.hash.clone();
        step_world(&mut world);
        assert_ne!(initial, world.hash);
    }

    #[test]
    fn every_damaged_element_is_still_a_concrete_entity() {
        let mut world = build_demo_world(42);
        for _ in 0..MAX_TICKS {
            step_world(&mut world);
        }

        let damaged: Vec<&Element> = world
            .units
            .iter()
            .flat_map(|unit| unit.elements.iter())
            .filter(|element| {
                element.destroyed
                    || element.mobility != SubsystemState::Ok
                    || element.firepower != SubsystemState::Ok
                    || element.crew.iter().any(|crew| !crew.state.fit())
            })
            .collect();

        assert!(!damaged.is_empty(), "expected at least one damaged element");
        assert!(damaged.iter().all(|element| !element.id.is_empty()));
    }
}
