# LityoGit

**customize your git 🖖**

LityoGit is an independent, self-hostable developer-profile platform written in Rust. It turns
public GitHub work into a themeable profile README, a static portfolio site, and SVG cards for
stats, languages and contributions.

**Status:** M1 — CLI tool implemented. Generates themeable profile READMEs + SVG cards from GitHub data bundles.

- **Install:** `cargo install --git https://github.com/Basheer-io/lityogit`
- **Commands:** `lityogit analyze --input bundle.json`, `lityogit render readme --bundle bundle.json --theme midnight`
- **Themes:** midnight, minimal, paper, sunrise, terminal (or custom TOML)
- **Output:** Markdown README + `stats.svg` + `languages.svg`

- Product specification: [`spec/SPEC.md`](spec/SPEC.md)
- Architecture & milestones: [`PLAN.md`](PLAN.md)
- Project rules: [`spec/RULES.md`](spec/RULES.md)
- Acceptance cases: [`spec/cases/`](spec/cases/)
- **Wiki**: [Documentation & guides](https://github.com/Basheer-io/lityogit/wiki)

LityoGit is inspired by the GitHub profile-builder category, not by any specific product's source
code, branding, templates or assets.
