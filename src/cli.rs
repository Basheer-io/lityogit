use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(name = "lityogit", alias = "lyg", version, about = "Customize your git")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Work with built-in and user themes.
    Themes {
        #[command(subcommand)]
        command: ThemesCommand,
    },
    /// Normalize a bundle or fetch a public GitHub profile.
    Analyze(AnalyzeArgs),
    /// Render profile output.
    Render {
        #[command(subcommand)]
        command: RenderCommand,
    },
}

#[derive(Debug, Subcommand)]
pub enum ThemesCommand {
    /// List built-in theme ids.
    List,
    /// Print one built-in theme as TOML.
    Show { id: String },
    /// Validate a theme TOML file.
    Validate { file: PathBuf },
}

#[derive(Debug, Args)]
pub struct AnalyzeArgs {
    /// Read a bundle instead of calling GitHub.
    #[arg(long)]
    pub input: Option<PathBuf>,
    /// Output format.
    #[arg(long, value_enum, default_value_t = AnalyzeFormat::Json)]
    pub format: AnalyzeFormat,
    /// Write output to a file instead of stdout.
    #[arg(long)]
    pub out: Option<PathBuf>,
    /// Public GitHub login.
    pub login: Option<String>,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum AnalyzeFormat {
    Json,
    Text,
}

#[derive(Debug, Subcommand)]
pub enum RenderCommand {
    /// Render a profile README and optional SVG cards.
    Readme(ReadmeArgs),
}

#[derive(Debug, Args)]
pub struct ReadmeArgs {
    /// Bundle JSON input.
    #[arg(long)]
    pub bundle: PathBuf,
    /// Theme id.
    #[arg(long)]
    pub theme: String,
    /// Optional overrides JSON.
    #[arg(long)]
    pub overrides: Option<PathBuf>,
    /// Public base URL for card links.
    #[arg(long)]
    pub base_url: Option<String>,
    /// Write the README to this file instead of stdout.
    #[arg(long)]
    pub out: Option<PathBuf>,
    /// Also write SVG cards into this directory and use relative links.
    #[arg(long)]
    pub assets_dir: Option<PathBuf>,
}
