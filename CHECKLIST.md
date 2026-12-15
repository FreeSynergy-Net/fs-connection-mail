# Open work – fs-connection-mail

- [ ] Adapt to the message-provider contract and the 0.7.x interfaces (MB-5 O8): 41 API construction sites, one upgrade commit (pgp 0.22, mail-parser 1.0.5 with licence check ADR 0018).
- [ ] Overlap with `fs-signing-openpgp`: `src/openpgp/usable.rs` (key usability: expiry, revocation, flags) duplicates what `fs-lib-signature` decides; make the mail crate ask the same library (keep encrypt, decrypt, generate, Autocrypt, key store here).
- [ ] Live-server tests (Dovecot, gpg; 37 `#[ignore]`) in their own Linux workflow, skipped on Windows with a reason.
- [ ] Not a module yet: implement the ONE module trait or extend a base (CLAUDE.md §7a.5) after the provider contract exists.
- [ ] Files over 200 lines (check_rust_rules warnings, 24): split when touched.
- [ ] Move the first-slice branch to `main` after review.
