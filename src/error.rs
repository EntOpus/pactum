use axum::http::StatusCode;
use serde::Serialize;

pub type PactumResult<T> = Result<T, PactumError>;

#[derive(Debug, Clone, Serialize, thiserror::Error)]
#[serde(tag = "error_type")]
pub enum PactumError {
    #[error("License not found: {slug}")]
    LicenseNotFound { slug: String },

    #[error("License already exists: {slug}")]
    LicenseAlreadyExists { slug: String },

    #[error("Version already exists for license {slug}: {version}")]
    VersionAlreadyExists { slug: String, version: String },

    #[error("No current version for license: {slug}")]
    NoCurrentVersion { slug: String },

    #[error("Consent has already been given")]
    AlreadyAccepted,

    #[error("License is not withdrawable: {slug}")]
    NotWithdrawable { slug: String },

    #[error("No active consent to withdraw")]
    NoActiveConsent,

    #[error("Insufficient permissions: {required}")]
    InsufficientPermissions { required: String },

    #[error("Validation error: {message}")]
    ValidationError { message: String },

    #[error("Database error: {message}")]
    DatabaseError { message: String },

    #[error("Internal error: {message}")]
    Internal { message: String },
}

impl PactumError {
    pub fn status_code(&self) -> StatusCode {
        match self {
            PactumError::LicenseNotFound { .. } => StatusCode::NOT_FOUND,
            PactumError::LicenseAlreadyExists { .. } => StatusCode::CONFLICT,
            PactumError::VersionAlreadyExists { .. } => StatusCode::CONFLICT,
            PactumError::NoCurrentVersion { .. } => StatusCode::NOT_FOUND,
            PactumError::AlreadyAccepted => StatusCode::CONFLICT,
            PactumError::NotWithdrawable { .. } => StatusCode::FORBIDDEN,
            PactumError::NoActiveConsent => StatusCode::NOT_FOUND,
            PactumError::InsufficientPermissions { .. } => StatusCode::FORBIDDEN,
            PactumError::ValidationError { .. } => StatusCode::BAD_REQUEST,
            PactumError::DatabaseError { .. } => StatusCode::INTERNAL_SERVER_ERROR,
            PactumError::Internal { .. } => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub fn is_retriable(&self) -> bool {
        matches!(self, PactumError::DatabaseError { .. })
    }

    pub fn is_client_error(&self) -> bool {
        self.status_code().is_client_error()
    }
}

impl From<anyhow::Error> for PactumError {
    fn from(err: anyhow::Error) -> Self {
        PactumError::Internal {
            message: err.to_string(),
        }
    }
}

impl From<serde_json::Error> for PactumError {
    fn from(err: serde_json::Error) -> Self {
        PactumError::Internal {
            message: format!("Serialization error: {}", err),
        }
    }
}

impl From<sqlx::Error> for PactumError {
    fn from(err: sqlx::Error) -> Self {
        match err {
            sqlx::Error::RowNotFound => PactumError::LicenseNotFound {
                slug: "unknown".to_string(),
            },
            _ => PactumError::DatabaseError {
                message: err.to_string(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_status_codes() {
        assert_eq!(
            PactumError::LicenseNotFound { slug: "x".into() }.status_code(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            PactumError::LicenseAlreadyExists { slug: "x".into() }.status_code(),
            StatusCode::CONFLICT
        );
        assert_eq!(
            PactumError::VersionAlreadyExists { slug: "x".into(), version: "1".into() }.status_code(),
            StatusCode::CONFLICT
        );
        assert_eq!(
            PactumError::NoCurrentVersion { slug: "x".into() }.status_code(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(PactumError::AlreadyAccepted.status_code(), StatusCode::CONFLICT);
        assert_eq!(
            PactumError::NotWithdrawable { slug: "x".into() }.status_code(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(PactumError::NoActiveConsent.status_code(), StatusCode::NOT_FOUND);
        assert_eq!(
            PactumError::InsufficientPermissions { required: "x".into() }.status_code(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            PactumError::ValidationError { message: "x".into() }.status_code(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            PactumError::DatabaseError { message: "x".into() }.status_code(),
            StatusCode::INTERNAL_SERVER_ERROR
        );
        assert_eq!(
            PactumError::Internal { message: "x".into() }.status_code(),
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }

    #[test]
    fn test_is_retriable() {
        assert!(PactumError::DatabaseError { message: "x".into() }.is_retriable());
        assert!(!PactumError::Internal { message: "x".into() }.is_retriable());
        assert!(!PactumError::LicenseNotFound { slug: "x".into() }.is_retriable());
    }

    #[test]
    fn test_is_client_error() {
        assert!(PactumError::LicenseNotFound { slug: "x".into() }.is_client_error());
        assert!(PactumError::ValidationError { message: "x".into() }.is_client_error());
        assert!(!PactumError::DatabaseError { message: "x".into() }.is_client_error());
        assert!(!PactumError::Internal { message: "x".into() }.is_client_error());
    }

    #[test]
    fn test_from_anyhow() {
        let err: PactumError = anyhow::anyhow!("boom").into();
        assert!(matches!(err, PactumError::Internal { .. }));
        assert!(err.to_string().contains("boom"));
    }

    #[test]
    fn test_from_serde_json() {
        let json_err = serde_json::from_str::<String>("not-json").unwrap_err();
        let err: PactumError = json_err.into();
        assert!(matches!(err, PactumError::Internal { .. }));
        assert!(err.to_string().contains("Serialization error"));
    }

    #[test]
    fn test_display() {
        assert_eq!(
            PactumError::LicenseNotFound { slug: "eula".into() }.to_string(),
            "License not found: eula"
        );
        assert_eq!(
            PactumError::NotWithdrawable { slug: "eula".into() }.to_string(),
            "License is not withdrawable: eula"
        );
    }
}
