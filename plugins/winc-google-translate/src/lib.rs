pub mod bing;
pub mod config;
pub mod google;
pub mod lookup;
pub mod translate;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Key(&'static str),
    HttpStatus(u16),
    BingHttpStatus(u16),
}

impl From<&'static str> for Error {
    fn from(key: &'static str) -> Self {
        Self::Key(key)
    }
}

pub type Result<T> = std::result::Result<T, Error>;
