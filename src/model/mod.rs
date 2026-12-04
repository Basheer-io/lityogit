mod bundle;
mod overrides;
mod theme;

pub use bundle::NormalizedBundle;
pub use bundle::RawBundle;
pub use overrides::Overrides;
pub use theme::Theme;

pub fn theme_ids() -> Vec<&'static str> {
    vec!["midnight", "minimal", "paper", "sunrise", "terminal"]
}

pub fn raw_theme(id: &str) -> Result<&'static str, String> {
    match id {
        "midnight" => Ok(include_str!("../../assets/themes/midnight.toml")),
        "minimal" => Ok(include_str!("../../assets/themes/minimal.toml")),
        "paper" => Ok(include_str!("../../assets/themes/paper.toml")),
        "sunrise" => Ok(include_str!("../../assets/themes/sunrise.toml")),
        "terminal" => Ok(include_str!("../../assets/themes/terminal.toml")),
        other => Err(format!(
            "unknown theme '{other}' (available: midnight, minimal, paper, sunrise, terminal)"
        )),
    }
}

pub fn parse_theme(text: &str) -> Result<Theme, String> {
    let theme: Theme = toml::from_str(text).map_err(|e| format!("invalid theme: {}", e.message()))?;
    theme.validate()?;
    Ok(theme)
}
