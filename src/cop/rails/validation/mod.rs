//! Rails/Validation — prefer `validates :x, presence: true` over `validates_presence_of`.

mod detect;

pub use detect::Validation;
