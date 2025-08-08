use thiserror::Error;

#[derive(Debug, Error)]
pub enum RbError {
    #[error("Ring Buffer is full")]
    Full,

    #[error("The additional data will overwrite.")]
    WillOverwrite,

    #[error("Ring Buffer is empty")]
    Empty,
}
