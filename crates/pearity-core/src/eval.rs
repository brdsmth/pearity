use std::collections::BTreeMap;
use crate::run::{Run, RunId};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EvalResult {
    pub name: String,
    pub passed: bool,
    pub details: String,
    pub metrics: BTreeMap<String, f64>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EvalScore {
    pub score: f64,
    pub breakdown: BTreeMap<String, f64>,
    pub details: String,
}

pub trait EvalFn: Send + Sync {
    fn name(&self) -> &str;

    fn run_assertion(&self, _run: &Run) -> Option<EvalResult> {
        None
    }

    fn run_comparison(&self, _baseline: &Run, _candidate: &Run) -> Option<EvalResult> {
        None
    }

    fn run_scoring(&self, _run: &Run) -> Option<EvalScore> {
        None
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EvalReport {
    pub suite_name: String,
    pub target_run_id: RunId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub baseline_run_id: Option<RunId>,
    pub results: Vec<EvalResult>,
    pub passed: bool,
    pub total: usize,
    pub passed_count: usize,
    pub failed_count: usize,
}

pub struct EvalSuite {
    pub name: String,
    pub evals: Vec<Box<dyn EvalFn>>,
}

impl EvalSuite {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            evals: vec![],
        }
    }

    pub fn add_eval(&mut self, eval: Box<dyn EvalFn>) {
        self.evals.push(eval);
    }

    pub fn run(&self, target: &Run, baseline: Option<&Run>) -> EvalReport {
        let mut results = Vec::new();

        for eval in &self.evals {
            // Try assertion
            if let Some(result) = eval.run_assertion(target) {
                results.push(result);
                continue;
            }

            // Try comparison
            if let Some(base) = baseline {
                if let Some(result) = eval.run_comparison(base, target) {
                    results.push(result);
                    continue;
                }
            }

            // Try scoring
            if let Some(score) = eval.run_scoring(target) {
                // Convert score to EvalResult — pass if score >= 0.5
                let passed = score.score >= 0.5;
                let mut metrics = score.breakdown.clone();
                metrics.insert("score".to_string(), score.score);
                results.push(EvalResult {
                    name: eval.name().to_string(),
                    passed,
                    details: score.details,
                    metrics,
                });
            }
        }

        let total = results.len();
        let passed_count = results.iter().filter(|r| r.passed).count();
        let failed_count = total - passed_count;
        let passed = failed_count == 0;

        EvalReport {
            suite_name: self.name.clone(),
            target_run_id: target.id.clone(),
            baseline_run_id: baseline.map(|b| b.id.clone()),
            results,
            passed,
            total,
            passed_count,
            failed_count,
        }
    }
}

// Built-in evals

pub struct TokenBudgetEval {
    pub max_tokens: u64,
}

impl EvalFn for TokenBudgetEval {
    fn name(&self) -> &str {
        "token_budget"
    }

    fn run_assertion(&self, run: &Run) -> Option<EvalResult> {
        let total_tokens = run
            .timing
            .as_ref()
            .map(|t| t.total_tokens)
            .unwrap_or(0);

        let passed = total_tokens <= self.max_tokens;
        let details = format!(
            "Token usage: {} / {} ({})",
            total_tokens,
            self.max_tokens,
            if passed { "within budget" } else { "over budget" }
        );

        let mut metrics = BTreeMap::new();
        metrics.insert("total_tokens".to_string(), total_tokens as f64);
        metrics.insert("max_tokens".to_string(), self.max_tokens as f64);
        metrics.insert(
            "utilization".to_string(),
            if self.max_tokens > 0 {
                total_tokens as f64 / self.max_tokens as f64
            } else {
                0.0
            },
        );

        Some(EvalResult {
            name: self.name().to_string(),
            passed,
            details,
            metrics,
        })
    }
}

pub struct StepCountEval {
    pub max_steps: usize,
}

impl EvalFn for StepCountEval {
    fn name(&self) -> &str {
        "step_count"
    }

    fn run_assertion(&self, run: &Run) -> Option<EvalResult> {
        let step_count = run.steps.len();
        let passed = step_count <= self.max_steps;
        let details = format!(
            "Step count: {} / {} ({})",
            step_count,
            self.max_steps,
            if passed { "within limit" } else { "over limit" }
        );

        let mut metrics = BTreeMap::new();
        metrics.insert("step_count".to_string(), step_count as f64);
        metrics.insert("max_steps".to_string(), self.max_steps as f64);

        Some(EvalResult {
            name: self.name().to_string(),
            passed,
            details,
            metrics,
        })
    }
}
