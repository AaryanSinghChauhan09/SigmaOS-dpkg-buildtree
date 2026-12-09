# SigmaOS-dpkg-buildtree

`dpkg-buildtree`-compatible cleaner for dpkg-generated build artifacts:
`clean` removes `debian/files`, `debian/files.new`, `debian/substvars`,
`debian/substvars.new` and recursively removes `debian/tmp` — but only
when `debian/control` exists (otherwise it is a silent no-op).

## Fidelity

Differential-verified against the reference `dpkg-buildtree` 1.22.6:
**41/41 scenarios byte-identical** — argument loop (`clean`, `-?`,
`--help`, `--version`, unknown-option and duplicate-command errors),
`unlink` failures ignored, `debian/tmp` removed via PATH-resolved
`rm -rf --` (stubbed rm exit codes/signals/stubborn-dir paths), perl
warning texts (`$args[0]` sprintf undef, `$buildtree` concat undef in a
deleted cwd), and `die` exit codes driven by `$!`/`$?` (ENOTTY=25 on
non-tty, 255 fallback).
