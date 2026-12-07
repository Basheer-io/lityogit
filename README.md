# Mira Chen

Rust, tiny tools, and too much tea.

Independent · Berlin · [mira.example](https://mira.example) · [@mira](https://github.com/mira)

## Stats

![Mira Chen's GitHub stats](assets/stats.svg?theme=midnight)

## Top languages

![Mira Chen's top languages](assets/languages.svg?theme=midnight)

## Featured projects

- [tiny-forge](https://github.com/mira/tiny-forge) — A tiny static site generator · Rust · ★ 64
- [tea-cli](https://github.com/mira/tea-cli) — Brew tracking from the terminal · Rust · ★ 23
- [dotfiles](https://github.com/mira/dotfiles) — My dotfiles · Shell · ★ 5

## Tech stack

`Rust` · `JavaScript` · `Shell`

---

## Install

### Quick (cargo)

```bash
# Installs both `lityogit` and `lyg` binaries
cargo install --git https://github.com/Basheer-io/lityogit
```

Requires Rust 1.78+ (`rustup update stable`).

### Prebuilt binaries

Download from [releases](https://github.com/Basheer-io/lityogit/releases) — pick your platform:

| Platform | File |
|----------|------|
| Linux x86_64 (musl) | `lityogit-x86_64-unknown-linux-musl.tar.gz` |
| Linux x86_64 (glibc) | `lityogit-x86_64-unknown-linux-gnu.tar.gz` |
| macOS Apple Silicon | `lityogit-aarch64-apple-darwin.tar.gz` |
| macOS Intel | `lityogit-x86_64-apple-darwin.tar.gz` |
| Windows x86_64 | `lityogit-x86_64-pc-windows-msvc.zip` |

Extract and put `lityogit` / `lyg` in your `$PATH`.

### Build from source

```bash
git clone https://github.com/Basheer-io/lityogit
cd lityogit
cargo build --release
# Binaries at ./target/release/lityogit and ./target/release/lyg
```

### Verify

```bash
lityogit --help
lyg --help
```

Both should show identical commands.

---

Generated with [LityoGit](https://lityogit.example) · customize your git 🖖
