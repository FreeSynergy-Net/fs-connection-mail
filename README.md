# fs-connection-mail

The mail connection of FreeSynergy: JMAP and IMAP fetch, SMTP and JMAP submission, OpenPGP with Autocrypt, as a provider behind the message module.

State: first slice, moved unchanged from the legacy `fs-messages-mail` (fs-messages at fed08d4). Not yet behind the new provider contract and not adapted to the 0.7.x interfaces; no release.

- `crates/fs-connection-mail`: the crate. Core types come from `fs-module-message` (git rev, dev pin until its next tag); `fs-interfaces` v0.0.27 and `fs-objects` v0.0.6 (old pins).
- Live tests (Dovecot, gpg) are `#[ignore]` and need a server; they run in their own workflow later.
- Crypto is rPGP (`pgp`), never sequoia (ADR 0018). The overlap with `fs-signing-openpgp` is listed in the checklist.

Parts of this repository are written with the help of AI (Claude, Anthropic); every change is reviewed.
