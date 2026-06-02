pub mod error;
pub mod note;
pub mod vault;
pub mod config;
pub mod link;
pub mod tag;

pub use error::{IronError, Result};
pub use note::Note;
pub use vault::Vault;
pub use config::Config;
pub use link::WikiLink;
pub use tag::Tag;
