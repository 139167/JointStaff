//! Deterministic red-force decision layer.
//!
//! Red is not a static target: every five simulated minutes it evaluates the
//! blue threat, the state of its reserve and its own strength, then changes
//! posture (hold / counterattack / withdraw) and issues corresponding orders.
//! Decisions are logged as events and affect the state hash.

use crate::model::*;

pub const DECISION_INTERVAL: u32 = 5;
const RED_RESERVE: &str = "red-reserve";

pub fn step_red(world: &mut World) {
    if world.tick == 0 || !world.tick.is_multiple_of(DECISION_INTERVAL) {
        return;
    }

    let blue_contacts: Vec<&Contact> = world
        .red_contacts
        .values()
        .filter(|contact| world.tick.saturating_sub(contact.last_seen_tick) <= 10)
        .collect();
    let blue_seen = blue_contacts.len() as u32;
    let blue_elements_estimate = blue_seen.saturating_mul(4);

    let red_elements: u32 = world
        .units
        .iter()
        .filter(|unit| unit.side == Side::Red)
        .flat_map(|unit| unit.elements.iter())
        .filter(|element| !element.destroyed)
        .count() as u32;

    let blue_near = blue_contacts
        .iter()
        .filter(|contact| {
            distance((contact.x, contact.y), (OBJECTIVE_X, OBJECTIVE_Y))
                <= world.red_profile.commit_radius
        })
        .count();
    let blue_on_objective = blue_contacts
        .iter()
        .any(|contact| distance((contact.x, contact.y), (OBJECTIVE_X, OBJECTIVE_Y)) <= 1);

    let reserve_ready = world
        .units
        .iter()
        .find(|unit| unit.id == RED_RESERVE)
        .is_some_and(|unit| unit.has_operational());

    let next = if red_elements == 0
        || (blue_seen > 0
            && red_elements.saturating_mul(100)
                < blue_elements_estimate.saturating_mul(world.red_profile.withdraw_ratio))
    {
        RedPosture::Withdraw
    } else if !world.red_agent.reserve_committed
        && reserve_ready
        && (blue_near >= 1 || blue_on_objective)
    {
        RedPosture::Counterattack
    } else {
        RedPosture::Hold
    };

    if next == world.red_agent.posture {
        return;
    }

    let mut reasons = vec![
        format!(
            "蓝方 {blue_near} 个作战单位距高地 {} 格内",
            world.red_profile.commit_radius
        ),
        format!(
            "红方可用装备 {red_elements}，估计蓝方约 {blue_elements_estimate}（接触 {blue_seen} 个）"
        ),
    ];

    match next {
        RedPosture::Counterattack => {
            order(world, RED_RESERVE, OrderKind::Move, (22, 9));
            order(world, "red-2", OrderKind::Move, (23, 10));
            world.red_agent.reserve_committed = true;
            world.signals.insert("red_reserve".to_string());
            reasons.push("预备队完好，具备反冲击条件".to_string());
            world.push_event(
                EventKind::Decision,
                format!("红方决心：投入预备队反冲击。依据：{}。", reasons.join("；")),
                None,
            );
        }
        RedPosture::Withdraw => {
            order(world, "red-1", OrderKind::Move, (28, 7));
            order(world, "red-2", OrderKind::Move, (28, 12));
            reasons.push("红方损失过大，继续坚守将被合围".to_string());
            world.push_event(
                EventKind::Decision,
                format!("红方决心：向东退守。依据：{}。", reasons.join("；")),
                None,
            );
        }
        RedPosture::Hold => {
            world.push_event(
                EventKind::Decision,
                format!("红方决心：保持防御。依据：{}。", reasons.join("；")),
                None,
            );
        }
    }

    world.red_agent.posture = next;
}

fn order(world: &mut World, unit_id: &str, order: OrderKind, target: (i32, i32)) {
    if let Some(unit) = world.units.iter_mut().find(|unit| unit.id == unit_id) {
        unit.order = order;
        unit.target = target;
    }
}

fn distance(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenario::build_demo_world;

    #[test]
    fn red_holds_while_blue_is_far_away() {
        let mut world = build_demo_world(42);
        world.tick = DECISION_INTERVAL;
        step_red(&mut world);

        assert_eq!(world.red_agent.posture, RedPosture::Hold);
        assert!(!world.red_agent.reserve_committed);
        assert!(!world.signals.contains("red_reserve"));
    }

    #[test]
    fn red_commits_reserve_when_blue_approaches_the_objective() {
        let mut world = build_demo_world(42);
        world.tick = DECISION_INTERVAL;
        if let Some(unit) = world.units.iter_mut().find(|unit| unit.id == "blue-1") {
            unit.x = 20;
            unit.y = 8;
        }
        crate::sensing::update_contacts(&mut world);

        step_red(&mut world);

        assert_eq!(world.red_agent.posture, RedPosture::Counterattack);
        assert!(world.red_agent.reserve_committed);
        assert!(world.signals.contains("red_reserve"));
        assert!(
            world
                .events
                .iter()
                .any(|event| event.kind == EventKind::Decision
                    && event.text.contains("投入预备队"))
        );
        let reserve = world
            .units
            .iter()
            .find(|unit| unit.id == RED_RESERVE)
            .expect("reserve");
        assert_eq!(reserve.order, OrderKind::Move);
        assert_eq!(reserve.target, (22, 9));
    }

    #[test]
    fn red_withdraws_after_heavy_losses() {
        let mut world = build_demo_world(42);
        world.tick = DECISION_INTERVAL;
        for unit in world.units.iter_mut().filter(|unit| unit.side == Side::Red) {
            for element in &mut unit.elements {
                element.destroyed = true;
            }
        }

        step_red(&mut world);

        assert_eq!(world.red_agent.posture, RedPosture::Withdraw);
        assert!(
            world
                .events
                .iter()
                .any(|event| event.text.contains("向东退守"))
        );
    }
}
