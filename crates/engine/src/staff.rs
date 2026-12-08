//! Staff planning model: generate several courses of action, wargame each one,
//! and pick the best-scoring plan. The demo scenario is only one input; the
//! generator works from the world's units, objective and terrain.

use crate::model::*;
use crate::plan::*;
use crate::scenario::apply_plan;
use crate::tick::step_world;

struct Tactic {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    axis_first: (i32, i32),
    axis_second: (i32, i32),
    reserve_delay: u32,
}

struct Metrics {
    score: i32,
    winner: Option<Side>,
    ended_at: u32,
    blue_losses: u32,
    red_losses: u32,
    conflicts: usize,
}

pub struct GeneratedCoas {
    pub selected: Plan,
    pub report: CoaReport,
    pub plans: Vec<Plan>,
}

pub fn generate_plan(base: &World) -> GeneratedCoas {
    let tactics = tactics();
    let mut candidates: Vec<(Tactic, Plan, Metrics)> = Vec::new();

    for tactic in tactics {
        let plan = build_plan(&tactic);
        let metrics = evaluate(base, &plan);
        candidates.push((tactic, plan, metrics));
    }

    candidates.sort_by(|a, b| b.2.score.cmp(&a.2.score).then_with(|| a.1.id.cmp(&b.1.id)));

    let selected_index = 0;
    let selected = candidates[selected_index].1.clone();
    let selected_score = candidates[selected_index].2.score;
    let plans: Vec<Plan> = candidates.iter().map(|(_, plan, _)| plan.clone()).collect();

    let evaluations = candidates
        .iter()
        .enumerate()
        .map(|(index, (tactic, plan, metrics))| CoaEvaluation {
            id: plan.id.clone(),
            name: tactic.name.to_string(),
            tactic: tactic.description.to_string(),
            score: metrics.score,
            winner: metrics.winner,
            ended_at: metrics.ended_at,
            blue_losses: metrics.blue_losses,
            red_losses: metrics.red_losses,
            conflicts: metrics.conflicts,
            selected: index == selected_index,
        })
        .collect();

    let report = CoaReport {
        selected: selected.id.clone(),
        selected_score,
        candidates: evaluations,
    };

    GeneratedCoas {
        selected,
        report,
        plans,
    }
}

fn tactics() -> Vec<Tactic> {
    vec![
        Tactic {
            id: "coa-direct",
            name: "正面牵制，东侧迂回",
            description: "一排正面接敌，二排从东侧绕过城镇，预备队随后投入。",
            axis_first: (18, 9),
            axis_second: (24, 10),
            reserve_delay: 45,
        },
        Tactic {
            id: "coa-north",
            name: "北侧隐蔽接近，双翼钳击",
            description: "两排分别从北侧和东侧接近，利用林地遮蔽，预备队居中。",
            axis_first: (17, 4),
            axis_second: (24, 9),
            reserve_delay: 50,
        },
        Tactic {
            id: "coa-center",
            name: "集中兵力，中央突破",
            description: "两排沿道路并肩推进，预备队紧跟，追求最短时间拿下高地。",
            axis_first: (18, 9),
            axis_second: (19, 10),
            reserve_delay: 40,
        },
        Tactic {
            id: "coa-deep",
            name: "远程迂回，断敌退路",
            description: "一排远距离绕到东南，二排从北侧施压，预备队准备扩张战果。",
            axis_first: (26, 12),
            axis_second: (17, 4),
            reserve_delay: 60,
        },
    ]
}

fn build_plan(tactic: &Tactic) -> Plan {
    let objective = (OBJECTIVE_X, OBJECTIVE_Y);
    let plan_id = tactic.id.to_string();

    let tasks = vec![
        task(
            "t1",
            "一排向展开位置机动",
            "blue-1",
            TaskKind::Move,
            Some(tactic.axis_first),
            0,
            Some(70),
            5,
            &[],
            "按选定轴线接近，避免过早暴露。",
        ),
        task(
            "t2",
            "二排向展开位置机动",
            "blue-2",
            TaskKind::Move,
            Some(tactic.axis_second),
            0,
            Some(75),
            5,
            &[],
            "与一排保持协同，形成夹击态势。",
        ),
        task(
            "t3",
            "一排突击高地",
            "blue-1",
            TaskKind::Attack,
            Some(objective),
            35,
            Some(110),
            25,
            &["t1"],
            "在二排展开后从选定方向发起冲击。",
        ),
        task(
            "t4",
            "二排协同突击",
            "blue-2",
            TaskKind::Attack,
            Some(objective),
            40,
            Some(115),
            20,
            &["t2"],
            "从另一方向压制，分散红方火力。",
        ),
        task(
            "t5",
            "一排转入防御",
            "blue-1",
            TaskKind::Defend,
            Some(objective),
            95,
            None,
            45,
            &["t3"],
            "夺占后立即加固工事，准备抗反冲击。",
        ),
        task(
            "t6",
            "二排转入防御",
            "blue-2",
            TaskKind::Defend,
            Some(objective),
            105,
            None,
            35,
            &["t4"],
            "占领反斜面，控制东南接近路。",
        ),
        task(
            "t7",
            "预备队前出",
            "blue-reserve",
            TaskKind::Move,
            Some((21, 9)),
            tactic.reserve_delay,
            None,
            20,
            &[],
            "在主攻展开后前出，准备扩张战果或抗反冲击。",
        ),
        task(
            "t8",
            "建立前进补给点",
            "blue-log",
            TaskKind::Resupply,
            Some((5, 16)),
            0,
            Some(50),
            30,
            &[],
            "在城镇西侧建立弹药与油料前送点。",
        ),
        task(
            "t9",
            "红方坚守主阵地",
            "red-1",
            TaskKind::Defend,
            Some((24, 7)),
            0,
            None,
            240,
            &[],
            "依托工事控制接近路。",
        ),
        task(
            "t10",
            "红方坚守东侧阵地",
            "red-2",
            TaskKind::Defend,
            Some((25, 12)),
            0,
            None,
            240,
            &[],
            "保持与坦克连的交叉火力。",
        ),
        task(
            "t11",
            "红方保障排待机",
            "red-log",
            TaskKind::Hold,
            Some((26, 16)),
            0,
            None,
            240,
            &[],
            "隐蔽配置，准备前送。",
        ),
    ];

    let branch = Branch {
        id: "b1".to_string(),
        name: "抗反冲击预案".to_string(),
        description: "侦察到红方预备队投入后，转入防御并投入预备队反冲击。".to_string(),
        tasks: vec![
            BranchTask {
                offset: 0,
                task: task(
                    "b1-t1",
                    "高地抗反冲击",
                    "blue-1",
                    TaskKind::Defend,
                    Some(objective),
                    0,
                    None,
                    45,
                    &[],
                    "依托已占高地工事，优先打击红方预备队。",
                ),
            },
            BranchTask {
                offset: 0,
                task: task(
                    "b1-t2",
                    "东侧侧翼阻击",
                    "blue-2",
                    TaskKind::Defend,
                    Some((21, 8)),
                    0,
                    None,
                    45,
                    &[],
                    "封住东南接近路，防止预备队从侧翼突入。",
                ),
            },
            BranchTask {
                offset: 5,
                task: task(
                    "b1-t3",
                    "预备队反冲击",
                    "blue-reserve",
                    TaskKind::Attack,
                    Some((23, 10)),
                    0,
                    None,
                    30,
                    &[],
                    "在红方预备队展开时从西侧实施短促反冲击。",
                ),
            },
            BranchTask {
                offset: 10,
                task: task(
                    "b1-t4",
                    "前送弹药",
                    "blue-log",
                    TaskKind::Resupply,
                    Some((20, 10)),
                    0,
                    None,
                    20,
                    &[],
                    "优先前送穿甲弹和反坦克弹药。",
                ),
            },
        ],
    };

    Plan {
        id: plan_id,
        version: 1,
        author: "参谋模型".to_string(),
        assumptions: vec![
            "红方主阵地仍在 3 号高地及其东侧。".to_string(),
            "蓝方保障分队可建立前进补给点。".to_string(),
        ],
        tasks,
        branches: vec![branch],
        decision_points: vec![DecisionPoint {
            id: "dp1".to_string(),
            name: "红方预备队是否投入".to_string(),
            trigger: Trigger {
                at_tick: None,
                event: Some("red_reserve_detected".to_string()),
            },
            branch_id: "b1".to_string(),
        }],
    }
}

#[allow(clippy::too_many_arguments)] // Task literals read better as positional arguments.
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

fn evaluate(base: &World, plan: &Plan) -> Metrics {
    let mut world = base.clone();
    apply_plan(&mut world, plan);

    let conflicts = world
        .plan
        .as_ref()
        .map(|view| view.conflicts.len())
        .unwrap_or(0);

    for _ in 0..240 {
        step_world(&mut world);
        if world.status == RunStatus::Finished {
            break;
        }
    }

    let blue_losses = destroyed_elements(&world, Side::Blue);
    let red_losses = destroyed_elements(&world, Side::Red);
    let winner = world.outcome.as_ref().and_then(|outcome| outcome.winner);
    let ended_at = world
        .outcome
        .as_ref()
        .map(|outcome| outcome.ended_at)
        .unwrap_or(world.tick);

    let success = match winner {
        Some(Side::Blue) => 1000,
        Some(Side::Red) => -500,
        None => 0,
    };
    let score = success + red_losses as i32 * 40
        - blue_losses as i32 * 60
        - ended_at as i32
        - conflicts as i32 * 300;

    Metrics {
        score,
        winner,
        ended_at,
        blue_losses,
        red_losses,
        conflicts,
    }
}

fn destroyed_elements(world: &World, side: Side) -> u32 {
    world
        .units
        .iter()
        .filter(|unit| unit.side == side)
        .flat_map(|unit| unit.elements.iter())
        .filter(|element| element.destroyed)
        .count() as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenario::build_scenario;

    #[test]
    fn staff_generates_multiple_coas_and_selects_one() {
        let base = build_scenario(42);
        let generated = generate_plan(&base);
        let plan = &generated.selected;
        let report = &generated.report;

        assert_eq!(report.candidates.len(), 4);
        assert_eq!(report.selected, plan.id);
        assert_eq!(
            report
                .candidates
                .iter()
                .filter(|candidate| candidate.selected)
                .count(),
            1
        );
        let best = report
            .candidates
            .iter()
            .map(|candidate| candidate.score)
            .max()
            .expect("scores");
        assert_eq!(report.selected_score, best);
    }

    #[test]
    fn staff_selection_is_deterministic() {
        let base = build_scenario(42);
        let a = generate_plan(&base);
        let b = generate_plan(&base);
        let (plan_a, report_a) = (&a.selected, &a.report);
        let (plan_b, report_b) = (&b.selected, &b.report);

        assert_eq!(plan_a.id, plan_b.id);
        assert_eq!(report_a.selected_score, report_b.selected_score);
        assert_eq!(report_a.candidates.len(), report_b.candidates.len());
    }

    #[test]
    fn generated_plan_is_applied_and_has_no_conflicts() {
        let world = crate::scenario::build_demo_world(42);
        let plan = world.plan.as_ref().expect("plan");
        assert_eq!(plan.author, "参谋模型");
        assert!(plan.conflicts.is_empty(), "{:?}", plan.conflicts);
        assert!(world.coa.is_some());
        assert!(!world.pending_commands.is_empty());
    }
}
