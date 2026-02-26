use std::path::PathBuf;

#[derive(clap::Args)]
pub struct ExportArgs {
    pub run_id: String,
    /// Export format: json or markdown
    #[arg(long, default_value = "json")]
    pub format: String,
    #[arg(long, default_value = ".")]
    pub path: PathBuf,
}

pub fn run(args: ExportArgs) -> anyhow::Result<()> {
    let pearity_dir = args.path.join(".pearity");
    let run_path = pearity_dir
        .join("runs")
        .join(format!("{}.json", args.run_id));
    let data = std::fs::read(&run_path)?;
    let run: pearity_core::Run = serde_json::from_slice(&data)?;

    match args.format.as_str() {
        "json" => {
            println!("{}", serde_json::to_string_pretty(&run)?);
        }
        "markdown" => {
            println!("# Run {}\n", run.id.as_str());
            println!(
                "**Created:** {}",
                run.created_at.format("%Y-%m-%d %H:%M:%S UTC")
            );
            println!("**Branch:** {}", run.branch.as_deref().unwrap_or("none"));
            println!("**Status:** {:?}", run.status);
            println!("**Steps:** {}", run.steps.len());
            let total_tokens = run.timing.as_ref().map(|t| t.total_tokens).unwrap_or(0);
            println!("**Tokens:** {}", total_tokens);
            if !run.tags.is_empty() {
                println!("**Tags:** {}", run.tags.join(", "));
            }
        }
        fmt => anyhow::bail!("Unknown export format: {}", fmt),
    }
    Ok(())
}
