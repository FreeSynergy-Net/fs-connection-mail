# Open work – fs-connection-mail

- [ ] Adapt to the message-provider contract and the 0.7.x interfaces (MB-5 O8): 41 API construction sites, one upgrade commit (pgp 0.22, mail-parser 1.0.5 with licence check ADR 0018).
- [ ] Before the first tag: port off the old pins (interfaces v0.0.27, objects v0.0.6, taken as they were in the legacy repository) to the current objects 0.3 and interfaces 0.7 lines; no tag on the old pins.
- [ ] Overlap with `fs-signing-openpgp`: `src/openpgp/usable.rs` (key usability: expiry, revocation, flags) duplicates what `fs-lib-signature` decides; make the mail crate ask the same library (keep encrypt, decrypt, generate, Autocrypt, key store here).
- [ ] Windows job red on one timing test: `tests/imap_faults.rs` `a_slow_mail_that_keeps_moving_arrives` ("no connection within 400ms": connect and TLS share the 400 ms idle timeout; probably slow `localhost` resolution on the runner). Give the test a connect margin or split connect and idle timeouts in the fetch code; first check with a Windows run.
- [ ] Live-server tests (Dovecot, gpg; 37 `#[ignore]`) in their own Linux workflow, skipped on Windows with a reason.
- [ ] Not a module yet: implement the ONE module trait or extend a base (CLAUDE.md §7a.5) after the provider contract exists.
- [ ] Files over 200 lines (check_rust_rules warnings, 24): split when touched.
- [ ] Move the first-slice branch to `main` after review.
- [ ] 21.12. Mail connection move from legacy messages · Move fs-messages-mail (12,533 lines) onto the new repository on the old pins, one move at a time; the overlap with the signing repository is checked first
- [x] 23.12. Move 6 catch-up done as a port (registry deps fs-message 0.2, fs-objects 0.5.1, fs-kernel-interfaces 0.8.6; owned stores in the tests); the owner of the frozen list (C16) was told.
