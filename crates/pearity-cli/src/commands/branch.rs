use std::path::PathBuf;
use pearity_core::{RefStore, ContentHash};

#[derive(clap::Args)]
pub struct BranchArgs {
    #[command(subcommand)]
    pub command: BranchCommand,
}

#[derive(clap::Subcommand)]
pub enum BranchCommand {
    /// Create a new branch pointing to a run
    Create {
        name: String,
        run_id: String,
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },
    /// List branches
    List {
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },
    /// Delete a branch
    Delete {
        name: String,
        #[arg(long, default_value = ".")]
        path: PathBuf,
    },
}

pub fn run(args: BranchArgs) -> anyhow::Result<()> {
    match args.command {
        BranchCommand::Create { name, run_id, path } => {
            let pearity_dir = path.join(".pearity");
            let refs = RefStore::new(&pearity_dir);
            refs.set_branch(&name, &ContentHash(run_id))?;
            crate::output::success(&format!("Created branch '{}'", name));
        }
        BranchCommand::List { path } => {
            let pearity_dir = path.join(".pearity");
            let refs = RefStore::new(&pearity_dir);
            let branches = refs.list_branches()?;
            if branches.is_empty() {
                println!("No branches.");
            } else {
                for b in branches {
                    println!("  {}", b);
                }
            }
        }
        BranchCommand::Delete { name, path } => {
            let pearity_dir = path.join(".pearity");
            let refs = RefStore::new(&pearity_dir);
            refs.delete(&format!("heads/{}", name))?;
            crate::output::success(&format!("Deleted branch '{}'", name));
        }
    }
    Ok(())
}
