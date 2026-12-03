//! Rails/NotNullColumn — don't add NOT NULL columns without defaults.

mod detect;

pub use detect::NotNullColumn;
