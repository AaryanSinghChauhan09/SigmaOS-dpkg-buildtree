# SigmaOS-dpkg-buildtree

dpkg-buildtree-compatible build tree artifact cleaner

## Overview

`SigmaOS-dpkg-buildtree` — dpkg-buildtree-compatible build tree artifact cleaner. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## Verification

Differential-verified vs real dpkg-buildtree 1.22.6: 22/22 scenario cases (arg parsing, clean trees, symlinks, permission failures) plus all DPKG_COLORS modes byte-identical.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
