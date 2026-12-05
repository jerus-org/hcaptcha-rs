# CLAUDE.md

Rules for Claude Code working in this repository. They supplement the
organisation's shared agent rules, which the session's environment attaches as
a private repository. If that repository is not attached, say so before the
first commit and stop until the user confirms.

## Non-negotiable rules

These hold whether or not the shared rules are loaded.

- Never commit to `main`. Branch from a freshly fetched `origin/main`.
- Never merge, approve or close a pull request: open it, return the URL, and
  recommend closure.
- Stop and report before any commit, amend or push, and wait for "go",
  "commit and push" or "commit and pr".
- Commits are signed as the agent's GitHub account, never as
  `noreply@anthropic.com`. Check `git var GIT_AUTHOR_IDENT` before the first
  commit.
- Report a security finding privately, never in a public issue, PR, comment, doc
  or commit message. Say nothing public about it, not even that one exists.
- Never print a token or key.

## Overview

`hcaptcha-rs` is a Rust workspace that provides backend verification of hCaptcha
responses: the `hcaptcha` library, its `hcaptcha_derive` macros, a command-line
client, a mock verifier, and test suites for each feature combination. The
library crates are published to crates.io; the test suites and mock verifier are
not (`publish = false`).

## Architecture

See `ARCHITECTURE.md` for the design. In short:

- `crates/hcaptcha/`: the library (`Client`, `Request`, `Response`, `Error`).
- `crates/hcaptcha_derive/`: procedural macros.
- `crates/hcaptcha-cli/`: command-line interface.
- `crates/mock-verifier/`: mock hCaptcha API server for tests.
- `crates/test-suite-*/`: one suite per feature combination (default,
  enterprise, native-only, no-default, rustls-only, trace, cli); the compile-pass
  and compile-fail cases live under `tests/ui/`.
- `crates/test-wasm/`: WebAssembly tests.
- `deny.toml`: advisory, licence and ban policy.
- `pcu.toml` holds the `verify-signatures` policy. It is read from `main`, never
  from the branch under review. Only GitHub App bot addresses go in its allow
  list; people are trusted by being collaborators with write access.
- Generated or derived, never edit by hand: `Cargo.lock`, `PRLOG.md` (pcu),
  each crate's `CHANGELOG.md` (gen-changelog, run by its `release-hook.sh`).

## Development commands

What CI runs (`.circleci/config.yml`, toolkit orb jobs):

```bash
cargo fmt --all -- --check
cargo clippy --all --tests --all-features -- -D warnings
cargo nextest run --workspace --all-features
cargo test --doc
cargo audit
cargo msrv verify
```

CI also runs each test suite's compile tests
(`cargo test -p <suite> --test compiletest`), the core crate's doctests, the
wasm tests and the example programs. Re-run the format check after every edit.
A change to a `tests/ui` file can change a stored expectation; regenerate it with
`TRYBUILD=overwrite` and review the diff.

## Repository-specific rules

- Red/green TDD: write the failing test, show it fail, then make it pass. Write
  characterisation tests before refactoring and mutation-check them. Put
  `#[cfg(test)]` modules at the end of the file.
- `rust-version` is 1.88 in the workspace `Cargo.toml`, each crate that sets it,
  `.circleci/config.yml` (`min_rust_version`), the README badge,
  `ARCHITECTURE.md` and `ROADMAP.md`. Keep them equal.
- The workspace publishes more than one crate, so release tags carry a crate
  prefix (`tag-name = "{{prefix}}v{{version}}"`).
- Run `/code-review` once per PR, on the final diff, before the commit. Report
  the findings and stop. Docs-only PRs skip it.
- File a follow-up as an issue as soon as it is found, labelled `investigate`,
  with the evidence, why it was deferred, the options and a recommendation.
- Conventional Commits, subject under 50 characters, `git commit -s`, GPG-signed.
  Commits made with Claude Code carry the `Generated-by` and `Claude-Session`
  trailers described in the shared rules. Never write the literal CI-skip token
  in a commit or PR message.

## CI/CD

- CircleCI (`.circleci/config.yml`, plus `audit.yml`, `release.yml`,
  `update_prlog.yml` and a nightly wasm canary), toolkit orb
  `jerus-org/circleci-toolkit` (Renovate bumps it). GitHub holds only
  `CODEOWNERS`, issue templates and the OpenSSF Scorecards workflow.
- Pull-request jobs: signature verification (reads `pcu.toml` from `main`),
  required and optional builds, common tests, idiomatic Rust (fmt/clippy), doc
  build, security audit, wasm tests, the example programs and the compile
  tests. `main` adds SonarCloud and coverage.
- Release: `cargo release` from `main` (`release.toml`, signed commit and tag),
  with the version taken from the commits by nextsv.
