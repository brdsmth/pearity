use std::path::PathBuf;
use std::sync::Arc;
use pearity_core::{LocalStore, RefStore, replay::{ReplayEngine, ReplayConfig, ReplayMode}};

#[derive(clap::Args)]
pub struct ReplayArgs {
    pub run_id: String,
    /// Use frozen replay (no API calls)
    #[arg(long)]
    pub frozen: bool,
    /// Use live replay (re-execute via providers)
    #[arg(long)]
    pub live: bool,
    #[arg(long, default_value = ".")]
    pub path: PathBuf,
}

pub fn run(args: ReplayArgs) -> anyhow::Result<()> {
    let pearity_dir = args.path.join(".pearity");
    let store = Arc::new(LocalStore::new(&pearity_dir));
    let ref_store = Arc::new(RefStore::new(&pearity_dir));
    let engine = ReplayEngine::new(store, ref_store);

    let mode = if args.live {
        ReplayMode::Live
    } else {
        ReplayMode::Frozen
    };
    let source_run_id = pearity_core::ContentHash(args.run_id.clone());

    let config = ReplayConfig {
        mode,
        source_run_id,
        re_execute_steps: None,
        config_overrides: None,
        input_overrides: None,
    };

    let new_run = engine.replay_frozen(&config)?;

    // Save the new run manifest
    let run_path = pearity_dir
        .join("runs")
        .join(format!("{}.json", new_run.id.as_str()));
    std::fs::create_dir_all(run_path.parent().unwrap())?;
    std::fs::write(&run_path, serde_json::to_vec_pretty(&new_run)?)?;

    let old_short = &args.run_id[..args.run_id.len().min(8)];
    let new_id_str = new_run.id.as_str();
    let new_short = &new_id_str[..new_id_str.len().min(8)];
    crate::output::success(&format!(
        "Replayed run {} → new run {}",
        old_short, new_short
    ));
    Ok(())
}
