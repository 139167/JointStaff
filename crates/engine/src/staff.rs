//! Staff planning facade: the demo pack plugged into the generic evaluator.

use crate::demo_pack::{DemoPack, demo_config};
use crate::model::World;
use crate::planning::{GeneratedCoas, evaluate};

pub fn generate_plan(base: &World) -> GeneratedCoas {
    evaluate(base, &DemoPack, &DemoPack, &demo_config())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenario::build_scenario;

    #[test]
    fn staff_generates_robust_evaluations_and_selects_one() {
        let base = build_scenario(42);
        let generated = generate_plan(&base);
        let report = &generated.report;

        assert_eq!(report.candidates.len(), 6);
        assert_eq!(
            report
                .candidates
                .iter()
                .filter(|candidate| candidate.selected)
                .count(),
            1
        );
        assert!(report.candidates[0].selected);
        assert_eq!(report.selected, generated.selected.id);

        for candidate in &report.candidates {
            assert_eq!(candidate.runs, 6, "3 red profiles x 2 seeds");
            assert_eq!(candidate.variant_scores.len(), 3);
            assert!(candidate.win_rate <= 1000);
        }

        let best = report
            .candidates
            .iter()
            .map(|candidate| candidate.robust_score)
            .max()
            .expect("scores");
        assert_eq!(report.selected_score, best);
    }

    #[test]
    fn staff_selection_is_deterministic() {
        let base = build_scenario(42);
        let a = generate_plan(&base);
        let b = generate_plan(&base);

        assert_eq!(a.selected.id, b.selected.id);
        assert_eq!(a.report.selected_score, b.report.selected_score);
        assert_eq!(a.report.candidates.len(), b.report.candidates.len());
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
