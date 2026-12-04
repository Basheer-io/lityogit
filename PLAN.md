# LityoGit — Implementation Plan

Status: specification stage. No implementation code is written until the spec and M1 cases are
approved.

This plan turns `spec/SPEC.md` into a technical design. It is intentionally small: one Rust crate,
one binary, embedded assets, server-rendered HTML, and a deterministic rendering core shared by the
CLI and the web app.

## 1. Constraints

- Rust is the primary language for all backend, rendering and data code.
- One deployable binary; no Node build step, no separate frontend service.
- Minimal, well-known dependencies; add them per milestone, not all at once.
- Public GitHub data by default; no private repository data in v1.
- Deterministic output for the same bundle + theme + overrides.
- Themes are validated data, never executable templates or CSS.
- No GitSkins code, branding, templates, copy or assets.
- Publishing is explicit and never force-pushes.

## 2. Delivery model

The binary has two modes:

1. **One-shot commands** for offline generation and CI:
   `analyze`, `themes`, `render readme`, `render portfolio`, `export`.
2. **`serve`** for the web application: server-rendered pages, anonymous builder sessions, OAuth,
   saved profiles, previews, downloads and publishing.

The rendering core is pure and synchronous. Async is limited to the GitHub client and the HTTP
server. This keeps the golden-output tests fast and the logic easy to reason about.

## 3. Architecture

```
src/
  main.rs                 parse args, dispatch, set exit code
  cli.rs                  clap definitions
  config.rs               env/config resolution, data dir
  error.rs                LityoGitError, user-facing messages, exit codes
  model/
    mod.rs
    bundle.rs             Bundle, User, Repo, Language, Stats, Contributions
    overrides.rs          tagline, bio, links, featured/hidden repos, section order
    theme.rs              Theme, palette, typography, layout tokens, validation
  github/
    mod.rs
    client.rs             REST + GraphQL calls, pagination, user agent
    auth.rs               OAuth authorize/exchange, scopes, state
    cache.rs              ETag/TTL cache backed by SQLite
    error.rs              NotFound, RateLimited, Unauthorized, Api, Network
  analyze/
    mod.rs                login -> Bundle orchestration
    metrics.rs            stars, forks, language shares, highlights
    normalize.rs          fixture/live normalization, sorting, percent rounding
  render/
    mod.rs                Bundle + Theme + Overrides -> RenderOutput
    markdown.rs           README Markdown writer
    html.rs               portfolio HTML writer
    svg.rs                stats/languages/contributions cards
    escape.rs             Markdown/HTML/XML escaping and URL checks
    templates.rs          minijinja environment and embedded templates
  export/
    mod.rs                directory layout, ZIP creation
  store/
    mod.rs                connection, WAL, migrations
    users.rs
    sessions.rs
    profiles.rs
    cache.rs
  web/
    mod.rs                router, state, shutdown
    middleware.rs         security headers, CSRF, session, rate limit
    routes/
      mod.rs
      public.rs           landing, cards, health
      analyze.rs          POST /analyze
      builder.rs          builder, preview, export
      auth.rs             OAuth start/callback, logout
      dashboard.rs        saved profiles
      publish.rs          profile README, GitHub Pages
    views.rs              template rendering helpers
  assets/
    themes/*.toml         five built-in themes
    templates/readme/*.jinja
    templates/portfolio/*.jinja
    templates/svg/*.jinja
    templates/web/*.jinja
    static/app.css
    static/app.js         small progressive enhancement only
  tests/
    golden.rs             README/SVG/portfolio golden tests
    http.rs               axum router integration tests
    github_mock.rs        wiremock-based client tests
```

A single crate keeps the build and deployment simple. Modules are separated by responsibility, not
by ceremony. If the project grows past v1, `render` and `model` can be split into a library crate
without changing the binary.

## 4. Core data model

### Bundle (`lityogit/bundle@1`)

```json
{
  "schema": "lityogit/bundle@1",
  "source": {
    "kind": "github",
    "login": "octocat",
    "fetched_at": "2026-01-01T00:00:00Z"
  },
  "user": {
    "login": "octocat",
    "name": "The Octocat",
    "bio": "Builds things",
    "avatar_url": "https://avatars.githubusercontent.com/u/583231",
    "company": null,
    "location": "San Francisco",
    "blog": "https://example.com",
    "twitter_username": null,
    "followers": 100,
    "following": 5,
    "public_repos": 3,
    "created_at": "2011-01-25T18:44:36Z"
  },
  "repos": [
    {
      "name": "hello-world",
      "description": "A tiny example",
      "url": "https://github.com/octocat/hello-world",
      "homepage": null,
      "language": "Rust",
      "stars": 42,
      "forks": 7,
      "topics": ["example"],
      "archived": false,
      "fork": false,
      "updated_at": "2025-12-01T00:00:00Z",
      "pushed_at": "2025-12-01T00:00:00Z"
    }
  ],
  "languages": [
    { "name": "Rust", "repos": 2, "percent": 66.7 }
  ],
  "stats": {
    "total_stars": 42,
    "total_forks": 7,
    "public_repos": 3,
    "followers": 100,
    "following": 5
  },
  "contributions": null,
  "highlights": {
    "top_repo": "hello-world",
    "top_language": "Rust",
    "most_active_year": 2025
  }
}
```

Rules:

- `schema`, `source`, `user` and `repos` are required on input. `languages`, `stats` and
  `highlights` may be omitted and are computed by `analyze`; they are always present on output.
- `source.kind` is `github`, `cache` or `fixture`.
- `contributions` is `null` or a summary with a `days` array sorted by date ascending.
- Repos are sorted by `stars` descending, then `name` ascending.
- Languages are sorted by `percent` descending, then `name` ascending; percentages are rounded to
  one decimal. They need not sum to exactly 100.
- URLs must be absolute `https://` URLs. Rendered links are checked and escaped.
- `fetched_at` is the reference time for any "as of" text. Rendering never calls the clock.
- Unknown fields are ignored on input and not emitted on output.

### Overrides (`lityogit/overrides@1`)

```json
{
  "schema": "lityogit/overrides@1",
  "tagline": "Rust, systems, and small tools",
  "bio": "Short manual bio",
  "location": "Berlin",
  "website": "https://example.com",
  "socials": [{ "label": "Mastodon", "url": "https://example.social/@me" }],
  "featured_repos": ["hello-world"],
  "hidden_repos": ["dotfiles"],
  "sections": ["header", "about", "stats", "languages", "projects", "stack", "contributions"]
}
```

Overrides are optional. They never introduce raw HTML; all text is escaped. Unknown section names
are an input error. `featured_repos` must reference repositories present in the bundle.

### Theme (`lityogit/theme@1`)

```toml
schema = "lityogit/theme@1"
id = "minimal"
name = "Minimal"
author = "LityoGit"
mode = "light" # light | dark

[colors]
bg = "#ffffff"
surface = "#f6f8fa"
text = "#1f2328"
muted = "#59636e"
accent = "#0969da"
accent_text = "#ffffff"
border = "#d1d9e0"

[typography]
sans = "system-ui, -apple-system, Segoe UI, sans-serif"
mono = "ui-monospace, SFMono-Regular, Menlo, monospace"

[shape]
radius = 10

[layout]
readme_width = 860
portfolio = "cards" # cards | terminal | minimal
```

Validation rules:

- `id` matches `[a-z0-9-]{2,32}`; `name`, `author` are 1–80 printable characters.
- `mode` is `light` or `dark`; `portfolio` is `cards`, `terminal` or `minimal`.
- Colors are `#rrggbb`.
- `radius` is 0–32; `readme_width` is 600–1200.
- Font strings are limited to letters, digits, spaces, commas, quotes, hyphens and periods; no
  `;`, `{`, `}`, `<`, `>`, `@`, `url(` or `expression(`. This prevents CSS injection.
- Unknown keys are rejected so typos fail loudly.

Built-in themes are original designs: `midnight`, `minimal`, `paper`, `sunrise`, `terminal`.

## 5. Analysis pipeline

1. **Fetch** (live only):
   - `GET /users/{login}`.
   - `GET /users/{login}/repos?per_page=100&page=N&sort=pushed&direction=desc`, capped at
     `--max-repos` (default 300, maximum 1000).
   - Optional `--deep`: `GET /repos/{owner}/{repo}/languages` for the top repositories, at most 4
     concurrent requests.
   - Optional token: GraphQL `contributionsCollection` for the last 12 months.
2. **Normalize**:
   - Keep every repository in the bundle with its `fork` and `archived` flags.
   - `stats.total_stars` and `stats.total_forks` sum all repositories.
   - Language shares count primary languages of non-fork repositories; archived repositories are
     included.
   - `highlights.top_repo` is the non-fork repository with the most stars; ties sort by name
     ascending.
   - `highlights.top_language` is the first language share.
   - `highlights.most_active_year` is the year with the most non-fork repositories by `pushed_at`;
     ties choose the most recent year.
   - Featured projects are non-fork, non-archived repositories sorted by stars descending, then name
     ascending; overrides can hide or pin repositories.
   - Use `source.fetched_at` as the reference time; never call `SystemTime::now()` in rendering.
3. **Cache**:
   - SQLite table keyed by URL + auth mode, storing ETag, body, fetched_at and expires_at.
   - TTL: user/repos 15 minutes, events 5 minutes, languages 24 hours.
   - Conditional requests with `If-None-Match`; on 304 refresh `fetched_at`.
   - On rate limit or network failure, use stale cache if present and mark the bundle source as
     `cache`.
4. **Errors**:
   - 404 → `GitHub user '<login>' not found` (exit 1 for CLI).
   - 403/429 with `X-RateLimit-Remaining: 0` → rate-limit message with reset time.
   - 401 → `GitHub token is invalid or expired`.
   - Other API errors → status + GitHub message, truncated and escaped.

GitHub client details:

- `reqwest` with rustls, gzip, 10-second timeout, `User-Agent: lityogit/<version>`.
- `X-GitHub-Api-Version: 2022-11-28`.
- Pagination stops at `--max-repos`, at 10 pages, or when a page is shorter than 100.
- No scraping, no unauthenticated GraphQL.

## 6. Rendering pipeline

```
Bundle + Theme + Overrides
        |
        v
  RenderPlan (sections, ordered repos, card list)
        |
        +--> README Markdown
        +--> SVG cards
        +--> Portfolio HTML + CSS
```

### README

- Markdown only; GitHub-safe HTML (`<img>`, `<a>`, `<br>`, `<p>` where needed).
- Sections: header, about, stats, languages, projects, stack, contributions (optional), footer.
- Section order and presence come from overrides, validated against the allowed list.
- The header meta line joins company, location and website with ` · `. The website label is the URL
  host without scheme, path or query.
- Card links:
  - With `--assets-dir`: relative `assets/stats.svg`, etc.
  - Otherwise: `{base_url}/u/{login}/card/stats.svg?theme={id}`.
- User text is HTML-escaped first (`&`, `<`, `>`), then Markdown-escaped for inline-sensitive
  characters (`\`, backtick, `*`, `_`, `[`, `]`, `|`, `{`, `}`). Attribute values are additionally
  quote-escaped. URL destinations are validated and used verbatim; whitespace and unmatched
  parentheses in URLs are rejected.
- Output ends with exactly one newline.
- No timestamps by default. If "as of" is shown, it uses `source.fetched_at` in UTC.

### SVG cards

- Hand-written templates with XML escaping.
- Fixed viewBox and dimensions per card: stats `480x160`, languages `480x180`, contributions
  `860x160`.
- Theme tokens map to CSS variables inside the SVG; no external fonts required.
- Text is truncated by character count with an ellipsis; never overflow the card.
- Cards include `<title>` and `<desc>` for accessibility.
- No scripts, no external images, no user-controlled URLs in SVG.

### Portfolio

- `index.html`, `styles.css`, `assets/*.svg`.
- Semantic HTML: `header`, `main`, `section`, `footer`; one `h1`; visible focus states.
- CSS variables generated from the theme; responsive at 640px and 1024px.
- No JavaScript required. Optional small `app.js` only for copy-to-clipboard or theme toggle later.
- Avatar uses the GitHub avatar URL, not a downloaded copy, unless the user explicitly exports
  assets later.
- Project links open in the same tab; external links get `rel="noopener noreferrer"`.

### Determinism

- All collections are sorted explicitly.
- No `HashMap` iteration reaches output.
- No current time, random values, hostname or absolute paths in rendered files.
- Golden tests compare bytes.

### Visual system

- Typography: system-first stacks keep loads instant. Display headings use
  `ui-serif, Georgia, "Times New Roman", serif`; body uses
  `system-ui, -apple-system, "Segoe UI", sans-serif`; labels and code use
  `ui-monospace, SFMono-Regular, Menlo, monospace`.
- Layout: visible rules, small uppercase section labels, generous whitespace, an asymmetric hero,
  and previews as the centerpiece rather than a dashboard of cards.
- Color: each theme defines a complete palette; templates never hard-code colors outside tokens.
- Motion: 120–180 ms transitions for hover, focus and state changes; no entrance animation that
  blocks reading; `prefers-reduced-motion: reduce` disables transforms.
- Texture: optional CSS-only dot or grid backgrounds; no image textures and no heavy gradients.
- Accessibility: WCAG AA contrast per theme, visible focus rings, semantic landmarks, 44px touch
  targets and keyboard-first builder controls.
- Mobile: single-column builder and preview below 900px; previews scale instead of overflowing.

## 7. Web application

### Stack

- `axum` router with `tokio` runtime.
- Server-rendered templates via `minijinja`; static CSS/JS embedded with `include_dir`.
- `tower-http` for tracing, compression, static caching and security headers.
- SQLite via `rusqlite` (bundled) with WAL mode and a simple migration table.
- No ORM, no Redis, no external queue.

### Anonymous flow (M4)

1. `POST /analyze` with `login`.
2. Fetch/normalize a bundle; create a profile row with `user_id NULL`, a random 128-bit id, and the
   current anonymous session id.
3. Redirect to `/p/{id}`.
4. Builder edits overrides and theme; preview is rendered server-side.
5. `POST /p/{id}/export` streams a ZIP.
6. Anonymous profiles expire after 7 days; a cleanup task runs hourly.

### Auth flow (M5)

1. `GET /auth/github?next=/dashboard`:
   - Generate 32 random bytes for `state`, store a short-lived HttpOnly cookie.
   - Redirect to `https://github.com/login/oauth/authorize` with `client_id`, `redirect_uri`,
     `scope=read:user`, `state`.
2. `GET /auth/github/callback`:
   - Constant-time compare `state`.
   - Exchange `code` at `https://github.com/login/oauth/access_token` with
     `Accept: application/json`.
   - Fetch `GET /user`.
   - Upsert user, create a server-side session, rotate the session id, set the cookie.
   - Clear the state cookie.
3. `POST /logout`: delete the session row and clear the cookie.
4. Publishing requires additional scopes (`public_repo`); the UI starts a second authorization
   with a `next` target and stores the granted scopes. If the user declines, publishing stays
   disabled with an explanation.

Session details:

- Cookie name `lityogit_session`; random 32-byte value; only its SHA-256 hash is stored.
- `HttpOnly`, `SameSite=Lax`, `Path=/`, `Secure` when `LITYOGIT_BASE_URL` is https.
- 30-day expiry; rotate on login and privilege change.
- CSRF token stored in the session and required on every state-changing form.
- OAuth tokens encrypted with ChaCha20-Poly1305 using `LITYOGIT_SECRET_KEY`; never logged.
- Account deletion removes user, sessions, profiles and cached data for that user.

### Security

- CSP: `default-src 'self'; img-src 'self' https://avatars.githubusercontent.com data:;
  style-src 'self' 'unsafe-inline'; script-src 'self'; base-uri 'none'; form-action 'self'
  https://github.com; frame-ancestors 'none'`.
- `X-Content-Type-Options: nosniff`, `Referrer-Policy: strict-origin-when-cross-origin`,
  `X-Frame-Options: DENY`, HSTS when served over TLS.
- Rate limits: `/analyze` 10 requests/minute/IP; `/auth/github` 20/minute/IP; export 5/minute/IP.
  In-memory token bucket is enough for a single-instance v1.
- All user text escaped by destination. URLs validated as `https`/`http`; `javascript:` and `data:`
  links rejected.
- Request body limits: forms 64 KiB; JSON 1 MiB.
- No secrets in error pages, logs or URLs.

### Persistence schema

```sql
CREATE TABLE users (
  id INTEGER PRIMARY KEY,
  github_id INTEGER NOT NULL UNIQUE,
  login TEXT NOT NULL,
  name TEXT,
  avatar_url TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE sessions (
  id_hash TEXT PRIMARY KEY,
  user_id INTEGER REFERENCES users(id) ON DELETE CASCADE,
  anonymous_id TEXT,
  token_enc BLOB,
  scopes TEXT NOT NULL DEFAULT '',
  csrf TEXT NOT NULL,
  created_at TEXT NOT NULL,
  expires_at TEXT NOT NULL
);

CREATE TABLE profiles (
  id TEXT PRIMARY KEY,
  user_id INTEGER REFERENCES users(id) ON DELETE CASCADE,
  anonymous_id TEXT,
  login TEXT NOT NULL,
  bundle_json TEXT NOT NULL,
  overrides_json TEXT,
  theme_id TEXT NOT NULL,
  visibility TEXT NOT NULL DEFAULT 'private',
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL
);

CREATE TABLE cache (
  key TEXT PRIMARY KEY,
  etag TEXT,
  body TEXT NOT NULL,
  fetched_at TEXT NOT NULL,
  expires_at TEXT NOT NULL
);

CREATE TABLE publish_targets (
  id INTEGER PRIMARY KEY,
  profile_id TEXT NOT NULL REFERENCES profiles(id) ON DELETE CASCADE,
  kind TEXT NOT NULL,
  owner TEXT NOT NULL,
  repo TEXT NOT NULL,
  branch TEXT NOT NULL DEFAULT 'main',
  path TEXT NOT NULL DEFAULT '/',
  last_commit TEXT,
  created_at TEXT NOT NULL
);
```

Migrations are plain SQL strings applied in order and recorded in `schema_migrations`.

## 8. Publishing

### Profile README repository

- Target: `{login}/{login}` (GitHub's special profile repository).
- Files: `README.md` and `assets/*.svg`.
- Use the Contents API; fetch existing SHA for updates; never force.
- If the repository does not exist, offer to create it (public, initialized with a README) after
  confirmation.
- Show a diff summary before writing.

### GitHub Pages portfolio

- Target: `{login}/{repo}` with default `lityogit-profile`; the user can choose the repo name.
- Files: `index.html`, `styles.css`, `assets/*.svg`.
- Create the repository if missing (public).
- Commit files via the Contents API with a single commit message.
- Enable Pages via `POST /repos/{owner}/{repo}/pages` with `source: { branch: "main", path: "/" }`
  if not already enabled.
- Return the Pages URL; do not block on the first build.

### Export

- `export --format all` writes:
  ```
  out/
    README.md
    assets/stats.svg
    assets/languages.svg
    assets/contributions.svg
    site/index.html
    site/styles.css
    site/assets/*.svg
  ```
- The web export streams a ZIP with the same layout.
- Overwrites only the files it owns; never deletes unrelated files.

## 9. Dependencies

Dependencies are added per milestone. This keeps M1 fast and makes each addition deliberate.

| Milestone | Crate | Why |
|---|---|---|
| M1 | `clap` (derive) | CLI parsing and help |
| M1 | `serde`, `serde_json` | Bundle/overrides |
| M1 | `toml` | Theme files |
| M1 | `minijinja` | README/SVG/HTML templates |
| M1 | `thiserror` | Typed errors |
| M1 | `time` | RFC 3339 parsing/formatting |
| M1 | `include_dir` | Embed themes/templates/assets |
| M2 | `reqwest` (rustls, json, gzip) | GitHub REST/GraphQL |
| M2 | `tokio` (rt-multi-thread, macros) | Async runtime |
| M2 | `tracing`, `tracing-subscriber` | Structured logs |
| M3 | `zip` | Export archive |
| M4 | `axum` | HTTP server |
| M4 | `tower-http` | Headers, compression, tracing |
| M4 | `rusqlite` (bundled) | SQLite storage |
| M4 | `rand`, `sha2`, `base64` | Session ids, CSRF, hashing |
| M5 | `chacha20poly1305` | Token encryption at rest |
| dev | `tempfile`, `tower` (util) | Temp dirs, router tests |
| dev | `wiremock` | GitHub API mocks |

Deliberately not used:

- No ORM (`sqlx`, `diesel`); plain SQL keeps the schema visible.
- No SPA framework or Node toolchain; server-rendered HTML and vanilla CSS/JS.
- No `octocrab`; a small typed client over `reqwest` is enough for the v1 endpoint set.
- No `oauth2` crate; the GitHub authorization-code flow is small and needs custom session/state
  handling. This is revisited if the flow grows.
- No Redis, message queue, image processing, AI SDK or analytics SDK.
- No arbitrary template execution for user themes.

## 10. Testing

- **Unit tests**: normalization, sorting, percentages, theme validation, escaping, URL validation,
  section planning, OAuth state, session hashing.
- **Golden tests**: README Markdown, each SVG card, portfolio HTML/CSS for a fixed fixture and each
  built-in theme. Byte-for-byte.
- **Spec cases**: the rust-anything `spec/cases` CLI contract; approved by the user.
- **HTTP integration tests**: axum router with `tower::ServiceExt::oneshot`, temp SQLite, no
  network. Covers landing, analyze validation, builder, preview, export, auth callback with a mock
  GitHub, publish confirmation.
- **GitHub client tests**: `wiremock` for pagination, ETag/304, rate limit, 404, 401, malformed
  JSON, timeout.
- **Security tests**: XSS payloads in bio/name/repo description; `javascript:` URLs; CSRF
  rejection; token never appears in logs; oversized bodies rejected.
- **CI**: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, `cargo audit` (optional
  scheduled), `rust-anything spec check` for the approved cases.

## 11. Milestones and acceptance

### M1 — Offline core (first implementation slice)

Deliver:

- `Cargo.toml` with only the M1 dependencies.
- `model::{bundle, overrides, theme}` with serde and validation.
- Five built-in theme TOML files.
- `analyze --input` normalization and metrics.
- `render readme` Markdown + SVG cards.
- `themes list|show|validate`.
- CLI dispatch and exit codes.
- Approved cases for `version`, theme listing/showing/validation, fixture analysis, README rendering,
  SVG asset output, overrides and input errors.

Acceptance:

- `cargo test` passes.
- `rust-anything spec check` passes every approved case.
- Same fixture + theme produces byte-identical output on repeated runs.
- No network, async runtime or database in the binary yet.

M1 cases (draft, pending approval):

| Case | What it pins |
|---|---|
| `version` | `--version` output |
| `themes-list` | built-in theme ids and order |
| `themes-show-minimal` | exact built-in theme TOML |
| `themes-validate-ok` | valid user theme, `ok: <id>` |
| `themes-validate-bad` | invalid color error and exit 2 |
| `analyze-fixture` | fixture normalization, metrics and JSON order |
| `readme-render` | exact README with absolute card links |
| `readme-assets` | README plus exact `stats.svg` and `languages.svg` |
| `readme-overrides` | tagline, hidden repositories, section order |
| `readme-unicode` | non-ASCII text and Markdown/HTML escaping |
| `bad-theme` | unknown theme error and exit 2 |
| `missing-input` | missing file error and exit 2 |
| `invalid-bundle` | missing required field error and exit 2 |

### M2 — GitHub analysis

- REST client, pagination, ETag cache, rate-limit handling.
- `analyze <login>` with JSON/text output.
- Optional GraphQL contributions with a token.
- Mock-server tests for all error paths.

Acceptance: live analysis works for a public user; cached and stale paths are tested; no token is
logged.

### M3 — Portfolio and export

- Portfolio HTML/CSS renderer.
- Asset directory and ZIP export.
- Golden tests for all built-in themes.

Acceptance: `export --format all` produces a site that opens locally with no network except the
avatar URL; links are correct.

### M4 — Web MVP

- Axum server, embedded assets, anonymous profiles.
- Landing, analyze, builder, preview, download, theme gallery.
- Security headers, CSRF, rate limits, body limits.
- HTTP integration tests.

Acceptance: a user can analyze a public profile, pick a theme, edit sections, preview and download a
ZIP without logging in.

### M5 — OAuth and persistence

- OAuth login, sessions, encrypted tokens, saved profiles, account deletion.
- Contribution calendar for authenticated users.
- Dashboard.

Acceptance: login/logout work against a mock and a real OAuth app; tokens are encrypted at rest;
session fixation and CSRF tests pass.

### M6 — Publishing

- Profile README repository publish.
- GitHub Pages publish.
- Confirmation UI, diff summary, scope upgrade, idempotent retries.

Acceptance: publishing to a test account creates/updates the expected files and enables Pages; a
declined scope leaves the remote unchanged.

### M7 — Release hardening

- Dockerfile, deployment docs, backup/restore, health checks.
- Accessibility pass (keyboard, contrast, labels, reduced motion).
- Performance pass (cached cards, ETag/304, compression).
- Security review and dependency audit.
- v1.0 tag.

## 12. Risks and mitigations

| Risk | Mitigation |
|---|---|
| GitHub rate limits (60/hour unauthenticated) | Cache aggressively, use ETags, support `GITHUB_TOKEN`, show reset time, stale-if-error |
| Contribution calendar needs a token | Treat as optional; explain in UI; request `read:user` on login |
| GitHub OAuth scope friction | Request minimal scope at login; upgrade only when publishing |
| README rendering limits on GitHub | Use Markdown + `<img>` + relative asset paths; avoid inline SVG/HTML |
| Theme injection/XSS | Tokens only, strict validation, escape by destination, CSP |
| Token theft | Server-side sessions, encrypted at rest, HttpOnly/Secure cookies, no logging |
| Publish overwrites user work | Show diff, require confirmation, use SHA-based updates, never force |
| Scope creep toward a full GitSkins clone | v1 list is fixed; later features are explicitly deferred |
| SQLite concurrency | WAL mode, short transactions, single-instance v1 |
| Name/trademark conflict | User to confirm before public release |
| Dependency bloat | Staged additions, table above, no ORM/SPA/queue |

## 13. First slice after approval

1. User approves the spec and the M1 cases with `rust-anything spec approve`.
2. Implement M1 in this order:
   - `model` types and validation,
   - built-in themes,
   - normalization/metrics from a fixture,
   - Markdown renderer,
   - SVG cards,
   - CLI wiring,
   - golden tests.
3. Run `cargo test` and `rust-anything spec check`; report counts and any uncovered behavior.
4. Stop for approval before M2.

No web server, GitHub client, database or OAuth code is written in M1.
