# Changelog

Version = tag.

## Unreleased

- Changed (breaking; AI-assisted by Claude Sonnet 5.5): the minimum Rust version is 1.95 (`rust-version`), because the 0.8.6 kernel crates require it (order of C10, MSRV scan).

- First slice: legacy `fs-messages-mail` moved here as crate `fs-connection-mail` (renamed, nothing else changed). 178 test attributes before and after (141 run, 37 ignored live-server tests).
- The gpg interop test file is built on unix only (`#![cfg(unix)]`), so the Windows job compiles.
