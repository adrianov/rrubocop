//! Rails/UniqBeforePluck — prefer `distinct.pluck` over `pluck.uniq`.

mod detect;

pub use detect::UniqBeforePluck;
