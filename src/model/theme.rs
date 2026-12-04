use serde::{Deserialize, Serialize};

const SCHEMA: &str = "lityogit/theme@1";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Theme {
    pub schema: String,
    pub id: String,
    pub name: String,
    pub author: String,
    pub mode: Mode,
    pub colors: Colors,
    pub typography: Typography,
    pub shape: Shape,
    pub layout: Layout,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Light,
    Dark,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Colors {
    pub bg: String,
    pub surface: String,
    pub text: String,
    pub muted: String,
    pub accent: String,
    pub accent_text: String,
    pub border: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Typography {
    pub sans: String,
    pub mono: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Shape {
    pub radius: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Layout {
    pub readme_width: u16,
    pub portfolio: PortfolioLayout,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PortfolioLayout {
    Cards,
    Terminal,
    Minimal,
}

impl Theme {
    pub fn validate(&self) -> Result<(), String> {
        if self.schema != SCHEMA {
            return Err(format!("unsupported schema '{}'", self.schema));
        }
        if !valid_id(&self.id) {
            return Err("id must match [a-z0-9-]{2,32}".to_string());
        }
        if self.name.is_empty() || self.name.len() > 80 {
            return Err("name must be 1-80 characters".to_string());
        }
        if self.author.is_empty() || self.author.len() > 80 {
            return Err("author must be 1-80 characters".to_string());
        }
        self.validate_colors()?;
        self.validate_typography()?;
        if self.shape.radius > 32 {
            return Err("shape.radius must be 0-32".to_string());
        }
        if !(600..=1200).contains(&self.layout.readme_width) {
            return Err("layout.readme_width must be 600-1200".to_string());
        }
        Ok(())
    }

    fn validate_colors(&self) -> Result<(), String> {
        for (name, value) in [
            ("colors.bg", &self.colors.bg),
            ("colors.surface", &self.colors.surface),
            ("colors.text", &self.colors.text),
            ("colors.muted", &self.colors.muted),
            ("colors.accent", &self.colors.accent),
            ("colors.accent_text", &self.colors.accent_text),
            ("colors.border", &self.colors.border),
        ] {
            if !is_hex_color(value) {
                return Err(format!("{name} must be #rrggbb"));
            }
        }
        Ok(())
    }

    fn validate_typography(&self) -> Result<(), String> {
        for (name, value) in [
            ("typography.sans", &self.typography.sans),
            ("typography.mono", &self.typography.mono),
        ] {
            if !is_safe_font(value) {
                return Err(format!("{name} contains invalid characters"));
            }
        }
        Ok(())
    }
}

fn valid_id(id: &str) -> bool {
    let len = id.len();
    (2..=32).contains(&len) && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn is_hex_color(value: &str) -> bool {
    let Some(rest) = value.strip_prefix('#') else {
        return false;
    };
    rest.len() == 6 && rest.chars().all(|c| c.is_ascii_hexdigit())
}

fn is_safe_font(value: &str) -> bool {
    !value.is_empty()
        && value.chars().all(|c| {
            c.is_ascii_alphanumeric()
                || matches!(c, ' ' | ',' | '.' | '\'' | '"' | '-' | '_')
        })
        && !value.contains(';')
        && !value.contains('{')
        && !value.contains('}')
        && !value.contains('<')
        && !value.contains('>')
        && !value.contains('@')
        && !value.contains("url(")
        && !value.contains("expression(")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minimal_theme_validates() {
        let toml = include_str!("../../assets/themes/minimal.toml");
        let theme: Theme = toml::from_str(toml).expect("minimal.toml must parse");
        theme.validate().expect("minimal theme must validate");
    }

    #[test]
    fn bad_color_is_rejected() {
        let toml = include_str!("../../spec/cases/fixtures/bad-theme.toml");
        let theme: Theme = toml::from_str(toml).expect("bad-theme.toml must parse");
        let error = theme.validate().expect_err("bad color must fail");
        assert_error_contains(&error, "colors.bg must be #rrggbb");
    }

    fn assert_error_contains(error: &str, needle: &str) {
        assert!(error.contains(needle), "expected {needle:?} in {error:?}");
    }
}
