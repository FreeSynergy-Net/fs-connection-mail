# Changelog

Version = tag.

## Unreleased

- Changed (breaking, pre-V1 working version, only lightly tested, may change; AI-assisted by Claude Sonnet 5.5): move 6 catch-up PORT: the dependencies leave the git revs and old tags and come from the registry: `fs-message` 0.2 (message contract), `fs-objects` 0.5.1, `fs-kernel-interfaces` 0.8.6 (the old name `fs-interfaces` goes); a registry config `.cargo/config.toml` names the index; the tests and the example open owned stores (`with_owner`, a store without an owner accepts no write since fs-objects 0.5) through the new helper `tests/common/owned.rs`.

- Changed (breaking; AI-assisted by Claude Sonnet 5.5): the minimum Rust version is 1.95 (`rust-version`), because the 0.8.6 kernel crates require it (order of C10, MSRV scan).

- First slice: legacy `fs-messages-mail` moved here as crate `fs-connection-mail` (renamed, nothing else changed). 178 test attributes before and after (141 run, 37 ignored live-server tests).
- The gpg interop test file is built on unix only (`#![cfg(unix)]`), so the Windows job compiles.
