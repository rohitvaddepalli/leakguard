# leakguard

A fast, 100% offline Git pre-commit hook written in Rust that blocks commits containing API keys, tokens, or passwords.

## What It Catches

- **AWS Access Key IDs** (`AKIA...`, `ASIA...`)
- **GitHub Tokens** (`ghp_`, `gho_`, `ghu_`, `ghs_`, `ghr_`, `github_pat_`)
- **Private Key Blocks** (`-----BEGIN ... PRIVATE KEY-----`)
- **Generic Secrets** (`password`, `api_key`, `secret`, `token` assignments with high-entropy values, so placeholders like `password = "changeme"` are ignored)

## Installation

### Option 1: Quick Install (Pre-built Binary, No Rust Required — Fastest)

**macOS / Linux / WSL:**
```bash
curl -fsSL https://raw.githubusercontent.com/rohitvaddepalli/leakguard/main/install.sh | sh
```

**Windows (PowerShell):**
```powershell
irm https://raw.githubusercontent.com/rohitvaddepalli/leakguard/main/install.ps1 | iex
```

**Or with `cargo-binstall`:**
```bash
cargo binstall --git https://github.com/rohitvaddepalli/leakguard.git leakguard
```

You can also download archives manually from the [GitHub Releases](https://github.com/rohitvaddepalli/leakguard/releases) page:
- **Linux (x86_64):** `leakguard-x86_64-unknown-linux-gnu.tar.gz`
- **macOS (Apple Silicon):** `leakguard-aarch64-apple-darwin.tar.gz`
- **macOS (Intel):** `leakguard-x86_64-apple-darwin.tar.gz`
- **Windows (x86_64):** `leakguard-x86_64-pc-windows-msvc.zip`

### Option 2: Install from Source (Requires Rust & Git)

If you have Rust installed (from [rustup.rs](https://rustup.rs)):

```bash
cargo install --git https://github.com/rohitvaddepalli/leakguard.git
```

Or clone and install locally:

```bash
git clone https://github.com/rohitvaddepalli/leakguard.git
cd leakguard
cargo install --path .
```

Verify the install from any terminal:

```bash
leakguard --version
```

> **Tip:** If your terminal says `command not found`, add Cargo's bin folder to your `PATH` (usually `~/.cargo/bin` on macOS/Linux/WSL or `%USERPROFILE%\.cargo\bin` on Windows) and restart your terminal.

## Quick Start

### 1. Enable the hook in your Git repo
Navigate to any Git repository you want to protect and run:

```bash
leakguard install
```

This creates `.git/hooks/pre-commit` so every `git commit` automatically scans your staged files.

- If you already have a `pre-commit` hook, `leakguard` **will not overwrite it**—it will show you the single line (`leakguard scan --staged`) to add to your existing hook.

### 2. Scan manually
Scan only what is currently staged for commit (`git add`):

```bash
leakguard scan --staged
```

Scan an entire folder or a single file on disk:

```bash
leakguard scan .
```

## Ignoring False Positives

- **Skip a single line:** Add `leakguard:allow` in a comment on that line:
  ```python
  EXAMPLE_KEY = "AKIA..."  # leakguard:allow
  ```
- **Skip files or folders:** Create a `.leakguardignore` file in your repository root using `.gitignore`-style patterns:
  ```text
  *.sample
  test_fixtures/
  ```

## Exit Codes

| Code | Meaning |
| :--- | :--- |
| `0` | Clean (no secrets found, or `install` succeeded) |
| `1` | One or more potential secrets found (commit blocked) |
| `2` | Tool error (e.g., not inside a Git repo — also blocks commit) |

## Limitations

- **No commit history scanning:** Version 1 scans staged files (`--staged`) or files on disk, not past commits (`git log`).
- **Heuristic matching:** Regex and entropy checks can still produce false positives or miss custom secret formats.
- **Offline only:** `leakguard` never makes network requests to verify whether a detected key is active.

## License

MIT — see [LICENSE](LICENSE).
