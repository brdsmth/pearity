use std::path::PathBuf;
use pearity_core::RunIndex;

#[derive(clap::Args)]
pub struct LogArgs {
    /// Filter by branch name
    #[arg(long)]
    pub branch: Option<String>,
    /// Filter by tag
    #[arg(long)]
    pub tag: Option<String>,
    /// Show only last N runs
    #[arg(long)]
    pub last: Option<usize>,
    /// Path to pearity directory
    #[arg(long, default_value = ".")]
    pub path: PathBuf,
}

pub fn run(args: LogArgs) -> anyhow::Result<()> {
    let pearity_dir = args.path.join(".pearity");
    if !pearity_dir.exists() {
        anyhow::bail!("Not a Pearity repository. Run `pearity init` first.");
    }
    let index = RunIndex::new(&pearity_dir);

    // Apply filters in sequence
    let runs = if let Some(ref branch) = args.branch {
        let mut result = index.filter_by_branch(branch)?;
        if let Some(n) = args.last {
            let len = result.len();
            if n < len {
                result = result.into_iter().skip(len - n).collect();
            }
        }
        result
    } else if let Some(ref tag) = args.tag {
        let mut result = index.filter_by_tag(tag)?;
        if let Some(n) = args.last {
            let len = result.len();
            if n < len {
                result = result.into_iter().skip(len - n).collect();
            }
        }
        result
    } else if let Some(n) = args.last {
        index.last_n(n)?
    } else {
        index.list_all()?
    };

    crate::output::print_run_table(&runs);
    Ok(())
}
