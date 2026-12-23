# AGENTS.md — SigmaOS-dpkg-buildtree

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Rules

- No unsafe code. No hardcoded secrets. GPL-3.0-or-later. SigmaOS identity only.
- Single `main` branch; tests follow AAA pattern.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.
- NO DEMO & NO STUB — real working code only.

## Component notes

- `dpkg-buildtree`-compatible: `clean` removes debian/files{,.new},
  debian/substvars{,.new} and `debian/tmp` (via `rm -rf --`) only when
  `debian/control` is a regular file.
- Fidelity quirks replicated: `$1`-undef warning in the duplicate-command
  usage error, `$buildtree` undef concat warning when getcwd fails,
  `rm` resolved through PATH (stub-able), `die` exit = `$!` else `$?>>8`
  else 255 (ENOTTY=25 after the first non-tty diagnostic ioctl).
- `DPKG_COLORS` honored (`auto`/`always`/other) with Term::ANSIColor-style
  SGR sequences on the progname (`bold`) and typename (`bold red`) prefixes;
  `auto` tty-probes `-t STDOUT or -t STDERR` like the perl `-t` filetests.
- Differential-verified vs real dpkg-buildtree 1.22.6: 22/22 scenario cases
  (arg parsing, clean trees, symlinks, permission failures) plus all
  DPKG_COLORS modes byte-identical.

## Repository Skill

- Read `.agents/skills/sigmaos-dpkg-buildtree-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
