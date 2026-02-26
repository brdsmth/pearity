use std::path::PathBuf;
use pearity_server::{ServerConfig, start_server};

#[derive(clap::Args)]
pub struct UiArgs {
    /// Port to listen on
    #[arg(long, default_value = "7700")]
    pub port: u16,
    /// Open the browser automatically
    #[arg(long, default_value = "true", action = clap::ArgAction::Set)]
    pub open: bool,
    /// Path to the project root (default: current directory)
    #[arg(long, default_value = ".")]
    pub path: PathBuf,
}

pub fn run(args: UiArgs) -> anyhow::Result<()> {
    let pearity_dir = args.path.join(".pearity");
    start_server(ServerConfig {
        pearity_dir,
        port: args.port,
        open_browser: args.open,
    })
}
