pub mod config;
pub mod google;
pub mod lookup;
pub mod translate;

pub type Result<T> = std::result::Result<T, &'static str>;
