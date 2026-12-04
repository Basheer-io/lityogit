# LityoGit

**Tagline:** customize your git 🖖

LityoGit is an independent, self-hostable developer-profile platform written in Rust. It turns a
developer's public GitHub work into a themeable profile README, a static portfolio site, and SVG
cards for stats, languages and contributions. One Rust binary provides both the web application and
a CLI for offline generation, export and automation.

LityoGit is inspired by the category of GitHub profile builders, not by any specific product's
source code, branding, templates or assets. Nothing from GitSkins is copied or reused.

## Product

### Who it is for

- Developers who want a polished GitHub profile without hand-writing Markdown and SVG.
- Maintainers, freelancers and students who want a small personal site generated from real work.
- Self-hosters who want a dependency-light alternative to hosted profile builders.
- People who care about deterministic, inspectable output they can commit to their own repos.

### Principles

- Public GitHub data by default. Private repository data is not part of v1.
- Deterministic rendering: the same bundle and theme produce byte-identical files.
- Minimal dependencies: one binary, embedded templates and assets, no Node build step.
- Themes are data, not code: validated design tokens only.
- Explicit publishing: nothing is written to GitHub without a confirmation step.
- Independent implementation, naming, copy and visual design.

## Visual identity

LityoGit should feel like an indie internet product made by developers, not a corporate SaaS
dashboard.

- Strong, expressive typography with generous spacing and clear hierarchy.
- Retro-web influence without nostalgia cosplay: visible structure, honest links and small playful
  details.
- Original themes with distinct palettes and card treatments: `midnight`, `minimal`, `paper`,
  `sunrise`, `terminal`.
- Subtle motion only where it clarifies state; respect `prefers-reduced-motion`.
- Fast, accessible, mobile-first pages with no layout shift and keyboard-friendly controls.
- Avoid generic dashboard grids, excessive gradients, glassmorphism and template-like landing pages.
- Previews are the centerpiece: the generated README, cards and portfolio should look good before
  export.

## System shape

```
GitHub REST / GraphQL
        |
        v
  github client  ->  bundle (normalized JSON)  ->  renderer  ->  README.md
        |                    |                        |          assets/*.svg
   cache + rate limit   overrides + theme             |          site/index.html
        |                                               |          site/styles.css
        v                                               v
   SQLite store  <----------------------------  web app (axum) + CLI (clap)
```

The `bundle` is the stable boundary between data collection and rendering. The CLI and the web app
use the same analysis, theme and rendering code. The web app adds sessions, persistence, OAuth and
publishing; the CLI can run entirely offline from a fixture bundle.

## Inputs

### CLI

```
lityogit --version
lityogit --help
lityogit themes list
lityogit themes show <id>
lityogit themes validate <file>
lityogit analyze <login> [--token-env <VAR>] [--max-repos <N>] [--deep] [--format json|text] [--out <FILE>]
lityogit analyze --input <bundle.json> [--format json|text] [--out <FILE>]
lityogit render readme --bundle <FILE> --theme <ID> [--overrides <FILE>] [--base-url <URL>] [--out <FILE>] [--assets-dir <DIR>]
lityogit render portfolio --bundle <FILE> --theme <ID> --out <DIR> [--overrides <FILE>]
lityogit export --bundle <FILE> --theme <ID> --out <DIR> [--format all|readme|site] [--overrides <FILE>]
lityogit serve [--bind <ADDR>] [--data-dir <DIR>] [--base-url <URL>]
```

- `analyze <login>` fetches public GitHub data. It uses `GITHUB_TOKEN`, or the variable named by
  `--token-env`, when present. Without a token it returns public profile and repository data and
  omits the contribution calendar.
- `analyze --input` reads a bundle from a file and normalizes/validates it without network access.
  It is the deterministic path used by tests and by users who want to edit data by hand.
- Language shares count each repository's primary language for non-fork repositories. `--deep`
  switches to byte counts from the per-repository languages endpoint.
- `render readme` writes Markdown to `--out` or standard output. With `--assets-dir` it also writes
  SVG cards and uses relative links; otherwise card links use `--base-url`.
- `render portfolio` writes `index.html`, `styles.css` and `assets/` to the output directory.
- `export` combines README and site output. `all` is the default.
- `serve` starts the web application. It does not print rendered output to stdout; logs go to stderr.

### Web

- Landing page with a GitHub username form.
- Anonymous profile sessions: analyze a public user, edit sections, choose a theme, preview,
  download.
- Authenticated dashboard: saved profiles, contribution data, publish actions.
- Builder forms: section toggles/order, featured repositories, tagline and bio overrides, theme.
- Publish forms: choose target (profile README repository or portfolio Pages repository), review
  the files and confirm.

### Files

- Bundle JSON: `lityogit/bundle@1` (the normalized profile data).
- Overrides JSON: `lityogit/overrides@1` (manual tagline, bio, links, featured/hidden repositories,
  section order).
- Theme TOML: `lityogit/theme@1` (validated design tokens).
- Built-in themes ship with the binary. User themes live in the data directory.
- On input, `languages`, `stats` and `highlights` may be omitted; `analyze` computes them. They are
  always present on output.

### Environment

- `GITHUB_CLIENT_ID`, `GITHUB_CLIENT_SECRET` — OAuth app credentials.
- `LITYOGIT_BASE_URL` — public base URL used in OAuth callbacks and card links.
- `LITYOGIT_DATA_DIR` — SQLite database and user themes (default `./data`).
- `LITYOGIT_SECRET_KEY` — 32-byte key for encrypting stored OAuth tokens.
- `GITHUB_TOKEN` — optional CLI token for higher rate limits and contribution data.

## Outputs

### CLI

- `themes list`: one built-in theme id per line, alphabetical, to stdout.
- `themes show <id>`: the theme TOML to stdout.
- `themes validate <file>`: `ok: <id>` to stdout on success.
- `analyze`: bundle JSON (default) or a short human-readable summary, to stdout or `--out`.
- `render readme`: `README.md` (UTF-8, LF, one trailing newline) to stdout or `--out`.
- `render portfolio`: `index.html`, `styles.css`, and `assets/*.svg` in the output directory.
- `export`: the requested combination of README, assets and site.
- All generated text is UTF-8 with LF line endings.

### Files

- `README.md` — Markdown with a header, about, stats cards, top languages, featured projects,
  tech stack, optional contributions, and a footer.
- `assets/stats.svg`, `assets/languages.svg`, `assets/contributions.svg` — themeable SVG cards.
- `site/index.html`, `site/styles.css`, `site/assets/*.svg` — a static, responsive portfolio.
- `site/` uses no JavaScript by default; a theme toggle may be added later without a framework.

### HTTP

- `GET /` — landing page.
- `POST /analyze` — analyze a public GitHub user; creates an anonymous profile.
- `GET /p/{id}` — builder for a profile.
- `POST /p/{id}/preview` — HTML preview.
- `POST /p/{id}/export` — ZIP download.
- `GET /themes` — theme gallery.
- `GET /u/{login}/card/{kind}.svg` — public SVG card (`stats`, `languages`, `contributions`).
- `GET /healthz` — liveness/readiness.
- `GET /auth/github` — start OAuth.
- `GET /auth/github/callback` — OAuth callback.
- `POST /logout` — end session.
- `GET /dashboard` — authenticated saved profiles.
- `POST /p/{id}/publish/profile` — publish README to the profile repository.
- `POST /p/{id}/publish/pages` — publish the portfolio to GitHub Pages.

### Exit codes

- `0` — success.
- `1` — operational failure (network, GitHub API, disk, configuration).
- `2` — usage or input error (bad flag, missing file, invalid bundle, unknown theme).

## Errors

- Usage and input errors print `error: <message>` to stderr and exit `2`. They do not create or
  modify output files.
- Network and GitHub errors print `error: <message>` to stderr and exit `1`. Partial output is
  removed or never written.
- GitHub rate limits report the reset time and use stale cache when available.
- OAuth failures redirect to the login page with a short error code; tokens never appear in URLs,
  logs or error messages.
- Publish failures leave the remote repository unchanged where possible, report the GitHub message,
  and are safe to retry.
- Rendered user data is escaped for its destination (Markdown, HTML, XML). No raw user HTML, CSS or
  JavaScript is executed.

## Features

### v1

- Public GitHub profile analysis: user, repositories, stars, forks, followers, languages,
  highlights and optional contributions.
- README builder: section toggles and order, featured repositories, tagline/bio overrides.
- Portfolio generator: static, responsive, themeable single-page site.
- Live preview of README cards and the portfolio before export.
- Five built-in themes: `midnight`, `minimal`, `paper`, `sunrise`, `terminal`.
- Theme tokens shared by README cards and the portfolio.
- SVG cards: stats, top languages, contributions (when available).
- Export: README + assets + static site; ZIP download from the web app.
- GitHub OAuth login with minimal scopes; contribution calendar for authenticated users.
- Publishing: profile README repository and GitHub Pages portfolio, with explicit confirmation.
- Single-binary deployment with SQLite storage and embedded assets.
- CLI parity for offline generation and CI.

### Later (not v1)

- User-authored themes and a community gallery.
- Custom domains and hosted share pages.
- Gist publishing and additional export formats.
- Organization profiles and team dashboards.
- AI-assisted copywriting.
- Avatar generation, browser extensions, year-in-review campaigns, marketplaces.
- Private repository insights.

## Milestones

- **M0 — Specification (complete pending approval).** Product scope, architecture, features,
  milestones and draft acceptance cases. No implementation code.
- **M1 — Offline core.** Model, themes, fixture analysis, README rendering, SVG cards, CLI.
  No network, web server or database.
- **M2 — GitHub analysis.** REST client, pagination, caching, rate limits, optional GraphQL
  contributions, `analyze <login>`.
- **M3 — Portfolio and export.** Static portfolio renderer, asset generation, directory/ZIP export.
- **M4 — Web MVP.** Axum server, anonymous profiles, builder, preview, download, theme gallery.
- **M5 — OAuth and persistence.** Login, sessions, saved profiles, encrypted tokens, account
  deletion.
- **M6 — Publishing.** Profile README repository and GitHub Pages publishing with confirmation.
- **M7 — Release hardening.** Security headers, CSRF, rate limiting, accessibility, docs, Docker,
  CI, backups.

## Out of scope

- Copying GitSkins source code, branding, templates, copy, screenshots or proprietary assets.
- A general-purpose Git host, social network, issue tracker or CI system.
- Private repository analysis in v1.
- Arbitrary user templates, CSS, JavaScript or plugins.
- Scraping GitHub or bypassing API rate limits.
- AI generation of profile copy in v1.
- Avatar generation, browser extensions, community marketplaces or year-in-review campaigns in v1.
- Multi-tenant billing, teams or organizations in v1.

## Independence and licensing

- All code, templates, themes, copy and visual assets are original to LityoGit.
- No GitSkins repository code, logos, theme files, template text or images are used.
- The project is released under the MIT license.
- "GitHub" is a trademark of GitHub, Inc. LityoGit is not affiliated with or endorsed by GitHub.

## Decisions

- Delivery: one self-hosted Rust binary with a CLI and an Axum web app.
- Persistence: SQLite.
- Publishing: ZIP export, profile README repository and GitHub Pages, always with explicit
  confirmation.
- Themes: validated design tokens only; no arbitrary user templates, CSS or JavaScript.
- License: MIT.
- Naming: LityoGit is the working product name; a trademark and package-name check is a release
  task, not a spec blocker.

## Open questions

None. M0 decisions are recorded above; implementation starts only after the user approves the spec
and cases.
