use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process;

mod analyze;
mod error;
mod model;
mod render;

use error::AppError;

#[derive(Parser)]
#[command(name = "lityogit", version, about = "customize your git")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Print version information.
    Version,
    /// Manage themes.
    Themes {
        #[command(subcommand)]
        action: ThemeAction,
    },
    /// Analyze a GitHub user or a bundle file.
    Analyze {
        /// GitHub login to analyze (network, not in M1).
        login: Option<String>,
        /// Read a bundle from a file instead of the network.
        #[arg(long)]
        input: Option<PathBuf>,
        /// Output format.
        #[arg(long, default_value = "json")]
        format: String,
        /// Write output to a file.
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Render generated output.
    Render {
        #[command(subcommand)]
        action: RenderAction,
    },
}

#[derive(Subcommand)]
enum ThemeAction {
    /// List built-in theme ids.
    List,
    /// Show a theme's TOML.
    Show { id: String },
    /// Validate a theme file.
    Validate { file: PathBuf },
}

#[derive(Subcommand)]
enum RenderAction {
    /// Render a README.
    Readme {
        #[arg(long)]
        bundle: PathBuf,
        #[arg(long)]
        theme: String,
        #[arg(long)]
        overrides: Option<PathBuf>,
        #[arg(long)]
        base_url: Option<String>,
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long)]
        assets_dir: Option<PathBuf>,
    },
}

fn main() {
    let cli = Cli::parse();
    let code = match run(cli) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("error: {error}");
            error.exit_code()
        }
    };
    process::exit(code);
}

fn run(cli: Cli) -> Result<(), AppError> {
    match cli.command {
        Commands::Version => {
            println!("lityogit {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Commands::Themes { action } => match action {
            ThemeAction::List => {
                for id in model::theme_ids() {
                    println!("{id}");
                }
                Ok(())
            }
            ThemeAction::Show { id } => {
                let text = model::raw_theme(&id).map_err(AppError::input)?;
                print!("{text}");
                Ok(())
            }
            ThemeAction::Validate { file } => {
                let text = std::fs::read_to_string(&file).map_err(|error| {
                    AppError::input(format!(
                        "cannot read theme '{}': {}",
                        file.display(),
                        io_message(&error)
                    ))
                })?;
                let theme = model::parse_theme(&text).map_err(AppError::input)?;
                println!("ok: {}", theme.id);
                Ok(())
            }
        },
        Commands::Analyze {
            login,
            input,
            format,
            out,
        } => {
            let bundle = if let Some(path) = input {
                let text = std::fs::read_to_string(&path).map_err(|error| {
                    AppError::input(format!(
                        "cannot read input '{}': {}",
                        path.display(),
                        io_message(&error)
                    ))
                })?;
                let raw = model::RawBundle::from_json(&text).map_err(AppError::input)?;
                raw.normalize()
            } else if let Some(_login) = login {
                return Err(AppError::input(
                    "network analysis is not available in M1; use --input <bundle.json>",
                ));
            } else {
                return Err(AppError::input(
                    "analyze requires a <login> or --input <bundle.json>",
                ));
            };

            let output = if format == "text" {
                analyze::summary(&bundle)
            } else {
                bundle.to_json()
            };

            if let Some(path) = out {
                std::fs::write(&path, output).map_err(|error| {
                    AppError::output(format!(
                        "cannot write '{}': {}",
                        path.display(),
                        io_message(&error)
                    ))
                })?;
            } else {
                print!("{output}");
            }
            Ok(())
        }
        Commands::Render { action } => match action {
            RenderAction::Readme {
                bundle,
                theme,
                overrides,
                base_url,
                out,
                assets_dir,
            } => {
                let bundle_text = std::fs::read_to_string(&bundle).map_err(|error| {
                    AppError::input(format!(
                        "cannot read bundle '{}': {}",
                        bundle.display(),
                        io_message(&error)
                    ))
                })?;
                let normalized = model::RawBundle::from_json(&bundle_text)
                    .map_err(AppError::input)?
                    .normalize();
                let theme = model::raw_theme(&theme)
                    .and_then(model::parse_theme)
                    .map_err(AppError::input)?;
                let overrides = match overrides {
                    Some(path) => {
                        let text = std::fs::read_to_string(&path).map_err(|error| {
                            AppError::input(format!(
                                "cannot read overrides '{}': {}",
                                path.display(),
                                io_message(&error)
                            ))
                        })?;
                        model::Overrides::from_json(&text)?
                    }
                    None => model::Overrides::default(),
                };
                let base_url = base_url.unwrap_or_else(|| "https://lityogit.example".to_string());

                let plan = render::plan(&normalized, &theme, &overrides, &base_url, assets_dir.is_some());
                let markdown = render::markdown::render(&plan);

                if let Some(dir) = assets_dir {
                    if let Some(parent) = out.as_ref().and_then(|p| p.parent()) {
                        std::fs::create_dir_all(parent).map_err(|error| {
                            AppError::output(format!(
                                "cannot create '{}': {}",
                                parent.display(),
                                io_message(&error)
                            ))
                        })?;
                    }
                    std::fs::create_dir_all(&dir).map_err(|error| {
                        AppError::output(format!(
                            "cannot create '{}': {}",
                            dir.display(),
                            io_message(&error)
                        ))
                    })?;
                    let stats = render::svg::stats_card(&plan);
                    let languages = render::svg::languages_card(&plan);
                    std::fs::write(dir.join("stats.svg"), stats).map_err(|error| {
                        AppError::output(format!(
                            "cannot write stats.svg: {}",
                            io_message(&error)
                        ))
                    })?;
                    std::fs::write(dir.join("languages.svg"), languages).map_err(|error| {
                        AppError::output(format!(
                            "cannot write languages.svg: {}",
                            io_message(&error)
                        ))
                    })?;
                    let out_path = out.unwrap_or_else(|| PathBuf::from("README.md"));
                    std::fs::write(&out_path, markdown).map_err(|error| {
                        AppError::output(format!(
                            "cannot write '{}': {}",
                            out_path.display(),
                            io_message(&error)
                        ))
                    })?;
                } else if let Some(path) = out {
                    std::fs::write(&path, markdown).map_err(|error| {
                        AppError::output(format!(
                            "cannot write '{}': {}",
                            path.display(),
                            io_message(&error)
                        ))
                    })?;
                } else {
                    print!("{markdown}");
                }
                Ok(())
            }
        },
    }
}

fn io_message(error: &std::io::Error) -> String {
    match error.kind() {
        std::io::ErrorKind::NotFound => "file not found".to_string(),
        _ => error.to_string(),
    }
}