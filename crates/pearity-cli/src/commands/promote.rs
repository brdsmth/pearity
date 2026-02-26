use std::path::PathBuf;
use std::sync::Arc;
use pearity_core::{LocalStore, RefStore, ContentHash, promote::PromotionEngine};

#[derive(clap::Args)]
pub struct PromoteArgs {
    pub run_id: String,
    pub stage: String,
    #[arg(long, default_value = ".")]
    pub path: PathBuf,
}

pub fn run(args: PromoteArgs) -> anyhow::Result<()> {
    let pearity_dir = args.path.join(".pearity");
    let store = Arc::new(LocalStore::new(&pearity_dir));
    let ref_store = Arc::new(RefStore::new(&pearity_dir));
    let engine = PromotionEngine::new(store, ref_store, pearity_dir.clone());
    engine.promote(&ContentHash(args.run_id.clone()), &args.stage)?;
    let short = &args.run_id[..args.run_id.len().min(8)];
    crate::output::success(&format!("Promoted {} to '{}'", short, args.stage));
    Ok(())
}
