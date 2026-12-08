//! Domain-agnostic COA evaluation framework.
//!
//! A domain pack provides:
//! - a `CoaGenerator` (tactical options/templates -> candidate plans);
//! - a `ScenarioFactory` (seed + red profile -> a fresh world).
//!
//! The framework runs every candidate against every red variant and seed,
//! aggregates the results and selects a robust plan. It contains no unit IDs,
//! no coordinates and no domain-specific tactics.

use crate::model::*;
use crate::plan::Plan;
use crate::scenario::apply_plan;
use crate::tick::step_world;

#[derive(Clone, Debug)]
pub struct CoaCandidate {
    pub id: String,
    pub name: String,
    pub description: String,
    pub plan: Plan,
}

#[derive(Clone, Debug)]
pub struct RedVariant {
    pub id: String,
    pub name: String,
    pub profile: RedProfile,
}

#[derive(Clone, Debug)]
pub struct ScoreWeights {
    pub expected: i32,
    pub worst: i32,
}

pub struct EvaluationConfig {
    pub seeds: Vec<u64>,
    pub variants: Vec<RedVariant>,
    pub max_ticks: u32,
    pub weights: ScoreWeights,
}

pub trait CoaGenerator {
    fn generate(&self, world: &World) -> Vec<CoaCandidate>;
}

pub trait ScenarioFactory {
    fn build(&self, seed: u64, profile: &RedProfile) -> World;
}

pub struct GeneratedCoas {
    pub selected: Plan,
    pub report: CoaReport,
    pub plans: Vec<Plan>,
}

struct RunMetrics {
    score: i32,
    winner: Option<Side>,
    blue_losses: u32,
    red_losses: u32,
}

struct CandidateAggregate {
    candidate: CoaCandidate,
    robust: i32,
    win_rate: u32,
    worst: i32,
    blue_losses: u32,
    red_losses: u32,
    runs: usize,
    conflicts: usize,
    variant_scores: Vec<CoaVariantScore>,
}

struct VariantAggregate {
    variant: RedVariant,
    runs: usize,
    wins: usize,
    score_sum: i64,
    worst: i32,
    blue_loss_sum: u32,
    red_loss_sum: u32,
}

impl VariantAggregate {
    fn new(variant: &RedVariant) -> Self {
        Self {
            variant: variant.clone(),
            runs: 0,
            wins: 0,
            score_sum: 0,
            worst: i32::MAX,
            blue_loss_sum: 0,
            red_loss_sum: 0,
        }
    }

    fn add(&mut self, metrics: &RunMetrics) {
        self.runs += 1;
        self.score_sum += i64::from(metrics.score);
        self.worst = self.worst.min(metrics.score);
        self.blue_loss_sum += metrics.blue_losses;
        self.red_loss_sum += metrics.red_losses;
        if metrics.winner == Some(Side::Blue) {
            self.wins += 1;
        }
    }

    fn view(&self) -> CoaVariantScore {
        let runs = self.runs.max(1) as i64;
        CoaVariantScore {
            variant_id: self.variant.id.clone(),
            variant_name: self.variant.name.clone(),
            runs: self.runs,
            wins: self.wins,
            avg_score: (self.score_sum / runs) as i32,
            worst_score: self.worst,
            avg_blue_losses: self.blue_loss_sum / self.runs.max(1) as u32,
            avg_red_losses: self.red_loss_sum / self.runs.max(1) as u32,
        }
    }
}

pub fn evaluate(
    base: &World,
    generator: &dyn CoaGenerator,
    factory: &dyn ScenarioFactory,
    config: &EvaluationConfig,
) -> GeneratedCoas {
    let candidates = generator.generate(base);
    let mut scored: Vec<CandidateAggregate> = Vec::new();

    for candidate in candidates {
        let mut variant_aggregates: Vec<VariantAggregate> =
            config.variants.iter().map(VariantAggregate::new).collect();
        let mut score_sum: i64 = 0;
        let mut worst = i32::MAX;
        let mut blue_loss_sum: u32 = 0;
        let mut red_loss_sum: u32 = 0;
        let mut wins: usize = 0;
        let mut total_runs: usize = 0;
        let mut conflicts: usize = 0;

        for (variant_index, variant) in config.variants.iter().enumerate() {
            for seed in &config.seeds {
                let mut world = factory.build(*seed, &variant.profile);
                apply_plan(&mut world, &candidate.plan);
                conflicts = world
                    .plan
                    .as_ref()
                    .map(|view| view.conflicts.len())
                    .unwrap_or(0);

                for _ in 0..config.max_ticks {
                    step_world(&mut world);
                    if world.status == RunStatus::Finished {
                        break;
                    }
                }

                let winner = world.outcome.as_ref().and_then(|outcome| outcome.winner);
                let ended_at = world
                    .outcome
                    .as_ref()
                    .map(|outcome| outcome.ended_at)
                    .unwrap_or(world.tick);
                let blue_losses = destroyed_elements(&world, Side::Blue);
                let red_losses = destroyed_elements(&world, Side::Red);
                let metrics = RunMetrics {
                    score: score(winner, ended_at, blue_losses, red_losses, conflicts),
                    winner,
                    blue_losses,
                    red_losses,
                };

                total_runs += 1;
                score_sum += i64::from(metrics.score);
                worst = worst.min(metrics.score);
                blue_loss_sum += metrics.blue_losses;
                red_loss_sum += metrics.red_losses;
                if metrics.winner == Some(Side::Blue) {
                    wins += 1;
                }
                variant_aggregates[variant_index].add(&metrics);
            }
        }

        let runs = total_runs.max(1) as i64;
        let avg = (score_sum / runs) as i32;
        let robust = robust_score(avg, worst, &config.weights);
        let win_rate = (wins as u32 * 1000) / total_runs.max(1) as u32;
        let variant_scores = variant_aggregates
            .iter()
            .map(VariantAggregate::view)
            .collect();

        scored.push(CandidateAggregate {
            candidate,
            robust,
            win_rate,
            worst,
            blue_losses: blue_loss_sum / total_runs.max(1) as u32,
            red_losses: red_loss_sum / total_runs.max(1) as u32,
            runs: total_runs,
            conflicts,
            variant_scores,
        });
    }

    scored.sort_by(|a, b| {
        b.robust
            .cmp(&a.robust)
            .then_with(|| b.win_rate.cmp(&a.win_rate))
            .then_with(|| a.candidate.id.cmp(&b.candidate.id))
    });

    let mut plans = Vec::with_capacity(scored.len());
    let mut evaluations = Vec::with_capacity(scored.len());
    let mut selected_plan: Option<Plan> = None;
    let mut selected_score = 0;

    for (index, aggregate) in scored.into_iter().enumerate() {
        if index == 0 {
            selected_plan = Some(aggregate.candidate.plan.clone());
            selected_score = aggregate.robust;
        }
        plans.push(aggregate.candidate.plan.clone());
        evaluations.push(CoaEvaluation {
            id: aggregate.candidate.id,
            name: aggregate.candidate.name,
            tactic: aggregate.candidate.description,
            score: aggregate.robust,
            blue_losses: aggregate.blue_losses,
            red_losses: aggregate.red_losses,
            conflicts: aggregate.conflicts,
            selected: index == 0,
            robust_score: aggregate.robust,
            win_rate: aggregate.win_rate,
            worst_score: aggregate.worst,
            runs: aggregate.runs,
            variant_scores: aggregate.variant_scores,
        });
    }

    let selected = selected_plan.expect("at least one COA");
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

fn score(
    winner: Option<Side>,
    ended_at: u32,
    blue_losses: u32,
    red_losses: u32,
    conflicts: usize,
) -> i32 {
    let success = match winner {
        Some(Side::Blue) => 1000,
        Some(Side::Red) => -500,
        None => 0,
    };
    success + red_losses as i32 * 40
        - blue_losses as i32 * 60
        - ended_at as i32
        - conflicts as i32 * 300
}

fn robust_score(avg: i32, worst: i32, weights: &ScoreWeights) -> i32 {
    let denominator = (weights.expected + weights.worst).max(1);
    (avg * weights.expected + worst * weights.worst) / denominator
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
    use crate::plan::demo_plan;
    use crate::scenario::build_scenario_with_profile;

    struct SinglePlan;

    impl CoaGenerator for SinglePlan {
        fn generate(&self, _world: &World) -> Vec<CoaCandidate> {
            vec![CoaCandidate {
                id: "single".to_string(),
                name: "单方案".to_string(),
                description: "框架测试".to_string(),
                plan: demo_plan(),
            }]
        }
    }

    struct DemoFactory;

    impl ScenarioFactory for DemoFactory {
        fn build(&self, seed: u64, profile: &RedProfile) -> World {
            build_scenario_with_profile(seed, profile.clone())
        }
    }

    #[test]
    fn framework_evaluates_any_generator_without_domain_templates() {
        let base = build_scenario_with_profile(42, crate::scenario::default_red_profile());
        let config = EvaluationConfig {
            seeds: vec![42],
            variants: vec![RedVariant {
                id: "red-standard".to_string(),
                name: "常规".to_string(),
                profile: crate::scenario::default_red_profile(),
            }],
            max_ticks: 60,
            weights: ScoreWeights {
                expected: 6,
                worst: 4,
            },
        };

        let generated = evaluate(&base, &SinglePlan, &DemoFactory, &config);
        assert_eq!(generated.report.selected, "demo-plan");
        let candidate = &generated.report.candidates[0];
        assert_eq!(candidate.runs, 1);
        assert_eq!(candidate.variant_scores.len(), 1);
        assert!(candidate.selected);
    }
}
