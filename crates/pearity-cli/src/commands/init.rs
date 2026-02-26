use std::path::PathBuf;
use pearity_core::config::PearityConfig;

#[derive(clap::Args)]
pub struct InitArgs {
    /// Directory to initialize (default: current directory)
    #[arg(default_value = ".")]
    pub path: PathBuf,
    /// Project name
    #[arg(long)]
    pub name: Option<String>,
}

pub fn run(args: InitArgs) -> anyhow::Result<()> {
    let pearity_dir = args.path.join(".pearity");
    if pearity_dir.exists() {
        anyhow::bail!("Already initialized: {:?}", pearity_dir);
    }

    // Create directory structure
    let dirs = [
        "objects",
        "runs",
        "refs/heads",
        "refs/tags",
        "refs/promotions",
        "index",
    ];
    for dir in &dirs {
        std::fs::create_dir_all(pearity_dir.join(dir))?;
    }

    let project_name = args.name.unwrap_or_else(|| {
        args.path
            .canonicalize()
            .ok()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_else(|| "my-ai-app".to_string())
    });

    PearityConfig::init_default(&pearity_dir, &project_name)?;

    crate::output::success(&format!(
        "Initialized Pearity repository in {}/.pearity/",
        args.path.display()
    ));
    Ok(())
}
