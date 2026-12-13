pub mod part1;
pub mod part2;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{context}: {source}")]
    Context {
        context: String,
        #[source]
        source: Box<Self>,
    },

    #[error(transparent)]
    ParseInt(#[from] std::num::ParseIntError),
}

pub type Result<T> = std::result::Result<T, Error>;

pub trait Context<T> {
    fn context(
        self,
        context: impl std::fmt::Display,
    ) -> Result<T>;
}

impl<T, E> Context<T> for std::result::Result<T, E>
where
    E: Into<Error>,
{
    fn context(
        self,
        context: impl std::fmt::Display,
    ) -> Result<T> {
        self.map_err(|err| Error::Context {
            context: context.to_string(),
            source: Box::new(err.into()),
        })
    }
}
