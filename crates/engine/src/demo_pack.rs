//! Demo ground-combat domain pack.
//!
//! This module is deliberately the only place that knows the demo's unit IDs,
//! axes and tactical templates. The evaluation framework lives in `planning`;
//! swapping in another scenario/domain means replacing this pack.

use crate::model::*;
use crate::plan::*;
use crate::planning::{
    CoaCandidate, CoaGenerator, EvaluationConfig, RedVariant, ScenarioFactory, ScoreWeights,
};

struct Tactic {
    id: &'static str,
    name: &'static str,
    description: &'static str,
    axis_first: (i32, i32),
    axis_second: (i32, i32),
    reserve_delay: u32,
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

pub struct DemoPack;

impl CoaGenerator for DemoPack {
    fn generate(&self, _world: &World) -> Vec<CoaCandidate> {
        tactics()
            .into_iter()
            .map(|tactic| CoaCandidate {
                id: tactic.id.to_string(),
                name: tactic.name.to_string(),
                description: tactic.description.to_string(),
                plan: build_plan(&tactic),
            })
            .collect()
    }
}

impl ScenarioFactory for DemoPack {
    fn build(&self, seed: u64, profile: &RedProfile) -> World {
        crate::scenario::build_scenario_with_profile(seed, profile.clone())
    }
}

pub fn demo_config() -> EvaluationConfig {
    EvaluationConfig {
        seeds: vec![42, 7],
        variants: vec![
            RedVariant {
                id: "red-standard".to_string(),
                name: "常规防御".to_string(),
                profile: crate::scenario::default_red_profile(),
            },
            RedVariant {
                id: "red-aggressive".to_string(),
                name: "激进反冲击".to_string(),
                profile: RedProfile {
                    id: "red-aggressive".to_string(),
                    name: "激进反冲击".to_string(),
                    commit_radius: 12,
                    withdraw_ratio: 20,
                },
            },
            RedVariant {
                id: "red-cautious".to_string(),
                name: "谨慎防御".to_string(),
                profile: RedProfile {
                    id: "red-cautious".to_string(),
                    name: "谨慎防御".to_string(),
                    commit_radius: 6,
                    withdraw_ratio: 45,
                },
            },
        ],
        max_ticks: 240,
        weights: ScoreWeights {
            expected: 6,
            worst: 4,
        },
    }
}
