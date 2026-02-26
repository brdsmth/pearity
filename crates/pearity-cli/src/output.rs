use colored::Colorize;
use pearity_core::{RunIndexEntry, Run};

pub fn print_run_table(runs: &[RunIndexEntry]) {
    if runs.is_empty() {
        println!("{}", "No runs found.".dimmed());
        return;
    }
    // Header
    println!(
        "{:<16} {:<12} {:<10} {:<8} {:<8} {}",
        "RUN ID".bold(),
        "CREATED".bold(),
        "BRANCH".bold(),
        "STEPS".bold(),
        "TOKENS".bold(),
        "TAGS".bold(),
    );
    println!("{}", "-".repeat(80).dimmed());
    for run in runs {
        let id_str = run.id.as_str();
        let short_id = &id_str[..id_str.len().min(12)];
        let created = run.created_at.format("%m-%d %H:%M").to_string();
        let branch = run.branch.as_deref().unwrap_or("-");
        let tags = run.tags.join(", ");
        let tokens = if run.total_tokens > 0 {
            run.total_tokens.to_string()
        } else {
            "-".to_string()
        };
        println!(
            "{:<16} {:<12} {:<10} {:<8} {:<8} {}",
            short_id.yellow(),
            created,
            branch.cyan(),
            run.step_count,
            tokens,
            tags.dimmed(),
        );
    }
}

pub fn print_run_detail(run: &Run) {
    println!("{} {}", "Run:".bold(), run.id.as_str().yellow());
    if let Some(ref parent) = run.parent_id {
        println!("{} {}", "Parent:".bold(), parent.as_str().dimmed());
    }
    println!(
        "{} {}",
        "Created:".bold(),
        run.created_at.format("%Y-%m-%d %H:%M:%S UTC")
    );
    println!(
        "{} {}",
        "Branch:".bold(),
        run.branch.as_deref().unwrap_or("none").cyan()
    );
    println!(
        "{} {}",
        "Status:".bold(),
        format!("{:?}", run.status).to_lowercase()
    );
    println!("{} {} steps", "Steps:".bold(), run.steps.len());
    let total_tokens = run.timing.as_ref().map(|t| t.total_tokens).unwrap_or(0);
    println!("{} {} tokens", "Tokens:".bold(), total_tokens);
    if !run.tags.is_empty() {
        println!("{} {}", "Tags:".bold(), run.tags.join(", ").green());
    }
    if let Some(cost) = run.timing.as_ref().and_then(|t| t.cost_estimate_usd) {
        println!("{} ${:.4}", "Cost:".bold(), cost);
    }
}

pub fn print_step_simple(step_id: &str, indent: usize) {
    let prefix = "  ".repeat(indent);
    let short = &step_id[..step_id.len().min(12)];
    println!("{}• {}", prefix, short.yellow());
}

pub fn success(msg: &str) {
    println!("{} {}", "✓".green().bold(), msg);
}

pub fn error(msg: &str) {
    eprintln!("{} {}", "✗".red().bold(), msg);
}
