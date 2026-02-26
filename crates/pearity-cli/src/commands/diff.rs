use std::path::PathBuf;
use pearity_core::diff;
use colored::Colorize;

#[derive(clap::Args)]
pub struct DiffArgs {
    pub run_a: String,
    pub run_b: String,
    /// Show only summary
    #[arg(long)]
    pub summary: bool,
    #[arg(long, default_value = ".")]
    pub path: PathBuf,
}

pub fn run(args: DiffArgs) -> anyhow::Result<()> {
    let pearity_dir = args.path.join(".pearity");

    let load_run = |id: &str| -> anyhow::Result<pearity_core::Run> {
        let runs_dir = pearity_dir.join("runs");
        let exact = runs_dir.join(format!("{}.json", id));
        let path = if exact.exists() {
            exact
        } else {
            let mut found = None;
            for entry in std::fs::read_dir(&runs_dir)? {
                let entry = entry?;
                let name = entry.file_name().to_string_lossy().into_owned();
                if name.ends_with(".json") && !name.contains(".step.") && name.starts_with(id) {
                    found = Some(entry.path());
                    break;
                }
            }
            found.ok_or_else(|| anyhow::anyhow!("Run not found: {}", id))?
        };
        let data = std::fs::read(&path)?;
        Ok(serde_json::from_slice(&data)?)
    };

    let run_a = load_run(&args.run_a)?;
    let run_b = load_run(&args.run_b)?;
    let diff_result = diff::diff_runs(&run_a, &run_b);

    let s = &diff_result.summary;
    println!("{}", "Diff Summary".bold());

    let a_short = &args.run_a[..args.run_a.len().min(8)];
    let b_short = &args.run_b[..args.run_b.len().min(8)];
    println!("  {} → {}", a_short.yellow(), b_short.yellow());

    println!(
        "  Steps: +{} -{} ~{} ={}",
        s.steps_added.to_string().green(),
        s.steps_removed.to_string().red(),
        s.steps_modified.to_string().yellow(),
        s.steps_unchanged,
    );

    if s.total_token_delta != 0 {
        let delta_str = if s.total_token_delta > 0 {
            format!("+{}", s.total_token_delta).green().to_string()
        } else {
            s.total_token_delta.to_string().red().to_string()
        };
        println!("  Token delta: {}", delta_str);
    }
    println!("  {}", s.description);

    if !args.summary {
        // Show input diff
        if diff_result.input_diff.changed {
            println!("\n{}", "Input Changes:".bold());
            for op in &diff_result.input_diff.ops {
                println!("  {:?} {}: {:?}", op.op, op.path, op.value);
            }
        }
    }

    Ok(())
}
