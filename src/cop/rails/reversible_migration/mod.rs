//! Rails/ReversibleMigration — flag irreversible schema statements in `change`.

mod detect;

pub use detect::ReversibleMigration;
