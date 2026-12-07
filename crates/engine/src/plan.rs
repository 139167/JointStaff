use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap};

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::model::{MAP_H, MAP_W, OrderKind, ScheduledCommand, Terrain, World};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TaskKind {
    Move,
    Attack,
    Defend,
    Recon,
    Resupply,
    Hold,
}

#[derive(Clone, Debug)]
pub struct Task {
    pub id: String,
    pub name: String,
    pub unit_id: String,
    pub kind: TaskKind,
    pub objective: Option<(i32, i32)>,
    pub earliest: u32,
    pub latest: Option<u32>,
    pub duration: u32,
    pub depends_on: Vec<String>,
    pub rationale: String,
}

#[derive(Clone, Debug)]
pub struct Plan {
    pub id: String,
    pub version: u32,
    pub author: String,
    pub tasks: Vec<Task>,
    pub assumptions: Vec<String>,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanPoint {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleEntry {
    pub task_id: String,
    pub task_name: String,
    pub unit_id: String,
    pub unit_name: String,
    pub kind: TaskKind,
    pub start: u32,
    pub end: u32,
    pub duration: u32,
    pub slack: Option<u32>,
    pub distance: u32,
    pub travel_time: u32,
    pub fuel: u32,
    pub binding: Vec<String>,
    pub rationale: String,
    pub depends_on: Vec<String>,
    pub objective: Option<PlanPoint>,
    pub route: Vec<PlanPoint>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanConflict {
    pub kind: String,
    pub task_ids: Vec<String>,
    pub message: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanView {
    pub id: String,
    pub version: u32,
    pub author: String,
    pub hash: String,
    pub total_tasks: usize,
    pub scheduled_tasks: usize,
    pub assumptions: Vec<String>,
    pub entries: Vec<ScheduleEntry>,
    pub conflicts: Vec<PlanConflict>,
}

#[derive(Clone, Debug)]
pub struct CompiledPlan {
    pub id: String,
    pub version: u32,
    pub author: String,
    pub hash: String,
    pub entries: Vec<ScheduleEntry>,
    pub conflicts: Vec<PlanConflict>,
    pub commands: Vec<ScheduledCommand>,
    pub total_tasks: usize,
    pub assumptions: Vec<String>,
}

impl CompiledPlan {
    pub fn view(&self) -> PlanView {
        PlanView {
            id: self.id.clone(),
            version: self.version,
            author: self.author.clone(),
            hash: self.hash.clone(),
            total_tasks: self.total_tasks,
            scheduled_tasks: self.entries.len(),
            assumptions: self.assumptions.clone(),
            entries: self.entries.clone(),
            conflicts: self.conflicts.clone(),
        }
    }
}

struct Calendar {
    available: u32,
    position: (i32, i32),
    unit_name: String,
}

pub fn demo_plan() -> Plan {
    Plan {
        id: "demo-plan".to_string(),
        version: 1,
        author: "导调组".to_string(),
        assumptions: vec![
            "红方主阵地仍在 3 号高地及其东侧。".to_string(),
            "蓝方保障分队可在 45 分钟内建立前进补给点。".to_string(),
        ],
        tasks: vec![
            task(
                "t1",
                "向高地东侧机动",
                "blue-1",
                TaskKind::Move,
                Some((20, 7)),
                0,
                Some(60),
                5,
                &[],
                "沿道路隐蔽接近，避免过早暴露。",
            ),
            task(
                "t2",
                "夺取 3 号高地",
                "blue-1",
                TaskKind::Attack,
                Some((22, 6)),
                35,
                Some(95),
                25,
                &["t1"],
                "在炮火准备后从东南侧发起冲击。",
            ),
            task(
                "t3",
                "高地转入防御",
                "blue-1",
                TaskKind::Defend,
                Some((22, 6)),
                90,
                None,
                30,
                &["t2"],
                "夺占后立即加固工事，准备抗反冲击。",
            ),
            task(
                "t4",
                "向东侧高地机动",
                "blue-2",
                TaskKind::Move,
                Some((19, 9)),
                0,
                Some(65),
                5,
                &[],
                "沿城镇北缘接近，保持与坦克排的协同。",
            ),
            task(
                "t5",
                "协同夺取高地",
                "blue-2",
                TaskKind::Attack,
                Some((22, 6)),
                55,
                Some(105),
                20,
                &["t4"],
                "从东北侧压制，配合坦克排冲击。",
            ),
            task(
                "t6",
                "高地东侧防御",
                "blue-2",
                TaskKind::Defend,
                Some((22, 6)),
                100,
                None,
                20,
                &["t5"],
                "占领反斜面，防止红方预备队反击。",
            ),
            task(
                "t7",
                "建立前进补给点",
                "blue-log",
                TaskKind::Resupply,
                Some((5, 16)),
                0,
                Some(45),
                30,
                &[],
                "在城镇西侧建立弹药与油料前送点。",
            ),
            task(
                "t8",
                "坚守主阵地",
                "red-1",
                TaskKind::Defend,
                Some((24, 7)),
                0,
                None,
                120,
                &[],
                "依托高地东侧工事，控制接近路。",
            ),
            task(
                "t9",
                "坚守东侧阵地",
                "red-2",
                TaskKind::Defend,
                Some((25, 12)),
                0,
                None,
                120,
                &[],
                "保持与坦克连的交叉火力。",
            ),
            task(
                "t10",
                "保障排隐蔽待机",
                "red-log",
                TaskKind::Hold,
                Some((26, 16)),
                0,
                None,
                120,
                &[],
                "隐蔽配置，准备前送弹药。",
            ),
        ],
    }
}

#[allow(clippy::too_many_arguments)] // Scenario literals read better as positional arguments.
fn task(
    id: &str,
    name: &str,
    unit_id: &str,
    kind: TaskKind,
    objective: Option<(i32, i32)>,
    earliest: u32,
    latest: Option<u32>,
    duration: u32,
    depends_on: &[&str],
    rationale: &str,
) -> Task {
    Task {
        id: id.to_string(),
        name: name.to_string(),
        unit_id: unit_id.to_string(),
        kind,
        objective,
        earliest,
        latest,
        duration,
        depends_on: depends_on.iter().map(|dep| dep.to_string()).collect(),
        rationale: rationale.to_string(),
    }
}

pub fn compile_demo(world: &World) -> CompiledPlan {
    compile(&demo_plan(), world)
}

pub fn compile(plan: &Plan, world: &World) -> CompiledPlan {
    let mut conflicts = Vec::new();
    let mut entries = Vec::new();
    let mut commands = Vec::new();

    let mut by_id: BTreeMap<String, &Task> = BTreeMap::new();
    for task in &plan.tasks {
        if by_id.insert(task.id.clone(), task).is_some() {
            conflicts.push(PlanConflict {
                kind: "duplicate_task".to_string(),
                task_ids: vec![task.id.clone()],
                message: format!("任务 {} 重复定义。", task.id),
            });
        }
    }

    let mut calendars: BTreeMap<String, Calendar> = world
        .units
        .iter()
        .map(|unit| {
            (
                unit.id.clone(),
                Calendar {
                    available: 0,
                    position: (unit.x, unit.y),
                    unit_name: unit.name.clone(),
                },
            )
        })
        .collect();

    for task in &plan.tasks {
        if !calendars.contains_key(&task.unit_id) {
            conflicts.push(PlanConflict {
                kind: "unknown_unit".to_string(),
                task_ids: vec![task.id.clone()],
                message: format!("任务 {} 指向不存在的单位 {}。", task.id, task.unit_id),
            });
        }
        if let Some((x, y)) = task.objective
            && !in_bounds(x, y)
        {
            conflicts.push(PlanConflict {
                kind: "out_of_bounds".to_string(),
                task_ids: vec![task.id.clone()],
                message: format!("任务 {} 的目标点超出地图。", task.id),
            });
        }
        if let Some(latest) = task.latest
            && task.earliest > latest
        {
            conflicts.push(PlanConflict {
                kind: "empty_window".to_string(),
                task_ids: vec![task.id.clone()],
                message: format!(
                    "任务 {} 的时间窗为空：最早 {}，最晚 {}。",
                    task.id, task.earliest, latest
                ),
            });
        }
    }

    let mut indegree: BTreeMap<String, usize> = by_id.keys().map(|id| (id.clone(), 0)).collect();
    let mut dependents: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for task in &plan.tasks {
        for dependency in &task.depends_on {
            if !by_id.contains_key(dependency) {
                conflicts.push(PlanConflict {
                    kind: "unknown_dependency".to_string(),
                    task_ids: vec![task.id.clone(), dependency.clone()],
                    message: format!("任务 {} 依赖不存在的任务 {}。", task.id, dependency),
                });
                continue;
            }
            if let Some(degree) = indegree.get_mut(&task.id) {
                *degree += 1;
            }
            dependents
                .entry(dependency.clone())
                .or_default()
                .push(task.id.clone());
        }
    }

    let mut ready: BTreeSet<String> = indegree
        .iter()
        .filter(|(_, degree)| **degree == 0)
        .map(|(id, _)| id.clone())
        .collect();
    let mut order = Vec::new();
    while let Some(id) = ready.iter().next().cloned() {
        ready.remove(&id);
        order.push(id.clone());
        if let Some(children) = dependents.get(&id) {
            for child in children {
                if let Some(degree) = indegree.get_mut(child) {
                    *degree = degree.saturating_sub(1);
                    if *degree == 0 {
                        ready.insert(child.clone());
                    }
                }
            }
        }
    }

    if order.len() < by_id.len() {
        let mut remaining: Vec<String> = by_id
            .keys()
            .filter(|id| !order.contains(id))
            .cloned()
            .collect();
        remaining.sort();
        conflicts.push(PlanConflict {
            kind: "cycle".to_string(),
            task_ids: remaining.clone(),
            message: format!("任务依赖存在环：{}。", remaining.join(" -> ")),
        });
    }

    let mut scheduled_end: BTreeMap<String, u32> = BTreeMap::new();

    for task_id in order {
        let Some(task) = by_id.get(&task_id).copied() else {
            continue;
        };
        let Some(calendar) = calendars.get_mut(&task.unit_id) else {
            continue;
        };

        let (route, distance, travel_time) = match task.objective {
            Some(goal) => match find_route(&world.terrain, calendar.position, goal) {
                Some((route, cost)) => {
                    let distance = route.len().saturating_sub(1) as u32;
                    let points = route
                        .iter()
                        .map(|(x, y)| PlanPoint { x: *x, y: *y })
                        .collect();
                    (points, distance, cost)
                }
                None => {
                    conflicts.push(PlanConflict {
                        kind: "unreachable".to_string(),
                        task_ids: vec![task.id.clone()],
                        message: format!("任务 {} 的目标点不可达或位于水域。", task.id),
                    });
                    continue;
                }
            },
            None => (Vec::new(), 0, 0),
        };

        let dependency_end = task
            .depends_on
            .iter()
            .filter_map(|dependency| scheduled_end.get(dependency).copied())
            .max()
            .unwrap_or(0);

        let start = task.earliest.max(calendar.available).max(dependency_end);
        let duration = task.duration.max(travel_time);
        let end = start + duration;
        let mut binding = Vec::new();

        if start == calendar.available && calendar.available > 0 {
            binding.push(format!("单位可用时间 {}", calendar.available));
        }
        if start == dependency_end && dependency_end > 0 {
            binding.push(format!("前置任务完成 {}", dependency_end));
        }
        if start == task.earliest {
            binding.push(format!("计划最早开始 {}", task.earliest));
        }
        if travel_time > 0 {
            binding.push(format!("路线耗时 {} 分钟", travel_time));
        }

        if let Some(latest) = task.latest
            && end > latest
        {
            conflicts.push(PlanConflict {
                kind: "late".to_string(),
                task_ids: vec![task.id.clone()],
                message: format!(
                    "任务 {} 排不下：最早可完成 {}，要求不晚于 {}。",
                    task.id, end, latest
                ),
            });
        }

        let target = task.objective.unwrap_or(calendar.position);
        let order = if target != calendar.position {
            OrderKind::Move
        } else {
            OrderKind::Hold
        };

        commands.push(ScheduledCommand {
            tick: start,
            unit_id: task.unit_id.clone(),
            order,
            target,
            task_id: task.id.clone(),
            task_name: task.name.clone(),
            plan_version: plan.version,
        });

        entries.push(ScheduleEntry {
            task_id: task.id.clone(),
            task_name: task.name.clone(),
            unit_id: task.unit_id.clone(),
            unit_name: calendar.unit_name.clone(),
            kind: task.kind,
            start,
            end,
            duration,
            slack: task.latest.map(|latest| latest.saturating_sub(end)),
            distance,
            travel_time,
            fuel: distance * 2,
            binding,
            rationale: task.rationale.clone(),
            depends_on: task.depends_on.clone(),
            objective: task.objective.map(|(x, y)| PlanPoint { x, y }),
            route,
        });

        calendar.available = end;
        calendar.position = target;
        scheduled_end.insert(task.id.clone(), end);
    }

    let hash = plan_hash(plan, &entries, &conflicts, &commands);

    CompiledPlan {
        id: plan.id.clone(),
        version: plan.version,
        author: plan.author.clone(),
        hash,
        entries,
        conflicts,
        commands,
        total_tasks: plan.tasks.len(),
        assumptions: plan.assumptions.clone(),
    }
}

fn plan_hash(
    plan: &Plan,
    entries: &[ScheduleEntry],
    conflicts: &[PlanConflict],
    commands: &[ScheduledCommand],
) -> String {
    let mut text = String::new();
    text.push_str(&format!(
        "plan:{}:{}:{}|",
        plan.id, plan.version, plan.author
    ));

    let mut tasks: Vec<&Task> = plan.tasks.iter().collect();
    tasks.sort_by(|a, b| a.id.cmp(&b.id));
    for task in tasks {
        text.push_str(&format!(
            "T:{}:{}:{}:{}:{:?}:{}:{:?}:{}:{:?}:{}:",
            task.id,
            task.unit_id,
            task.name,
            task.kind as u8,
            task.objective,
            task.earliest,
            task.latest,
            task.duration,
            task.depends_on,
            task.rationale
        ));
    }

    for entry in entries {
        text.push_str(&format!(
            "S:{}:{}:{}:{}:{}:{}:{}:",
            entry.task_id,
            entry.unit_id,
            entry.start,
            entry.end,
            entry.duration,
            entry.distance,
            entry.travel_time
        ));
    }

    for conflict in conflicts {
        text.push_str(&format!(
            "C:{}:{}:{}:|",
            conflict.kind,
            conflict.task_ids.join(","),
            conflict.message
        ));
    }

    for command in commands {
        text.push_str(&format!(
            "O:{}:{}:{:?}:{:?}:{}:{}:",
            command.tick,
            command.unit_id,
            command.order,
            command.target,
            command.task_id,
            command.plan_version
        ));
    }

    let digest = Sha256::digest(text.as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn in_bounds(x: i32, y: i32) -> bool {
    x >= 0 && y >= 0 && x < MAP_W && y < MAP_H
}

fn terrain_cost(terrain: Terrain) -> Option<u32> {
    match terrain {
        Terrain::Water => None,
        Terrain::Road | Terrain::Plain => Some(1),
        Terrain::Forest | Terrain::Hill | Terrain::Town => Some(2),
    }
}

fn find_route(
    terrain: &[Terrain],
    from: (i32, i32),
    to: (i32, i32),
) -> Option<(Vec<(i32, i32)>, u32)> {
    if !in_bounds(to.0, to.1) || !in_bounds(from.0, from.1) {
        return None;
    }
    if terrain[(to.1 * MAP_W + to.0) as usize] == Terrain::Water {
        return None;
    }
    if from == to {
        return Some((vec![from], 0));
    }

    let mut heap: BinaryHeap<(Reverse<u32>, Reverse<u32>, i32, i32)> = BinaryHeap::new();
    let mut best: HashMap<(i32, i32), u32> = HashMap::new();
    let mut came_from: HashMap<(i32, i32), (i32, i32)> = HashMap::new();
    best.insert(from, 0);
    heap.push((Reverse(0), Reverse(heuristic(from, to)), from.0, from.1));

    while let Some((Reverse(cost), _, x, y)) = heap.pop() {
        if (x, y) == to {
            let mut path = vec![to];
            let mut current = to;
            while current != from {
                current = *came_from.get(&current)?;
                path.push(current);
            }
            path.reverse();
            return Some((path, cost));
        }

        if cost > *best.get(&(x, y)).unwrap_or(&u32::MAX) {
            continue;
        }

        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (x + dx, y + dy);
            if !in_bounds(nx, ny) {
                continue;
            }
            let Some(step) = terrain_cost(terrain[(ny * MAP_W + nx) as usize]) else {
                continue;
            };
            let next_cost = cost + step;
            let entry = best.entry((nx, ny)).or_insert(u32::MAX);
            if next_cost < *entry {
                *entry = next_cost;
                came_from.insert((nx, ny), (x, y));
                heap.push((Reverse(next_cost), Reverse(heuristic((nx, ny), to)), nx, ny));
            }
        }
    }

    None
}

fn heuristic((x, y): (i32, i32), (tx, ty): (i32, i32)) -> u32 {
    (x - tx).unsigned_abs() + (y - ty).unsigned_abs()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenario::build_demo_world;

    #[test]
    fn demo_plan_compiles_without_conflicts() {
        let world = build_demo_world(42);
        let compiled = compile_demo(&world);
        assert!(compiled.conflicts.is_empty(), "{:?}", compiled.conflicts);
        assert_eq!(compiled.total_tasks, 10);
        assert_eq!(compiled.entries.len(), 10);
        assert_eq!(compiled.commands.len(), 10);
        assert!(!compiled.hash.is_empty());
    }

    #[test]
    fn compilation_is_deterministic() {
        let world = build_demo_world(42);
        let a = compile_demo(&world);
        let b = compile_demo(&world);
        assert_eq!(a.hash, b.hash);
        assert_eq!(a.entries.len(), b.entries.len());
    }

    #[test]
    fn late_task_is_reported_with_binding_constraint() {
        let world = build_demo_world(42);
        let mut plan = demo_plan();
        plan.tasks.push(task(
            "late",
            "不可能的突击",
            "blue-2",
            TaskKind::Attack,
            Some((22, 6)),
            0,
            Some(3),
            10,
            &[],
            "测试用。",
        ));
        let compiled = compile(&plan, &world);
        let conflict = compiled
            .conflicts
            .iter()
            .find(|conflict| conflict.kind == "late")
            .expect("late conflict");
        assert_eq!(conflict.task_ids, vec!["late".to_string()]);
        assert!(conflict.message.contains("排不下"));
    }

    #[test]
    fn cyclic_dependencies_are_reported() {
        let world = build_demo_world(42);
        let mut plan = demo_plan();
        plan.tasks.push(task(
            "a",
            "A",
            "blue-1",
            TaskKind::Hold,
            Some((4, 15)),
            0,
            None,
            10,
            &["b"],
            "测试用。",
        ));
        plan.tasks.push(task(
            "b",
            "B",
            "blue-1",
            TaskKind::Hold,
            Some((4, 15)),
            0,
            None,
            10,
            &["a"],
            "测试用。",
        ));
        let compiled = compile(&plan, &world);
        assert!(
            compiled
                .conflicts
                .iter()
                .any(|conflict| conflict.kind == "cycle")
        );
    }

    #[test]
    fn routes_avoid_water_and_reject_water_targets() {
        let world = build_demo_world(42);
        assert!(find_route(&world.terrain, (3, 9), (0, 9)).is_none());

        let (path, _) = find_route(&world.terrain, (3, 9), (3, 13)).expect("land route");
        assert!(path.len() > 1);
        assert!(
            path.iter()
                .all(|(x, y)| { world.terrain[(y * MAP_W + x) as usize] != Terrain::Water })
        );
    }
}
