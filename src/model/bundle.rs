use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use super::overrides::Overrides;

const SCHEMA: &str = "lityogit/bundle@1";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NormalizedBundle {
    pub schema: String,
    pub source: Source,
    pub user: User,
    pub repos: Vec<Repo>,
    pub languages: Vec<LanguageShare>,
    pub stats: Stats,
    pub contributions: Option<Contributions>,
    pub highlights: Highlights,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Source {
    pub kind: String,
    pub login: String,
    pub fetched_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct User {
    pub login: String,
    pub name: String,
    pub bio: String,
    pub avatar_url: String,
    pub company: String,
    pub location: String,
    pub blog: String,
    pub twitter_username: String,
    pub followers: u64,
    pub following: u64,
    pub public_repos: u64,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Repo {
    pub name: String,
    pub description: String,
    pub url: String,
    pub homepage: String,
    pub language: String,
    pub stars: u64,
    pub forks: u64,
    pub topics: Vec<String>,
    pub archived: bool,
    pub fork: bool,
    pub updated_at: String,
    pub pushed_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LanguageShare {
    pub name: String,
    pub repos: u64,
    pub percent: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Stats {
    pub total_stars: u64,
    pub total_forks: u64,
    pub public_repos: u64,
    pub followers: u64,
    pub following: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Contributions {
    pub total: u64,
    pub weeks: Vec<ContributionWeek>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContributionWeek {
    pub days: Vec<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Highlights {
    pub top_repo: String,
    pub top_language: String,
    pub most_active_year: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RawBundle {
    pub schema: String,
    pub source: Source,
    pub user: User,
    pub repos: Vec<Repo>,
    pub contributions: Option<Contributions>,
}

impl RawBundle {
    pub fn from_json(text: &str) -> Result<Self, String> {
        let bundle: Self = serde_json::from_str(text)
            .map_err(|error| format!("invalid bundle: {}", serde_message(&error)))?;
        if bundle.schema != SCHEMA {
            return Err(format!(
                "invalid bundle: unsupported schema '{}'",
                bundle.schema
            ));
        }
        Ok(bundle)
    }

    pub fn normalize(&self) -> NormalizedBundle {
        let mut repos = self.repos.clone();
        repos.sort_by(|a, b| {
            b.stars
                .cmp(&a.stars)
                .then_with(|| a.name.cmp(&b.name))
                .then_with(|| a.url.cmp(&b.url))
        });

        let languages = language_shares(&repos);
        let stats = Stats {
            total_stars: repos.iter().map(|repo| repo.stars).sum(),
            total_forks: repos.iter().map(|repo| repo.forks).sum(),
            public_repos: self.user.public_repos,
            followers: self.user.followers,
            following: self.user.following,
        };
        let highlights = Highlights {
            top_repo: repos
                .first()
                .map(|repo| repo.name.clone())
                .unwrap_or_default(),
            top_language: languages
                .first()
                .map(|language| language.name.clone())
                .unwrap_or_default(),
            most_active_year: most_active_year(&repos),
        };

        NormalizedBundle {
            schema: SCHEMA.to_string(),
            source: self.source.clone(),
            user: self.user.clone(),
            repos,
            languages,
            stats,
            contributions: self.contributions.clone(),
            highlights,
        }
    }
}

impl NormalizedBundle {
    pub fn from_json(text: &str) -> Result<Self, String> {
        let bundle: Self = serde_json::from_str(text)
            .map_err(|error| format!("invalid bundle: {}", serde_message(&error)))?;
        if bundle.schema != SCHEMA {
            return Err(format!(
                "invalid bundle: unsupported schema '{}'",
                bundle.schema
            ));
        }
        Ok(bundle)
    }

    pub fn featured_repos(&self, overrides: &Overrides) -> Vec<&Repo> {
        let mut repos: Vec<&Repo> = self
            .repos
            .iter()
            .filter(|repo| !repo.archived && !repo.fork)
            .filter(|repo| !overrides.hidden_repos.iter().any(|name| name == &repo.name))
            .collect();
        repos.sort_by(|a, b| {
            b.stars
                .cmp(&a.stars)
                .then_with(|| a.name.cmp(&b.name))
                .then_with(|| a.url.cmp(&b.url))
        });
        repos.truncate(3);
        repos
    }

    pub fn to_json(&self) -> String {
        let mut json = serde_json::to_string_pretty(self).expect("normalized bundle must serialize");
        json.push('\n');
        json
    }
}

fn language_shares(repos: &[Repo]) -> Vec<LanguageShare> {
    let mut counts: BTreeMap<String, u64> = BTreeMap::new();
    for repo in repos {
        if repo.language.is_empty() {
            continue;
        }
        *counts.entry(repo.language.clone()).or_default() += 1;
    }
    let total: u64 = counts.values().sum();
    let mut shares: Vec<LanguageShare> = counts
        .into_iter()
        .map(|(name, repos)| LanguageShare {
            percent: if total == 0 {
                0.0
            } else {
                (repos as f64 / total as f64) * 100.0
            },
            name,
            repos,
        })
        .collect();
    shares.sort_by(|a, b| {
        b.percent
            .partial_cmp(&a.percent)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.name.cmp(&b.name))
    });
    shares
}

fn most_active_year(repos: &[Repo]) -> u32 {
    repos
        .iter()
        .filter_map(|repo| repo.pushed_at.get(..4))
        .filter_map(|year| year.parse::<u32>().ok())
        .max()
        .unwrap_or(0)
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

impl fmt::Display for NormalizedBundle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_json())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../../spec/cases/fixtures/bundle.json");

    #[test]
    fn normalizes_fixture_deterministically() {
        let raw = RawBundle::from_json(FIXTURE).expect("fixture must parse");
        let normalized = raw.normalize();
        let expected = include_str!("../../spec/cases/analyze-fixture.stdout");
        assert_eq!(normalized.to_json(), expected);
    }

    #[test]
    fn empty_language_shares_are_zero() {
        let raw = RawBundle::from_json(FIXTURE).expect("fixture must parse");
        let mut normalized = raw.normalize();
        normalized.repos.clear();
        let shares = language_shares(&normalized.repos);
        assert!(shares.is_empty());
    }
}