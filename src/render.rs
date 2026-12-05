use crate::model::{NormalizedBundle, Overrides, Theme};

#[derive(Debug, Clone)]
pub struct RenderPlan {
    pub base_url: String,
    pub use_relative_assets: bool,
    pub theme: Theme,
    pub bundle: NormalizedBundle,
    pub overrides: Overrides,
}

pub fn plan(
    bundle: &NormalizedBundle,
    theme: &Theme,
    overrides: &Overrides,
    base_url: &str,
    use_relative_assets: bool,
) -> RenderPlan {
    RenderPlan {
        base_url: base_url.to_string(),
        use_relative_assets,
        theme: theme.clone(),
        bundle: bundle.clone(),
        overrides: overrides.clone(),
    }
}

pub mod markdown {
    use super::*;
    use crate::render::escape::markdown_escape;

    pub fn render(plan: &RenderPlan) -> String {
        let mut out = String::new();
        let login = &plan.bundle.user.login;
        let name = markdown_escape(&plan.bundle.user.name);
        let bio = markdown_escape(&plan.bundle.user.bio);
        let tagline = if !plan.overrides.tagline.is_empty() {
            markdown_escape(&plan.overrides.tagline)
        } else {
            bio.clone()
        };

        // Header
        out.push_str(&format!("# {name}\n\n"));
        // Always print bio as tagline paragraph (unless overridden)
        let tagline = if !plan.overrides.tagline.is_empty() {
            markdown_escape(&plan.overrides.tagline)
        } else {
            bio
        };
        out.push_str(&format!("{tagline}\n\n"));

        // Meta line
        let mut meta = Vec::new();
        if !plan.bundle.user.company.is_empty() {
            meta.push(markdown_escape(&plan.bundle.user.company));
        }
        if !plan.bundle.user.location.is_empty() {
            meta.push(markdown_escape(&plan.bundle.user.location));
        }
        if !plan.bundle.user.blog.is_empty() {
            let url = &plan.bundle.user.blog;
            let host = url
                .strip_prefix("https://")
                .or_else(|| url.strip_prefix("http://"))
                .unwrap_or(url);
            meta.push(format!("[{}]({})", host, url));
        }
        if !plan.bundle.user.twitter_username.is_empty() {
            meta.push(format!(
                "[@{}](https://github.com/{})",
                plan.bundle.user.login,
                plan.bundle.user.login
            ));
        }
        if !meta.is_empty() {
            out.push_str(&format!("{}\n\n", meta.join(" · ")));
        }

        // Sections order from overrides
        let sections = if plan.overrides.sections.is_empty() {
            vec!["stats", "languages", "projects", "stack"]
        } else {
            plan.overrides
                .sections
                .iter()
                .map(|s| s.as_str())
                .collect()
        };

        for section in sections {
            match section {
                "stats" => {
                    out.push_str("## Stats\n\n");
                    let svg = if plan.use_relative_assets {
                        format!("assets/stats.svg?theme={}", plan.theme.id)
                    } else {
                        format!(
                            "{}/u/{}/card/stats.svg?theme={}",
                            plan.base_url, login, plan.theme.id
                        )
                    };
                    out.push_str(&format!(
                        "![{}'s GitHub stats]({svg})\n\n",
                        markdown_escape(&plan.bundle.user.name)
                    ));
                }
                "languages" => {
                    out.push_str("## Top languages\n\n");
                    let svg = if plan.use_relative_assets {
                        format!("assets/languages.svg?theme={}", plan.theme.id)
                    } else {
                        format!(
                            "{}/u/{}/card/languages.svg?theme={}",
                            plan.base_url, login, plan.theme.id
                        )
                    };
                    out.push_str(&format!(
                        "![{}'s top languages]({svg})\n\n",
                        markdown_escape(&plan.bundle.user.name)
                    ));
                }
                "projects" => {
                    out.push_str("## Featured projects\n\n");
                    for repo in &plan.bundle.featured_repos(&plan.overrides) {
                        out.push_str(&format!(
                            "- [{}]({}) — {} · {} · ★ {}\n",
                            markdown_escape(&repo.name),
                            markdown_escape(&repo.url),
                            markdown_escape(&repo.description),
                            markdown_escape(&repo.language),
                            repo.stars
                        ));
                    }
                    out.push('\n');
                }
                "stack" => {
                    if !plan.bundle.languages.is_empty() {
                        out.push_str("## Tech stack\n\n");
                        let langs: Vec<String> = plan
                            .bundle
                            .languages
                            .iter()
                            .map(|l| format!("`{}`", markdown_escape(&l.name)))
                            .collect();
                        out.push_str(&format!("{}  \n\n", langs.join(" · ")));
                    }
                }
                _ => {}
            }
        }

        out.push_str("---\n\n");
        out.push_str(&format!(
            "Generated with [LityoGit]({}) · customize your git 🖖\n",
            plan.base_url
        ));
        out
    }
}

pub mod svg {
    use super::*;

    pub fn stats_card(plan: &RenderPlan) -> String {
        let name = &plan.bundle.user.name;
        let stars = plan.bundle.stats.total_stars;
        let forks = plan.bundle.stats.total_forks;
        let repos = plan.bundle.stats.public_repos;
        let followers = plan.bundle.stats.followers;
        let following = plan.bundle.stats.following;

        format!(
            r#"<svg width="480" height="160" viewBox="0 0 480 160" xmlns="http://www.w3.org/2000/svg">
  <rect width="480" height="160" fill="{bg}" stroke="{border}" stroke-width="1"/>
  <text x="240" y="28" text-anchor="middle" font-family="{sans}" font-size="16" fill="{text}">{name}'s GitHub stats</text>
  <text x="120" y="60" text-anchor="middle" font-family="{mono}" font-size="14" fill="{muted}">★ {stars}</text>
  <text x="240" y="60" text-anchor="middle" font-family="{mono}" font-size="14" fill="{muted}">⟲ {forks}</text>
  <text x="360" y="60" text-anchor="middle" font-family="{mono}" font-size="14" fill="{muted}">⌘ {repos}</text>
  <text x="120" y="90" text-anchor="middle" font-family="{mono}" font-size="14" fill="{muted}">👥 {followers}</text>
  <text x="240" y="90" text-anchor="middle" font-family="{mono}" font-size="14" fill="{muted}">👤 {following}</text>
</svg>"#,
            bg = plan.theme.colors.bg,
            border = plan.theme.colors.border,
            text = plan.theme.colors.text,
            muted = plan.theme.colors.muted,
            sans = plan.theme.typography.sans,
            mono = plan.theme.typography.mono,
            name = name,
            stars = stars,
            forks = forks,
            repos = repos,
            followers = followers,
            following = following
        )
    }

    pub fn languages_card(plan: &RenderPlan) -> String {
        let name = &plan.bundle.user.name;
        let mut y = 30;
        let mut items = String::new();
        for (i, lang) in plan.bundle.languages.iter().enumerate() {
            if i > 0 {
                y += 28;
            }
            items.push_str(&format!(
                r#"  <text x="50" y="{y}" text-anchor="start" font-family="{mono}" font-size="14" fill="{text}">{name}: {percent:.1}%</text>"#,
                y = y,
                mono = plan.theme.typography.mono,
                text = plan.theme.colors.text,
                name = lang.name,
                percent = lang.percent
            ));
        }

        format!(
            r#"<svg width="480" height="180" viewBox="0 0 480 180" xmlns="http://www.w3.org/2000/svg">
  <rect width="480" height="180" fill="{bg}" stroke="{border}" stroke-width="1"/>
  <text x="240" y="28" text-anchor="middle" font-family="{sans}" font-size="16" fill="{text}">{name}'s top languages</text>
{items}
</svg>"#,
            bg = plan.theme.colors.bg,
            border = plan.theme.colors.border,
            text = plan.theme.colors.text,
            sans = plan.theme.typography.sans,
            name = name,
            items = items
        )
    }
}

mod escape {
    pub fn markdown_escape(s: &str) -> String {
        let mut out = String::with_capacity(s.len() + 16);
        for c in s.chars() {
            match c {
                '&' => out.push_str("&amp;"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '"' => out.push_str("&quot;"),
                c => out.push(c),
            }
        }
        // Markdown inline escaping
        let markdown_chars = ['\\', '`', '*', '_', '[', ']', '|', '{', '}'];
        let mut result = String::with_capacity(out.len() + 16);
        for c in out.chars() {
            if markdown_chars.contains(&c) {
                result.push('\\');
            }
            result.push(c);
        }
        result
    }
}
