use crate::error::AppError;
use crate::model::theme::Theme;

const BUILTINS: &[(&str, &str)] = &[
    (
        "midnight",
        include_str!("../assets/themes/midnight.toml"),
    ),
    (
        "dracula",
        include_str!("../assets/themes/dracula.toml"),
    ),
    ("minimal", include_str!("../assets/themes/minimal.toml")),
    ("paper", include_str!("../assets/themes/paper.toml")),
    ("sunrise", include_str!("../assets/themes/sunrise.toml")),
    ("terminal", include_str!("../assets/themes/terminal.toml")),
];

pub fn list() -> Vec<&'static str> {
    let mut ids: Vec<&'static str> = BUILTINS.iter().map(|(id, _)| *id).collect();
    ids.sort_unstable();
    ids
}

pub fn raw(id: &str) -> Result<&'static str, AppError> {
    BUILTINS
        .iter()
        .find(|(name, _)| *name == id)
        .map(|(_, text)| *text)
        .ok_or_else(|| {
            AppError::input(format!(
                "unknown theme '{}' (available: {})",
                id,
                list().join(", ")
            ))
        })
}

pub fn load(id: &str) -> Result<Theme, AppError> {
    let text = raw(id)?;
    parse(text)
}

pub fn parse(text: &str) -> Result<Theme, AppError> {
    let theme: Theme = toml::from_str(text)
        .map_err(|error| AppError::input(format!("invalid theme: {}", clean(error))))?;
    theme
        .validate()
        .map_err(|error| AppError::input(format!("invalid theme: {error}")))?;
    Ok(theme)
}

fn clean(error: toml::de::Error) -> String {
    error.message().trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_ids_are_sorted_and_unique() {
        let ids = list();
        let mut sorted = ids.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(ids, sorted);
        assert_eq!(ids.len(), 6);
    }

    #[test]
    fn every_builtin_theme_validates() {
        for id in list() {
            let theme = load(id).expect("built-in theme must validate");
            assert_eq!(theme.id, id);
        }
    }

    #[test]
    fn unknown_theme_lists_available_ids() {
        let error = raw("nope").expect_err("must reject unknown theme");
        assert_eq!(
            error.to_string(),
            "unknown theme 'nope' (available: dracula, midnight, minimal, paper, sunrise, terminal)"
        );
    }
}
