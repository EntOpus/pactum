use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::types::ResourceType;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct License {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub resource_type: ResourceType,
    pub withdrawable: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LicenseVersion {
    pub id: Uuid,
    pub license_id: Uuid,
    pub version: String,
    pub content_ref: String,
    pub effective_date: DateTime<Utc>,
    pub superseded_date: Option<DateTime<Utc>>,
    pub published_by: String,
    pub created_at: DateTime<Utc>,
}

impl LicenseVersion {
    pub fn is_current(&self) -> bool {
        self.superseded_date.is_none()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Acceptance {
    pub id: Uuid,
    pub license_version_id: Uuid,
    pub subject_id: String,
    pub accepted_at: DateTime<Utc>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub context: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Withdrawal {
    pub id: Uuid,
    pub license_id: Uuid,
    pub subject_id: String,
    pub withdrawn_at: DateTime<Utc>,
    pub reason: Option<String>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLog {
    pub id: Uuid,
    pub entity_type: String,
    pub entity_id: Uuid,
    pub action: String,
    pub user_id: String,
    pub changes: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_license_version(superseded: bool) -> LicenseVersion {
        LicenseVersion {
            id: Uuid::new_v4(),
            license_id: Uuid::new_v4(),
            version: "1.0".to_string(),
            content_ref: "s3://bucket/eula-1.0.md".to_string(),
            effective_date: Utc::now(),
            superseded_date: if superseded { Some(Utc::now()) } else { None },
            published_by: "admin".to_string(),
            created_at: Utc::now(),
        }
    }

    #[test]
    fn test_license_version_is_current_true() {
        let v = sample_license_version(false);
        assert!(v.is_current());
    }

    #[test]
    fn test_license_version_is_current_false() {
        let v = sample_license_version(true);
        assert!(!v.is_current());
    }

    #[test]
    fn test_license_serde_roundtrip() {
        let license = License {
            id: Uuid::new_v4(),
            slug: "test-eula".to_string(),
            name: "Test EULA".to_string(),
            description: Some("A test license".to_string()),
            resource_type: ResourceType::SoftwareArtifact,
            withdrawable: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let json = serde_json::to_string(&license).unwrap();
        let deserialized: License = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.slug, license.slug);
        assert_eq!(deserialized.name, license.name);
        assert_eq!(deserialized.withdrawable, license.withdrawable);
    }

    #[test]
    fn test_acceptance_serde_roundtrip() {
        let acceptance = Acceptance {
            id: Uuid::new_v4(),
            license_version_id: Uuid::new_v4(),
            subject_id: "user-123".to_string(),
            accepted_at: Utc::now(),
            ip_address: Some("192.168.1.1".to_string()),
            user_agent: Some("Mozilla/5.0".to_string()),
            context: Some(serde_json::json!({"source": "web"})),
        };
        let json = serde_json::to_string(&acceptance).unwrap();
        let deserialized: Acceptance = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.subject_id, acceptance.subject_id);
        assert_eq!(deserialized.ip_address, acceptance.ip_address);
    }

    #[test]
    fn test_withdrawal_serde_roundtrip() {
        let withdrawal = Withdrawal {
            id: Uuid::new_v4(),
            license_id: Uuid::new_v4(),
            subject_id: "user-123".to_string(),
            withdrawn_at: Utc::now(),
            reason: Some("No longer needed".to_string()),
            ip_address: None,
            user_agent: None,
        };
        let json = serde_json::to_string(&withdrawal).unwrap();
        let deserialized: Withdrawal = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.subject_id, withdrawal.subject_id);
        assert_eq!(deserialized.reason, withdrawal.reason);
    }

    #[test]
    fn test_audit_log_serde_roundtrip() {
        let log = AuditLog {
            id: Uuid::new_v4(),
            entity_type: "license".to_string(),
            entity_id: Uuid::new_v4(),
            action: "license_created".to_string(),
            user_id: "admin".to_string(),
            changes: serde_json::json!({"name": "New License"}),
            created_at: Utc::now(),
        };
        let json = serde_json::to_string(&log).unwrap();
        let deserialized: AuditLog = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized.entity_type, log.entity_type);
        assert_eq!(deserialized.action, log.action);
    }
}
