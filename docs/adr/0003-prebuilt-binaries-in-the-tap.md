# 0003: Ship prebuilt binaries through the Homebrew tap

## Status

Accepted.

## Context

The tool is distributed through a personal Homebrew tap. A formula can compile from source or download a binary built
by the release workflow.

## Decision

The release workflow builds `aarch64-apple-darwin`, `x86_64-apple-darwin` and `x86_64-unknown-linux-gnu` archives,
each with a SHA-256 file. The formula downloads the macOS archive for the user's processor and generates completions
from the installed binary. After the release is created, a job rewrites the version and checksums in the formula and
pushes to the tap with a deploy key. Without the `TAP_DEPLOY_KEY` secret the job reports a notice and does nothing.

## Alternatives

- Build from source in the formula: no release pipeline needed, but every install needs a Rust toolchain and a compile.
- Homebrew bottles: the standard for core, but extra infrastructure for one small tap.
- A personal access token for the tap: it can reach more than the one repository a deploy key is limited to.

## Consequences

Installing takes a download instead of a compile. Users trust binaries built in CI, verified against the checksum in
the formula. The binaries are not signed or notarised. Linux users of Homebrew are not covered by the formula.
