use std::path::PathBuf;
use colored::Colorize;

#[derive(clap::Args)]
pub struct ShowArgs {
    /// Run ID (or prefix)
    pub run_id: String,
    /// Show step tree
    #[arg(long)]
    pub steps: bool,
    /// Path to pearity directory
    #[arg(long, default_value = ".")]
    pub path: PathBuf,
}

pub fn run(args: ShowArgs) -> anyhow::Result<()> {
    let pearity_dir = args.path.join(".pearity");
    let run_path = pearity_dir
        .join("runs")
        .join(format!("{}.json", args.run_id));

    let resolved_path = if run_path.exists() {
        run_path
    } else {
        // Try prefix match
        let runs_dir = pearity_dir.join("runs");
        let mut found = None;
        if runs_dir.exists() {
            for entry in std::fs::read_dir(&runs_dir)? {
                let entry = entry?;
                let name = entry.file_name().to_string_lossy().into_owned();
                if name.starts_with(&args.run_id) {
                    found = Some(entry.path());
                    break;
                }
            }
        }
        found.ok_or_else(|| anyhow::anyhow!("Run not found: {}", args.run_id))?
    };

    let data = std::fs::read(&resolved_path)?;
    let run: pearity_core::Run = serde_json::from_slice(&data)?;
    crate::output::print_run_detail(&run);

    if args.steps {
        println!("\n{}", "Steps:".bold());
        for step_id in &run.steps {
            crate::output::print_step_simple(step_id.as_str(), 0);
        }
    }

    Ok(())
}
