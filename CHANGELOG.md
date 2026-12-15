# Changelog

Version = tag.

## Unreleased

- First slice: legacy `fs-messages-mail` moved here as crate `fs-connection-mail` (renamed, nothing else changed). 178 test attributes before and after (141 run, 37 ignored live-server tests).
- The gpg interop test file is built on unix only (`#![cfg(unix)]`), so the Windows job compiles.
