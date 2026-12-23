//! Owned stores for tests: since fs-objects 0.5 a store with no owner accepts no write.
//!
//! Pattern: Test Data Builder – the one owner and the options of an owned store, so no test builds its own.
#![allow(dead_code)] // each test file uses a different subset

use fs_kernel_types::BasicValue as _;
use fs_objects::{OpenOptions, PersonRef, TursoStore};

/// The owner of every test store.
pub fn owner() -> PersonRef {
    PersonRef {
        id: fs_kernel_types::Reference::parse("https://local.invalid/users/owner")
            .expect("a valid owner IRI"),
        art: fs_kernel_types::PersonArt::Person,
        abzug: None,
    }
}

/// The options of an owned, plain (unencrypted) test store.
pub fn owned_options() -> OpenOptions {
    OpenOptions::default()
        .with_sensitive_unencrypted()
        .with_owner(owner())
}

/// The options of an owned store that refuses sensitive objects (the default of a plain file).
pub fn plain_options() -> OpenOptions {
    OpenOptions::default().with_owner(owner())
}

/// An owned in-memory store (what `TursoStore::open_in_memory` was before fs-objects 0.5).
pub async fn memory_store() -> TursoStore {
    TursoStore::open_with(":memory:", owned_options())
        .await
        .expect("an in-memory store")
}
