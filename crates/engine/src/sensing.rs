//! Per-side contact book (fog of war).
//!
//! A unit only knows about enemies its own sensors have detected. Contacts keep
//! the last seen position and expire after a timeout, so staff see stale
//! intelligence rather than ground truth. Detection of the red reserve emits
//! the `red_reserve_detected` signal used by the blue contingency plan.

use crate::model::*;
use crate::tick::has_line_of_sight;

pub const CONTACT_TTL: u32 = 15;
const IDENTIFY_RANGE: i32 = 6;

pub fn update_contacts(world: &mut World) {
    let mut detections: Vec<(Side, Contact, String)> = Vec::new();

    for sighting_side in [Side::Blue, Side::Red] {
        for observer in world
            .units
            .iter()
            .filter(|unit| unit.side == sighting_side && unit.has_operational())
        {
            let range = sensor_range(observer);
            if range <= 0 {
                continue;
            }
            for enemy in world.units.iter().filter(|unit| unit.side != sighting_side) {
                if !enemy.has_operational() {
                    continue;
                }
                let distance = (enemy.x - observer.x).abs() + (enemy.y - observer.y).abs();
                if distance > range {
                    continue;
                }
                if !has_line_of_sight(&world.terrain, (observer.x, observer.y), (enemy.x, enemy.y))
                {
                    continue;
                }

                let quality = if distance <= IDENTIFY_RANGE {
                    ContactQuality::Identified
                } else {
                    ContactQuality::Detected
                };
                detections.push((
                    sighting_side,
                    Contact {
                        unit_id: enemy.id.clone(),
                        side: enemy.side,
                        x: enemy.x,
                        y: enemy.y,
                        last_seen_tick: world.tick,
                        quality,
                    },
                    enemy.name.clone(),
                ));
            }
        }
    }

    for (sighting_side, contact, name) in detections {
        let previous = world.contacts(sighting_side).get(&contact.unit_id);
        let is_new = previous.is_none();
        let upgraded = previous.is_some_and(|old| {
            old.quality == ContactQuality::Detected && contact.quality == ContactQuality::Identified
        });
        let reserve_detected = sighting_side == Side::Blue && contact.unit_id == "red-reserve";

        world
            .contacts_mut(sighting_side)
            .insert(contact.unit_id.clone(), contact);

        if is_new || upgraded {
            world.push_event(
                EventKind::Detect,
                format!(
                    "{}发现{}（{}）",
                    side_label(sighting_side),
                    name,
                    if upgraded { "识别" } else { "接触" }
                ),
                None,
            );
        }

        if reserve_detected {
            world.signals.insert("red_reserve_detected".to_string());
        }
    }

    let tick = world.tick;
    for side in [Side::Blue, Side::Red] {
        world
            .contacts_mut(side)
            .retain(|_, contact| tick.saturating_sub(contact.last_seen_tick) <= CONTACT_TTL);
    }
}

fn sensor_range(unit: &Unit) -> i32 {
    unit.elements
        .iter()
        .filter(|element| !element.destroyed && element.sensors.is_usable())
        .map(|element| match element.kind {
            ElementKind::Tank => 12,
            ElementKind::Ifv => 10,
            ElementKind::Atgm => 8,
            ElementKind::Infantry => 6,
            ElementKind::Truck => 4,
        })
        .max()
        .unwrap_or(0)
}

fn side_label(side: Side) -> &'static str {
    match side {
        Side::Blue => "蓝方",
        Side::Red => "红方",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenario::build_demo_world;

    #[test]
    fn units_detect_enemies_in_sensor_range() {
        let mut world = build_demo_world(42);
        if let Some(unit) = world.units.iter_mut().find(|unit| unit.id == "blue-1") {
            unit.x = 18;
            unit.y = 8;
        }

        update_contacts(&mut world);

        assert!(world.blue_contacts.contains_key("red-1"));
        assert!(world.red_contacts.contains_key("blue-1"));
        assert!(
            world
                .events
                .iter()
                .any(|event| event.kind == EventKind::Detect)
        );
    }

    #[test]
    fn contacts_expire_after_ttl() {
        let mut world = build_demo_world(42);
        if let Some(unit) = world.units.iter_mut().find(|unit| unit.id == "blue-1") {
            unit.x = 18;
            unit.y = 8;
        }
        update_contacts(&mut world);
        assert!(!world.blue_contacts.is_empty());

        world.tick = CONTACT_TTL + 1;
        for unit in world.units.iter_mut() {
            if unit.side == Side::Blue {
                unit.x = 1;
                unit.y = 1;
            } else {
                unit.x = 29;
                unit.y = 19;
            }
        }
        update_contacts(&mut world);
        assert!(world.blue_contacts.is_empty());
    }

    #[test]
    fn detecting_the_red_reserve_emits_the_contingency_signal() {
        let mut world = build_demo_world(42);
        if let Some(unit) = world.units.iter_mut().find(|unit| unit.id == "blue-1") {
            unit.x = 24;
            unit.y = 8;
        }
        if let Some(reserve) = world.units.iter_mut().find(|unit| unit.id == "red-reserve") {
            reserve.x = 26;
            reserve.y = 8;
        }

        update_contacts(&mut world);

        assert!(world.blue_contacts.contains_key("red-reserve"));
        assert!(world.signals.contains("red_reserve_detected"));
    }
}
