# SigmaOS-dpkg-buildtree — Current Working & Connection Status

## Component

- **Name:** SigmaOS-dpkg-buildtree
- **Description:** dpkg-buildtree-compatible build tree artifact cleaner
- **Manifest:** `COMPONENT.toml`
- **Agent rules:** `AGENTS.md`

## Working status

- Implementation: Rust crate (`src/lib.rs` + `src/main.rs`), real working code — no stubs.
- Verification gates: `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt --check`.
- Tests: AAA-pattern integration tests under `tests/`; where the component mirrors a standard Unix tool, output is verified byte-identical against the reference implementation.

## Contract

- Provides:  `dpkg-buildtree`, `sigmaos-dpkg-buildtree`
- Depends on:  
- Interconnect hook: `tools-sigmaos.sh`

## Connection status

- Part of the SigmaOS multi-repository component ecosystem; single `main` branch per repository.
- Cross-component wiring is declared in `COMPONENT.toml` ([contract] provides/depends_on) and exercised through `tools-sigmaos.sh`.
- Gaps and next milestones are tracked in `COMPONENT.toml` ([maturity]) and the project wiki.

## AI agent rules for future development

See `AGENTS.md` — it is the authoritative rule set (build/test gates, no-unsafe, AAA tests,
GPL-3.0-or-later, SigmaOS identity, no upstream references, fail-fast, secure defaults).

### Debian-Track Readiness (Debian/Mint-style stability)

1. **dpkg parity** — this is a `dpkg-dev`/`debhelper`-family tool; keep
   semantics aligned with Debian trixie's `dpkg` so packages built for
   `trixie-sigmaos` remain installable by stock `dpkg`.
2. **Verification** — validate generated control fields and build
   artifacts with `dpkg-deb --info`/`lintian` in CI.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** none — single-action tool, surface complete
- **Test evidence:** cargo test; 41/41 differential scenarios vs real dpkg-buildtree 1.22.6
- Declared next milestone: none — single-action tool, surface complete
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
