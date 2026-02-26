use clap::{Parser, Subcommand};

mod commands;
mod output;

#[derive(Parser)]
#[command(
    name = "pearity",
    version,
    about = "Version control for AI execution traces",
    long_about = None
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize a new Pearity repository
    Init(commands::init::InitArgs),
    /// List runs
    Log(commands::log::LogArgs),
    /// Show details of a run
    Show(commands::show::ShowArgs),
    /// Diff two runs
    Diff(commands::diff::DiffArgs),
    /// Replay a run
    Replay(commands::replay::ReplayArgs),
    /// Manage branches
    Branch(commands::branch::BranchArgs),
    /// Promote a run to a stage
    Promote(commands::promote::PromoteArgs),
    /// Tag a run
    Tag(commands::tag::TagArgs),
    /// Export a run
    Export(commands::export::ExportArgs),
    /// Launch the local web UI
    Ui(commands::ui::UiArgs),
}

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let cli = Cli::parse();
    match cli.command {
        Commands::Init(args) => commands::init::run(args),
        Commands::Log(args) => commands::log::run(args),
        Commands::Show(args) => commands::show::run(args),
        Commands::Diff(args) => commands::diff::run(args),
        Commands::Replay(args) => commands::replay::run(args),
        Commands::Branch(args) => commands::branch::run(args),
        Commands::Promote(args) => commands::promote::run(args),
        Commands::Tag(args) => commands::tag::run(args),
        Commands::Export(args) => commands::export::run(args),
        Commands::Ui(args) => commands::ui::run(args),
    }
}
