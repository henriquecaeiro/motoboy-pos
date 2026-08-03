use thiserror::Error;

#[derive(Debug, Error)]
pub enum MotoStockError {
    #[error("MotoStock URL is invalid: {0}")]
    InvalidUrl(String),
    #[error("MotoStock timeout is invalid")]
    InvalidTimeout,
    #[error("MotoStock client could not be created")]
    ClientBuild,
    #[error("MotoStock API connection failed")]
    Connection,
    #[error("MotoStock API request timed out")]
    Timeout,
    #[error("MotoStock API returned HTTP {status}: {message}")]
    Http { status: u16, message: String },
    #[error("MotoStock API returned invalid JSON")]
    InvalidResponse,
    #[error("MotoStock API returned an unexpected response")]
    UnexpectedResponse,
}

impl MotoStockError {
    pub fn friendly_message(&self) -> String {
        match self {
            Self::InvalidUrl(message) => format!("Endereço da API inválido: {message}"),
            Self::InvalidTimeout => "O timeout da API deve estar entre 1 e 120 segundos.".into(),
            Self::ClientBuild => "Não foi possível configurar o cliente MotoStock.".into(),
            Self::Connection => "MotoStock API indisponível ou conexão recusada.".into(),
            Self::Timeout => "MotoStock API não respondeu dentro do timeout.".into(),
            Self::Http { status, message } => {
                format!("MotoStock API retornou HTTP {status}: {message}")
            }
            Self::InvalidResponse => "MotoStock API retornou dados inválidos.".into(),
            Self::UnexpectedResponse => "MotoStock API retornou uma resposta inesperada.".into(),
        }
    }
}
