use reqwest::StatusCode;

/// Common error type for anything that can go wrong with this crate
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// HTTP Errors
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    /// Serialisation/Deserialisation Errors
    #[error("unable to serialise/deserialise struct")]
    Serde(#[from] serde_json::Error),

    /// Error returned when the access token has expired
    #[error("Access token has expired!")]
    AuthExpired,

    /// API client errors
    #[error("Client error: {status}: {body}")]
    Client {
        /// The status code of the response
        status: StatusCode,

        /// The body of the response, which usually explains the error
        body: String,
    },

    /// API server errors
    #[error("Server error: {status}: {body}")]
    Server {
        /// The status code of the response
        status: StatusCode,

        /// The body of the response
        body: String,
    },

    /// Any other response which isn't a success
    #[error("Unexpected status: {0}")]
    UnexpectedStatus(StatusCode),
}

impl Error {
    /// The error for a response which isn't a success
    pub(crate) fn from_response(status: StatusCode, body: String) -> Self {
        if status == StatusCode::UNAUTHORIZED {
            Self::AuthExpired
        } else if status.is_client_error() {
            Self::Client { status, body }
        } else if status.is_server_error() {
            Self::Server { status, body }
        } else {
            Self::UnexpectedStatus(status)
        }
    }
}

#[cfg(test)]
mod tests {
    use reqwest::StatusCode;

    use super::Error;

    #[test]
    fn errors_keep_the_response_body() {
        let error = Error::from_response(StatusCode::BAD_REQUEST, "the reason".into());
        assert_eq!(
            error.to_string(),
            "Client error: 400 Bad Request: the reason"
        );

        let error = Error::from_response(StatusCode::BAD_GATEWAY, "the reason".into());
        assert_eq!(
            error.to_string(),
            "Server error: 502 Bad Gateway: the reason"
        );
    }

    #[test]
    fn expired_token() {
        let error = Error::from_response(StatusCode::UNAUTHORIZED, String::new());
        assert!(matches!(error, Error::AuthExpired));
    }

    #[test]
    fn unexpected_status() {
        let error = Error::from_response(StatusCode::NOT_MODIFIED, String::new());
        assert!(matches!(
            error,
            Error::UnexpectedStatus(StatusCode::NOT_MODIFIED)
        ));
    }
}
