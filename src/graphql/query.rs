use async_graphql::*;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::types::ResourceType;
use crate::models::{Acceptance, AuditLog, License, LicenseVersion, Withdrawal};

use crate::AppState;

pub struct QueryRoot;

// --- GraphQL output types ---

#[derive(SimpleObject)]
pub struct GqlLicense {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub resource_type: GqlResourceType,
    pub withdrawable: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub current_version: Option<GqlLicenseVersion>,
    pub all_versions: Vec<GqlLicenseVersion>,
}

#[derive(SimpleObject, Clone)]
pub struct GqlLicenseVersion {
    pub id: Uuid,
    pub license_id: Uuid,
    pub version: String,
    pub content_ref: String,
    pub effective_date: DateTime<Utc>,
    pub superseded_date: Option<DateTime<Utc>>,
    pub published_by: String,
    pub created_at: DateTime<Utc>,
    pub is_current: bool,
}

#[derive(SimpleObject)]
pub struct GqlAcceptance {
    pub id: Uuid,
    pub license_version_id: Uuid,
    pub subject_id: String,
    pub accepted_at: DateTime<Utc>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub context: Option<serde_json::Value>,
}

#[derive(SimpleObject)]
pub struct GqlWithdrawal {
    pub id: Uuid,
    pub license_id: Uuid,
    pub subject_id: String,
    pub withdrawn_at: DateTime<Utc>,
    pub reason: Option<String>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
pub enum GqlResourceType {
    SoftwareArtifact,
    MediaAsset,
    Documentation,
    Feature,
    MarketingCommunication,
    DataProcessing,
    General,
}

impl From<ResourceType> for GqlResourceType {
    fn from(rt: ResourceType) -> Self {
        match rt {
            ResourceType::SoftwareArtifact => GqlResourceType::SoftwareArtifact,
            ResourceType::MediaAsset => GqlResourceType::MediaAsset,
            ResourceType::Documentation => GqlResourceType::Documentation,
            ResourceType::Feature => GqlResourceType::Feature,
            ResourceType::MarketingCommunication => GqlResourceType::MarketingCommunication,
            ResourceType::DataProcessing => GqlResourceType::DataProcessing,
            ResourceType::General => GqlResourceType::General,
        }
    }
}

impl GqlResourceType {
    pub fn to_db_str(&self) -> &'static str {
        match self {
            GqlResourceType::SoftwareArtifact => "software_artifact",
            GqlResourceType::MediaAsset => "media_asset",
            GqlResourceType::Documentation => "documentation",
            GqlResourceType::Feature => "feature",
            GqlResourceType::MarketingCommunication => "marketing_communication",
            GqlResourceType::DataProcessing => "data_processing",
            GqlResourceType::General => "general",
        }
    }
}

// --- From impls: domain -> GraphQL types ---

impl From<LicenseVersion> for GqlLicenseVersion {
    fn from(v: LicenseVersion) -> Self {
        let is_current = v.is_current();
        Self {
            id: v.id,
            license_id: v.license_id,
            version: v.version,
            content_ref: v.content_ref,
            effective_date: v.effective_date,
            superseded_date: v.superseded_date,
            published_by: v.published_by,
            created_at: v.created_at,
            is_current,
        }
    }
}

impl From<Acceptance> for GqlAcceptance {
    fn from(a: Acceptance) -> Self {
        Self {
            id: a.id,
            license_version_id: a.license_version_id,
            subject_id: a.subject_id,
            accepted_at: a.accepted_at,
            ip_address: a.ip_address,
            user_agent: a.user_agent,
            context: a.context,
        }
    }
}

impl From<Withdrawal> for GqlWithdrawal {
    fn from(w: Withdrawal) -> Self {
        Self {
            id: w.id,
            license_id: w.license_id,
            subject_id: w.subject_id,
            withdrawn_at: w.withdrawn_at,
            reason: w.reason,
            ip_address: w.ip_address,
            user_agent: w.user_agent,
        }
    }
}

// --- Consent status types (GraphQL union) ---

#[derive(Union)]
pub enum GqlConsentStatus {
    Active(GqlActive),
    Withdrawn(GqlWithdrawn),
    NotGiven(GqlNotGiven),
}

#[derive(SimpleObject)]
pub struct GqlActive {
    pub accepted_at: DateTime<Utc>,
    pub license_version: String,
}

#[derive(SimpleObject)]
pub struct GqlWithdrawn {
    pub accepted_at: DateTime<Utc>,
    pub withdrawn_at: DateTime<Utc>,
    pub reason: Option<String>,
}

#[derive(SimpleObject)]
pub struct GqlNotGiven {
    pub license_slug: String,
    pub license_name: String,
    pub current_version: Option<GqlLicenseVersion>,
}

#[derive(SimpleObject)]
pub struct GqlConsentCheck {
    pub license_slug: String,
    pub status: GqlConsentStatus,
}

// --- Consent event union for history ---

#[derive(Union)]
pub enum GqlConsentEvent {
    Acceptance(GqlAcceptance),
    Withdrawal(GqlWithdrawal),
}

// --- Pagination types ---

#[derive(InputObject)]
pub struct PaginationInput {
    #[graphql(default = 50)]
    pub limit: i32,
    #[graphql(default = 0)]
    pub offset: i32,
}

#[derive(SimpleObject)]
pub struct GqlLicenseConnection {
    pub items: Vec<GqlLicense>,
    pub total_count: i64,
    pub has_more: bool,
}

#[derive(SimpleObject)]
pub struct GqlConsentEventConnection {
    pub items: Vec<GqlConsentEvent>,
    pub total_count: i64,
    pub has_more: bool,
}

// --- Audit log types ---

#[derive(SimpleObject)]
pub struct GqlAuditLog {
    pub id: Uuid,
    pub entity_type: String,
    pub entity_id: Uuid,
    pub action: String,
    pub user_id: String,
    pub changes: serde_json::Value,
    pub created_at: DateTime<Utc>,
}

impl From<AuditLog> for GqlAuditLog {
    fn from(a: AuditLog) -> Self {
        Self {
            id: a.id,
            entity_type: a.entity_type,
            entity_id: a.entity_id,
            action: a.action,
            user_id: a.user_id,
            changes: a.changes,
            created_at: a.created_at,
        }
    }
}

#[derive(SimpleObject)]
pub struct GqlAuditLogConnection {
    pub items: Vec<GqlAuditLog>,
    pub total_count: i64,
    pub has_more: bool,
}

// --- Helper: build GqlLicense from domain License + loaded versions ---

pub(crate) fn build_gql_license(
    license: License,
    current_version: Option<LicenseVersion>,
    all_versions: Vec<LicenseVersion>,
) -> GqlLicense {
    GqlLicense {
        id: license.id,
        slug: license.slug,
        name: license.name,
        description: license.description,
        resource_type: license.resource_type.into(),
        withdrawable: license.withdrawable,
        created_at: license.created_at,
        updated_at: license.updated_at,
        current_version: current_version.map(Into::into),
        all_versions: all_versions.into_iter().map(Into::into).collect(),
    }
}

/// Load versions and build a GqlLicense. Used when you have a single license.
pub(crate) async fn build_gql_license_from_db(
    state: &AppState,
    license: License,
) -> Result<GqlLicense> {
    let current_version = state
        .repos
        .licenses()
        .get_current_version(license.id)
        .await
        .map_err(|e| Error::new(e.to_string()))?;
    let all_versions = state
        .repos
        .licenses()
        .get_all_versions(license.id)
        .await
        .map_err(|e| Error::new(e.to_string()))?;

    Ok(build_gql_license(license, current_version, all_versions))
}

// --- Helper: resolve consent status ---

async fn resolve_consent_status(
    state: &AppState,
    subject_id: &str,
    license_slug: &str,
) -> Result<GqlConsentStatus> {
    let repos = &state.repos;

    let license = repos
        .licenses()
        .get_license_by_slug(license_slug)
        .await
        .map_err(|e| Error::new(e.to_string()))?
        .ok_or_else(|| Error::new(format!("License not found: {}", license_slug)))?;

    let current_version = repos
        .licenses()
        .get_current_version(license.id)
        .await
        .map_err(|e| Error::new(e.to_string()))?;

    let current_version = match current_version {
        Some(v) => v,
        None => {
            return Ok(GqlConsentStatus::NotGiven(GqlNotGiven {
                license_slug: license.slug,
                license_name: license.name,
                current_version: None,
            }));
        }
    };

    let acceptance = repos
        .acceptances()
        .get_latest_acceptance(subject_id, current_version.id)
        .await
        .map_err(|e| Error::new(e.to_string()))?;

    let acceptance = match acceptance {
        Some(a) => a,
        None => {
            return Ok(GqlConsentStatus::NotGiven(GqlNotGiven {
                license_slug: license.slug,
                license_name: license.name,
                current_version: Some(current_version.into()),
            }));
        }
    };

    if !license.withdrawable {
        return Ok(GqlConsentStatus::Active(GqlActive {
            accepted_at: acceptance.accepted_at,
            license_version: current_version.version,
        }));
    }

    let withdrawal = repos
        .withdrawals()
        .get_latest_withdrawal(subject_id, license.id)
        .await
        .map_err(|e| Error::new(e.to_string()))?;

    match withdrawal {
        None => Ok(GqlConsentStatus::Active(GqlActive {
            accepted_at: acceptance.accepted_at,
            license_version: current_version.version,
        })),
        Some(w) if w.withdrawn_at > acceptance.accepted_at => {
            Ok(GqlConsentStatus::Withdrawn(GqlWithdrawn {
                accepted_at: acceptance.accepted_at,
                withdrawn_at: w.withdrawn_at,
                reason: w.reason,
            }))
        }
        Some(_) => Ok(GqlConsentStatus::Active(GqlActive {
            accepted_at: acceptance.accepted_at,
            license_version: current_version.version,
        })),
    }
}

// --- Cross-user authorization ---

use crate::middleware::SubjectContext;

/// If the caller is querying another user's consent data, check Keto for consent:*#view.
/// Self-queries and service-to-service calls (no auth context) are always allowed.
async fn check_cross_user_access(
    state: &AppState,
    ctx: &Context<'_>,
    queried_subject_id: &str,
) -> Result<()> {
    if let Ok(caller) = ctx.data::<SubjectContext>()
        && caller.subject_id != queried_subject_id
    {
        state
            .keto
            .require_permission("consent", "*", "view", &caller.subject_id)
            .await
            .map_err(|e| Error::new(e.to_string()))?;
    }
    Ok(())
}

// --- Query resolvers ---

#[Object]
impl QueryRoot {
    /// Primary gate query: does this subject have active consent for this license?
    async fn consent_status(
        &self,
        ctx: &Context<'_>,
        subject_id: String,
        license_slug: String,
    ) -> Result<GqlConsentStatus> {
        let state = ctx.data::<AppState>()?;
        check_cross_user_access(state, ctx, &subject_id).await?;
        resolve_consent_status(state, &subject_id, &license_slug).await
    }

    /// Which licenses has this subject NOT yet given active consent for?
    async fn pending_consents(
        &self,
        ctx: &Context<'_>,
        subject_id: String,
    ) -> Result<Vec<GqlLicense>> {
        let state = ctx.data::<AppState>()?;
        check_cross_user_access(state, ctx, &subject_id).await?;
        let all_licenses = state
            .repos
            .licenses()
            .list_all_licenses()
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        // Batch-load all versions in two queries instead of 2*N
        let license_ids: Vec<Uuid> = all_licenses.iter().map(|l| l.id).collect();
        let all_versions_map = state
            .repos
            .licenses()
            .get_versions_for_licenses(&license_ids)
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        let mut pending = Vec::new();
        for license in all_licenses {
            let status = resolve_consent_status(state, &subject_id, &license.slug).await?;
            if !matches!(status, GqlConsentStatus::Active(_)) {
                let versions = all_versions_map
                    .get(&license.id)
                    .cloned()
                    .unwrap_or_default();
                let current_version = versions.iter().find(|v| v.is_current()).cloned();
                pending.push(build_gql_license(license, current_version, versions));
            }
        }

        Ok(pending)
    }

    /// Check consent status for multiple licenses at once.
    async fn consent_status_all(
        &self,
        ctx: &Context<'_>,
        subject_id: String,
        license_slugs: Vec<String>,
    ) -> Result<Vec<GqlConsentCheck>> {
        let state = ctx.data::<AppState>()?;
        check_cross_user_access(state, ctx, &subject_id).await?;
        let mut results = Vec::with_capacity(license_slugs.len());

        for slug in &license_slugs {
            let status = resolve_consent_status(state, &subject_id, slug).await?;
            results.push(GqlConsentCheck {
                license_slug: slug.clone(),
                status,
            });
        }

        Ok(results)
    }

    /// Full consent history for a subject (acceptances and withdrawals),
    /// optionally filtered by license.
    async fn consent_history(
        &self,
        ctx: &Context<'_>,
        subject_id: String,
        license_slug: Option<String>,
        #[graphql(default)] pagination: Option<PaginationInput>,
    ) -> Result<GqlConsentEventConnection> {
        let state = ctx.data::<AppState>()?;
        check_cross_user_access(state, ctx, &subject_id).await?;
        let pagination = pagination.unwrap_or(PaginationInput {
            limit: 50,
            offset: 0,
        });
        let core_pagination = crate::types::Pagination {
            limit: pagination.limit,
            offset: pagination.offset,
        };

        let acceptances = match &license_slug {
            Some(slug) => state
                .repos
                .acceptances()
                .get_acceptances_by_subject_and_license(&subject_id, slug, &core_pagination)
                .await
                .map_err(|e| Error::new(e.to_string()))?,
            None => state
                .repos
                .acceptances()
                .get_acceptances_by_subject(&subject_id, &core_pagination)
                .await
                .map_err(|e| Error::new(e.to_string()))?,
        };

        let withdrawals = match &license_slug {
            Some(slug) => state
                .repos
                .withdrawals()
                .get_withdrawals_by_subject_and_license(&subject_id, slug, &core_pagination)
                .await
                .map_err(|e| Error::new(e.to_string()))?,
            None => state
                .repos
                .withdrawals()
                .get_withdrawals_by_subject(&subject_id, &core_pagination)
                .await
                .map_err(|e| Error::new(e.to_string()))?,
        };

        let mut events: Vec<GqlConsentEvent> = Vec::new();

        for a in acceptances.items {
            events.push(GqlConsentEvent::Acceptance(a.into()));
        }

        for w in withdrawals.items {
            events.push(GqlConsentEvent::Withdrawal(w.into()));
        }

        // Sort by timestamp descending
        events.sort_by(|a, b| {
            let ts_a = match a {
                GqlConsentEvent::Acceptance(a) => a.accepted_at,
                GqlConsentEvent::Withdrawal(w) => w.withdrawn_at,
            };
            let ts_b = match b {
                GqlConsentEvent::Acceptance(a) => a.accepted_at,
                GqlConsentEvent::Withdrawal(w) => w.withdrawn_at,
            };
            ts_b.cmp(&ts_a)
        });

        let total_count = acceptances.total_count + withdrawals.total_count;

        Ok(GqlConsentEventConnection {
            items: events,
            total_count,
            has_more: acceptances.has_more || withdrawals.has_more,
        })
    }

    /// Get a license by its slug.
    async fn license(
        &self,
        ctx: &Context<'_>,
        slug: String,
    ) -> Result<Option<GqlLicense>> {
        let state = ctx.data::<AppState>()?;
        let license = state
            .repos
            .licenses()
            .get_license_by_slug(&slug)
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        match license {
            None => Ok(None),
            Some(license) => Ok(Some(build_gql_license_from_db(state, license).await?)),
        }
    }

    /// Get a license by internal ID.
    async fn license_by_id(
        &self,
        ctx: &Context<'_>,
        id: Uuid,
    ) -> Result<Option<GqlLicense>> {
        let state = ctx.data::<AppState>()?;
        let license = state
            .repos
            .licenses()
            .get_license_by_id(id)
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        match license {
            None => Ok(None),
            Some(license) => Ok(Some(build_gql_license_from_db(state, license).await?)),
        }
    }

    /// List all licenses, optionally filtered by resource type.
    async fn licenses(
        &self,
        ctx: &Context<'_>,
        resource_type: Option<GqlResourceType>,
        #[graphql(default)] pagination: Option<PaginationInput>,
    ) -> Result<GqlLicenseConnection> {
        let state = ctx.data::<AppState>()?;
        let pagination = pagination.unwrap_or(PaginationInput {
            limit: 50,
            offset: 0,
        });
        let core_pagination = crate::types::Pagination {
            limit: pagination.limit,
            offset: pagination.offset,
        };

        let rt_str = resource_type.as_ref().map(|rt| rt.to_db_str());
        let result = state
            .repos
            .licenses()
            .list_licenses(rt_str, &core_pagination)
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        // Batch-load versions for all licenses in the page
        let license_ids: Vec<Uuid> = result.items.iter().map(|l| l.id).collect();
        let all_versions_map = state
            .repos
            .licenses()
            .get_versions_for_licenses(&license_ids)
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        let items: Vec<GqlLicense> = result
            .items
            .into_iter()
            .map(|license| {
                let versions = all_versions_map
                    .get(&license.id)
                    .cloned()
                    .unwrap_or_default();
                let current_version = versions.iter().find(|v| v.is_current()).cloned();
                build_gql_license(license, current_version, versions)
            })
            .collect();

        Ok(GqlLicenseConnection {
            items,
            total_count: result.total_count,
            has_more: result.has_more,
        })
    }

    /// Query audit logs. Requires consent:*#view permission.
    async fn audit_logs(
        &self,
        ctx: &Context<'_>,
        entity_type: Option<String>,
        entity_id: Option<Uuid>,
        #[graphql(default)] pagination: Option<PaginationInput>,
    ) -> Result<GqlAuditLogConnection> {
        let state = ctx.data::<AppState>()?;
        let subject = ctx
            .data::<SubjectContext>()
            .map_err(|_| Error::new("Authentication required"))?;

        state
            .keto
            .require_permission("consent", "*", "view", &subject.subject_id)
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        let pagination = pagination.unwrap_or(PaginationInput {
            limit: 50,
            offset: 0,
        });
        let core_pagination = crate::types::Pagination {
            limit: pagination.limit,
            offset: pagination.offset,
        };

        let result = state
            .repos
            .audit()
            .get_audit_logs(
                entity_type.as_deref(),
                entity_id,
                &core_pagination,
            )
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        Ok(GqlAuditLogConnection {
            items: result.items.into_iter().map(Into::into).collect(),
            total_count: result.total_count,
            has_more: result.has_more,
        })
    }
}
