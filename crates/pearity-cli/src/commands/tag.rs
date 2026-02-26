use std::path::PathBuf;
use pearity_core::{RefStore, ContentHash};

#[derive(clap::Args)]
pub struct TagArgs {
    pub run_id: String,
    pub tag: String,
    #[arg(long, default_value = ".")]
    pub path: PathBuf,
}

pub fn run(args: TagArgs) -> anyhow::Result<()> {
    let pearity_dir = args.path.join(".pearity");
    let refs = RefStore::new(&pearity_dir);
    refs.set_tag(&args.tag, &ContentHash(args.run_id.clone()))?;
    let short = &args.run_id[..args.run_id.len().min(8)];
    crate::output::success(&format!("Tagged {} as '{}'", short, args.tag));
    Ok(())
}
