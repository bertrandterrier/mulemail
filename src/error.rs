use thiserror::Error;

#[derive(Debug, Error)]
pub enum FmtError {
    #[error("Unable to parse `{0}`")]
    ParseMail(String),
}
