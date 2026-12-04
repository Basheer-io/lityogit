# Rules

Behavior the app must keep, learned from corrections. Add one with `rust-anything rules --add`.

- LityoGit must not copy GitSkins source code, branding, templates, or proprietary assets.
- Rendered output must be deterministic: the same bundle and theme produce byte-identical files.
- Themes are validated design tokens; never execute or inject arbitrary user CSS, JavaScript, or templates.
- Never log or expose GitHub OAuth tokens; store them encrypted at rest.
- Publishing to GitHub requires explicit user confirmation and must never force-push or overwrite an unrelated repository.
