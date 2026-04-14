use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::models::{License, LicenseVersion};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResourceType {
    SoftwareArtifact,
    MediaAsset,
    Documentation,
    Feature,
    MarketingCommunication,
    DataProcessing,
    General,
}

impl std::fmt::Display for ResourceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ResourceType::SoftwareArtifact => write!(f, "software_artifact"),
            ResourceType::MediaAsset => write!(f, "media_asset"),
            ResourceType::Documentation => write!(f, "documentation"),
            ResourceType::Feature => write!(f, "feature"),
            ResourceType::MarketingCommunication => write!(f, "marketing_communication"),
            ResourceType::DataProcessing => write!(f, "data_processing"),
            ResourceType::General => write!(f, "general"),
        }
    }
}

impl std::str::FromStr for ResourceType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "software_artifact" => Ok(ResourceType::SoftwareArtifact),
            "media_asset" => Ok(ResourceType::MediaAsset),
            "documentation" => Ok(ResourceType::Documentation),
            "feature" => Ok(ResourceType::Feature),
            "marketing_communication" => Ok(ResourceType::MarketingCommunication),
            "data_processing" => Ok(ResourceType::DataProcessing),
            "general" => Ok(ResourceType::General),
            _ => Err(format!("unknown resource type: {s}")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "status")]
pub enum ConsentStatus {
    Active {
        accepted_at: DateTime<Utc>,
        license_version: String,
    },
    Withdrawn {
        accepted_at: DateTime<Utc>,
        withdrawn_at: DateTime<Utc>,
        reason: Option<String>,
    },
    NotGiven {
        license: License,
        current_version: Box<LicenseVersion>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditAction {
    LicenseCreated,
    LicenseUpdated,
    LicenseVersionPublished,
    AcceptanceRecorded,
    BulkAcceptanceRecorded,
    ConsentWithdrawn,
}

impl std::fmt::Display for AuditAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AuditAction::LicenseCreated => write!(f, "license_created"),
            AuditAction::LicenseUpdated => write!(f, "license_updated"),
            AuditAction::LicenseVersionPublished => write!(f, "license_version_published"),
            AuditAction::AcceptanceRecorded => write!(f, "acceptance_recorded"),
            AuditAction::BulkAcceptanceRecorded => write!(f, "bulk_acceptance_recorded"),
            AuditAction::ConsentWithdrawn => write!(f, "consent_withdrawn"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pagination {
    pub limit: i32,
    pub offset: i32,
}

impl Default for Pagination {
    fn default() -> Self {
        Self {
            limit: 50,
            offset: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginatedResponse<T> {
    pub items: Vec<T>,
    pub total_count: i64,
    pub has_more: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resource_type_display() {
        assert_eq!(ResourceType::SoftwareArtifact.to_string(), "software_artifact");
        assert_eq!(ResourceType::MediaAsset.to_string(), "media_asset");
        assert_eq!(ResourceType::Documentation.to_string(), "documentation");
        assert_eq!(ResourceType::Feature.to_string(), "feature");
        assert_eq!(ResourceType::MarketingCommunication.to_string(), "marketing_communication");
        assert_eq!(ResourceType::DataProcessing.to_string(), "data_processing");
        assert_eq!(ResourceType::General.to_string(), "general");
    }

    #[test]
    fn test_resource_type_from_str() {
        assert_eq!("software_artifact".parse::<ResourceType>().unwrap(), ResourceType::SoftwareArtifact);
        assert_eq!("media_asset".parse::<ResourceType>().unwrap(), ResourceType::MediaAsset);
        assert_eq!("documentation".parse::<ResourceType>().unwrap(), ResourceType::Documentation);
        assert_eq!("feature".parse::<ResourceType>().unwrap(), ResourceType::Feature);
        assert_eq!("marketing_communication".parse::<ResourceType>().unwrap(), ResourceType::MarketingCommunication);
        assert_eq!("data_processing".parse::<ResourceType>().unwrap(), ResourceType::DataProcessing);
        assert_eq!("general".parse::<ResourceType>().unwrap(), ResourceType::General);
    }

    #[test]
    fn test_resource_type_from_str_invalid() {
        assert!("unknown".parse::<ResourceType>().is_err());
        assert!("".parse::<ResourceType>().is_err());
        assert!("SOFTWARE_ARTIFACT".parse::<ResourceType>().is_err());
    }

    #[test]
    fn test_resource_type_roundtrip() {
        let variants = [
            ResourceType::SoftwareArtifact,
            ResourceType::MediaAsset,
            ResourceType::Documentation,
            ResourceType::Feature,
            ResourceType::MarketingCommunication,
            ResourceType::DataProcessing,
            ResourceType::General,
        ];
        for variant in &variants {
            let s = variant.to_string();
            assert_eq!(&s.parse::<ResourceType>().unwrap(), variant);
        }
    }

    #[test]
    fn test_audit_action_display() {
        assert_eq!(AuditAction::LicenseCreated.to_string(), "license_created");
        assert_eq!(AuditAction::LicenseUpdated.to_string(), "license_updated");
        assert_eq!(AuditAction::LicenseVersionPublished.to_string(), "license_version_published");
        assert_eq!(AuditAction::AcceptanceRecorded.to_string(), "acceptance_recorded");
        assert_eq!(AuditAction::BulkAcceptanceRecorded.to_string(), "bulk_acceptance_recorded");
        assert_eq!(AuditAction::ConsentWithdrawn.to_string(), "consent_withdrawn");
    }

    #[test]
    fn test_pagination_default() {
        let p = Pagination::default();
        assert_eq!(p.limit, 50);
        assert_eq!(p.offset, 0);
    }

    #[test]
    fn test_resource_type_serde_roundtrip() {
        let rt = ResourceType::SoftwareArtifact;
        let json = serde_json::to_string(&rt).unwrap();
        let deserialized: ResourceType = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, rt);
    }

    #[test]
    fn test_paginated_response() {
        let resp = PaginatedResponse {
            items: vec![1, 2, 3],
            total_count: 10,
            has_more: true,
        };
        assert_eq!(resp.items.len(), 3);
        assert_eq!(resp.total_count, 10);
        assert!(resp.has_more);
    }
}
