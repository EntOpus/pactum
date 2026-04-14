use chrono::{DateTime, Utc};
use sqlx::FromRow;
use std::str::FromStr;
use uuid::Uuid;

use crate::types::ResourceType;

#[derive(Debug, Clone, FromRow)]
pub struct LicenseRow {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub resource_type: String,
    pub withdrawable: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<LicenseRow> for crate::models::License {
    fn from(row: LicenseRow) -> Self {
        Self {
            id: row.id,
            slug: row.slug,
            name: row.name,
            description: row.description,
            resource_type: ResourceType::from_str(&row.resource_type)
                .unwrap_or(ResourceType::General),
            withdrawable: row.withdrawable,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(Debug, Clone, FromRow)]
pub struct LicenseVersionRow {
    pub id: Uuid,
    pub license_id: Uuid,
    pub version: String,
    pub content_ref: String,
    pub effective_date: DateTime<Utc>,
    pub superseded_date: Option<DateTime<Utc>>,
    pub published_by: String,
    pub created_at: DateTime<Utc>,
}

impl From<LicenseVersionRow> for crate::models::LicenseVersion {
    fn from(row: LicenseVersionRow) -> Self {
        Self {
            id: row.id,
            license_id: row.license_id,
            version: row.version,
            content_ref: row.content_ref,
            effective_date: row.effective_date,
            superseded_date: row.superseded_date,
            published_by: row.published_by,
            created_at: row.created_at,
        }
    }
}

#[derive(Debug, Clone, FromRow)]
pub struct AcceptanceRow {
    pub id: Uuid,
    pub license_version_id: Uuid,
    pub subject_id: String,
    pub accepted_at: DateTime<Utc>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub context: Option<serde_json::Value>,
}

impl From<AcceptanceRow> for crate::models::Acceptance {
    fn from(row: AcceptanceRow) -> Self {
        Self {
            id: row.id,
            license_version_id: row.license_version_id,
            subject_id: row.subject_id,
            accepted_at: row.accepted_at,
            ip_address: row.ip_address,
            user_agent: row.user_agent,
            context: row.context,
        }
    }
}

#[derive(Debug, Clone, FromRow)]
pub struct WithdrawalRow {
    pub id: Uuid,
    pub license_id: Uuid,
    pub subject_id: String,
    pub withdrawn_at: DateTime<Utc>,
    pub reason: Option<String>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

impl From<WithdrawalRow> for crate::models::Withdrawal {
    fn from(row: WithdrawalRow) -> Self {
        Self {
            id: row.id,
            license_id: row.license_id,
            subject_id: row.subject_id,
            withdrawn_at: row.withdrawn_at,
            reason: row.reason,
            ip_address: row.ip_address,
            user_agent: row.user_agent,
        }
    }
}

#[derive(Debug, Clone, FromRow)]
pub struct AuditLogRow {
    pub id: Uuid,
    pub entity_type: String,
    pub entity_id: Uuid,
    pub action: String,
    pub user_id: String,
    pub changes: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

impl From<AuditLogRow> for crate::models::AuditLog {
    fn from(row: AuditLogRow) -> Self {
        Self {
            id: row.id,
            entity_type: row.entity_type,
            entity_id: row.entity_id,
            action: row.action,
            user_id: row.user_id,
            changes: row.changes,
            created_at: row.created_at,
        }
    }
}
