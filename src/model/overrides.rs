use std::fmt;

use serde::{Deserialize, Serialize};

use crate::error::AppError;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Overrides {
    pub schema: String,
    pub tagline: String,
    pub hidden_repos: Vec<String>,
    pub sections: Vec<String>,
}

const SCHEMA: &str = "lityogit/overrides@1";

impl Overrides {
    pub fn from_json(text: &str) -> Result<Self, AppError> {
        let overrides: Self = serde_json::from_str(text)
            .map_err(|error| AppError::input(format!("invalid overrides: {}", serde_message(&error))))?;
        if overrides.schema != SCHEMA {
            return Err(AppError::input(format!(
                "invalid overrides: unsupported schema '{}'",
                overrides.schema
            )));
        }
        Ok(overrides)
    }
}

impl Default for Overrides {
    fn default() -> Self {
        Self {
            schema: SCHEMA.to_string(),
            tagline: String::new(),
            hidden_repos: Vec::new(),
            sections: Vec::new(),
        }
    }
}

impl fmt::Display for Overrides {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut json = serde_json::to_string_pretty(self)
            .expect("overrides must serialize");
        json.push('\n');
        f.write_str(&json)
    }
}

fn serde_message(error: &serde_json::Error) -> String {
    if error.is_data() {
        if let Some(field) = error
            .to_string()
            .split("missing field `")
            .nth(1)
            .and_then(|rest| rest.split('`').next())
        {
            return format!("missing field '{field}'");
        }
    }
    error.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_overrides_have_empty_sections_and_hidden_repos() {
        let overrides = Overrides::default();
        assert!(overrides.sections.is_empty());
        assert!(overrides.hidden_repos.is_empty());
    }

    #[test]
    fn invalid_schema_is_rejected() {
        let error = Overrides::from_json(
            "{\"schema\": \"lityogit/overrides@0\", \"tagline\": \"x\", \"hidden_repos\": [], \"sections\": []}",
        )
        .expect_err("unsupported schema must be rejected");
        assert!(
            error.to_string().contains("invalid overrides: unsupported schema"),
            "unexpected error: {error}"
        );
    }
}
