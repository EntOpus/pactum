use async_graphql::*;
use chrono::{DateTime, Utc};
use crate::platform_events::{EventResource, PlatformEvent};
use tracing::error;

use crate::AppState;
use crate::graphql::query::{
    build_gql_license_from_db, GqlAcceptance, GqlLicense, GqlLicenseVersion, GqlResourceType,
    GqlWithdrawal,
};
use crate::middleware::SubjectContext;

pub struct MutationRoot;

// --- Input types ---

#[derive(InputObject)]
pub struct RecordAcceptanceInput {
    pub license_slug: String,
    pub context: Option<serde_json::Value>,
}

#[derive(InputObject)]
pub struct RecordBulkAcceptanceInput {
    pub license_slugs: Vec<String>,
    pub context: Option<serde_json::Value>,
}

#[derive(InputObject)]
pub struct WithdrawConsentInput {
    pub license_slug: String,
    pub reason: Option<String>,
}

#[derive(InputObject)]
pub struct CreateLicenseInput {
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub resource_type: GqlResourceType,
    pub withdrawable: bool,
}

#[derive(InputObject)]
pub struct UpdateLicenseInput {
    pub slug: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub resource_type: Option<GqlResourceType>,
}

#[derive(InputObject)]
pub struct PublishLicenseVersionInput {
    pub license_slug: String,
    pub version: String,
    pub content_ref: String,
    pub effective_date: DateTime<Utc>,
}

// --- Helper: get subject from context ---

fn get_subject(ctx: &Context<'_>) -> Result<SubjectContext> {
    ctx.data::<SubjectContext>()
        .cloned()
        .map_err(|_| Error::new("Authentication required: X-Subject-Id header missing"))
}

#[Object]
impl MutationRoot {
    /// Record a single consent acceptance.
    /// Subject ID is extracted from the X-Subject-Id header.
    async fn record_acceptance(
        &self,
        ctx: &Context<'_>,
        input: RecordAcceptanceInput,
    ) -> Result<GqlAcceptance> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        let license = state
            .repos
            .licenses()
            .get_license_by_slug(&input.license_slug)
            .await
            .map_err(|e| Error::new(e.to_string()))?
            .ok_or_else(|| Error::new(format!("License not found: {}", input.license_slug)))?;

        let current_version = state
            .repos
            .licenses()
            .get_current_version(license.id)
            .await
            .map_err(|e| Error::new(e.to_string()))?
            .ok_or_else(|| {
                Error::new(format!(
                    "No current version for license: {}",
                    input.license_slug
                ))
            })?;

        let acceptance = state
            .repos
            .acceptances()
            .record_acceptance(
                current_version.id,
                &subject.subject_id,
                subject.ip_address.as_deref(),
                subject.user_agent.as_deref(),
                input.context.as_ref(),
            )
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        if let Err(e) = state
            .repos
            .audit()
            .create_audit_log(
                "acceptance",
                acceptance.id,
                "acceptance_recorded",
                &subject.subject_id,
                &serde_json::json!({
                    "license_slug": input.license_slug,
                    "license_version": current_version.version,
                }),
            )
            .await
        {
            error!(entity_type = "acceptance", entity_id = %acceptance.id, "Failed to write audit log: {e}");
        }

        state
            .events
            .publish(&PlatformEvent::new(
                "pactum.consent.accepted",
                &subject.subject_id,
                EventResource {
                    resource_type: "acceptance".into(),
                    resource_id: acceptance.id.to_string(),
                    resource_name: Some(input.license_slug.clone()),
                    resource_url: None,
                },
                serde_json::json!({
                    "license_slug": input.license_slug,
                    "version": current_version.version,
                }),
                None,
            ))
            .await;

        Ok(acceptance.into())
    }

    /// Record acceptance of multiple licenses at once.
    async fn record_bulk_acceptance(
        &self,
        ctx: &Context<'_>,
        input: RecordBulkAcceptanceInput,
    ) -> Result<Vec<GqlAcceptance>> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;
        let mut results = Vec::with_capacity(input.license_slugs.len());

        for slug in &input.license_slugs {
            let license = state
                .repos
                .licenses()
                .get_license_by_slug(slug)
                .await
                .map_err(|e| Error::new(e.to_string()))?
                .ok_or_else(|| Error::new(format!("License not found: {}", slug)))?;

            let current_version = state
                .repos
                .licenses()
                .get_current_version(license.id)
                .await
                .map_err(|e| Error::new(e.to_string()))?
                .ok_or_else(|| {
                    Error::new(format!("No current version for license: {}", slug))
                })?;

            let acceptance = state
                .repos
                .acceptances()
                .record_acceptance(
                    current_version.id,
                    &subject.subject_id,
                    subject.ip_address.as_deref(),
                    subject.user_agent.as_deref(),
                    input.context.as_ref(),
                )
                .await
                .map_err(|e| Error::new(e.to_string()))?;

            if let Err(e) = state
                .repos
                .audit()
                .create_audit_log(
                    "acceptance",
                    acceptance.id,
                    "bulk_acceptance_recorded",
                    &subject.subject_id,
                    &serde_json::json!({
                        "license_slug": slug,
                        "license_version": current_version.version,
                        "bulk_slugs": input.license_slugs,
                    }),
                )
                .await
            {
                error!(entity_type = "acceptance", entity_id = %acceptance.id, "Failed to write audit log: {e}");
            }

            state
                .events
                .publish(&PlatformEvent::new(
                    "pactum.consent.accepted",
                    &subject.subject_id,
                    EventResource {
                        resource_type: "acceptance".into(),
                        resource_id: acceptance.id.to_string(),
                        resource_name: Some(slug.clone()),
                        resource_url: None,
                    },
                    serde_json::json!({
                        "license_slug": slug,
                        "version": current_version.version,
                    }),
                    None,
                ))
                .await;

            results.push(acceptance.into());
        }

        Ok(results)
    }

    /// Withdraw consent for a withdrawable license.
    /// Returns an error if the license is non-withdrawable.
    async fn withdraw_consent(
        &self,
        ctx: &Context<'_>,
        input: WithdrawConsentInput,
    ) -> Result<GqlWithdrawal> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        let license = state
            .repos
            .licenses()
            .get_license_by_slug(&input.license_slug)
            .await
            .map_err(|e| Error::new(e.to_string()))?
            .ok_or_else(|| Error::new(format!("License not found: {}", input.license_slug)))?;

        if !license.withdrawable {
            return Err(Error::new(format!(
                "Cannot withdraw consent for '{}': this license is non-withdrawable because \
                 it is tied to completed resource downloads. Acceptance of this license was a \
                 precondition for an action that has already been performed.",
                license.name
            )));
        }

        let withdrawal = state
            .repos
            .withdrawals()
            .record_withdrawal(
                license.id,
                &subject.subject_id,
                input.reason.as_deref(),
                subject.ip_address.as_deref(),
                subject.user_agent.as_deref(),
            )
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        if let Err(e) = state
            .repos
            .audit()
            .create_audit_log(
                "withdrawal",
                withdrawal.id,
                "consent_withdrawn",
                &subject.subject_id,
                &serde_json::json!({
                    "license_slug": input.license_slug,
                    "reason": input.reason,
                }),
            )
            .await
        {
            error!(entity_type = "withdrawal", entity_id = %withdrawal.id, "Failed to write audit log: {e}");
        }

        state
            .events
            .publish(&PlatformEvent::new(
                "pactum.consent.withdrawn",
                &subject.subject_id,
                EventResource {
                    resource_type: "withdrawal".into(),
                    resource_id: withdrawal.id.to_string(),
                    resource_name: Some(input.license_slug.clone()),
                    resource_url: None,
                },
                serde_json::json!({
                    "license_slug": input.license_slug,
                    "reason": input.reason,
                }),
                None,
            ))
            .await;

        Ok(withdrawal.into())
    }

    /// Create a new license definition.
    async fn create_license(
        &self,
        ctx: &Context<'_>,
        input: CreateLicenseInput,
    ) -> Result<GqlLicense> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        state
            .keto
            .require_permission("license", "*", "manage", &subject.subject_id)
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        let license = state
            .repos
            .licenses()
            .create_license(
                &input.slug,
                &input.name,
                input.description.as_deref(),
                input.resource_type.to_db_str(),
                input.withdrawable,
            )
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        if let Err(e) = state
            .repos
            .audit()
            .create_audit_log(
                "license",
                license.id,
                "license_created",
                &subject.subject_id,
                &serde_json::json!({
                    "slug": license.slug,
                    "name": license.name,
                    "resource_type": license.resource_type.to_string(),
                    "withdrawable": license.withdrawable,
                }),
            )
            .await
        {
            error!(entity_type = "license", entity_id = %license.id, "Failed to write audit log: {e}");
        }

        state
            .events
            .publish(&PlatformEvent::new(
                "pactum.license.created",
                &subject.subject_id,
                EventResource {
                    resource_type: "license".into(),
                    resource_id: license.id.to_string(),
                    resource_name: Some(license.slug.clone()),
                    resource_url: None,
                },
                serde_json::json!({
                    "slug": license.slug,
                    "name": license.name,
                    "resource_type": license.resource_type.to_string(),
                    "withdrawable": license.withdrawable,
                }),
                None,
            ))
            .await;

        build_gql_license_from_db(state, license).await
    }

    /// Update a license's name, description, or resource type.
    /// The slug and withdrawable flag cannot be changed.
    async fn update_license(
        &self,
        ctx: &Context<'_>,
        input: UpdateLicenseInput,
    ) -> Result<GqlLicense> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        state
            .keto
            .require_permission("license", "*", "manage", &subject.subject_id)
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        let existing = state
            .repos
            .licenses()
            .get_license_by_slug(&input.slug)
            .await
            .map_err(|e| Error::new(e.to_string()))?
            .ok_or_else(|| Error::new(format!("License not found: {}", input.slug)))?;

        let license = state
            .repos
            .licenses()
            .update_license(
                existing.id,
                input.name.as_deref(),
                input.description.as_deref(),
                input.resource_type.as_ref().map(|rt| rt.to_db_str()),
            )
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        if let Err(e) = state
            .repos
            .audit()
            .create_audit_log(
                "license",
                license.id,
                "license_updated",
                &subject.subject_id,
                &serde_json::json!({
                    "slug": license.slug,
                    "changes": {
                        "name": input.name,
                        "description": input.description,
                        "resource_type": input.resource_type.map(|rt| rt.to_db_str()),
                    },
                }),
            )
            .await
        {
            error!(entity_type = "license", entity_id = %license.id, "Failed to write audit log: {e}");
        }

        state
            .events
            .publish(&PlatformEvent::new(
                "pactum.license.updated",
                &subject.subject_id,
                EventResource {
                    resource_type: "license".into(),
                    resource_id: license.id.to_string(),
                    resource_name: Some(license.slug.clone()),
                    resource_url: None,
                },
                serde_json::json!({
                    "slug": license.slug,
                }),
                None,
            ))
            .await;

        build_gql_license_from_db(state, license).await
    }

    /// Publish a new version of a license. Supersedes the previous current version.
    async fn publish_license_version(
        &self,
        ctx: &Context<'_>,
        input: PublishLicenseVersionInput,
    ) -> Result<GqlLicenseVersion> {
        let state = ctx.data::<AppState>()?;
        let subject = get_subject(ctx)?;

        state
            .keto
            .require_permission("license", "*", "manage", &subject.subject_id)
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        let license = state
            .repos
            .licenses()
            .get_license_by_slug(&input.license_slug)
            .await
            .map_err(|e| Error::new(e.to_string()))?
            .ok_or_else(|| Error::new(format!("License not found: {}", input.license_slug)))?;

        // Supersede current version if one exists
        state
            .repos
            .licenses()
            .supersede_current_version(license.id)
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        let version = state
            .repos
            .licenses()
            .create_version(
                license.id,
                &input.version,
                &input.content_ref,
                input.effective_date,
                &subject.subject_id,
            )
            .await
            .map_err(|e| Error::new(e.to_string()))?;

        if let Err(e) = state
            .repos
            .audit()
            .create_audit_log(
                "license_version",
                version.id,
                "license_version_published",
                &subject.subject_id,
                &serde_json::json!({
                    "license_slug": input.license_slug,
                    "version": version.version,
                    "content_ref": version.content_ref,
                    "effective_date": version.effective_date.to_rfc3339(),
                }),
            )
            .await
        {
            error!(entity_type = "license_version", entity_id = %version.id, "Failed to write audit log: {e}");
        }

        state
            .events
            .publish(&PlatformEvent::new(
                "pactum.license.version_published",
                &subject.subject_id,
                EventResource {
                    resource_type: "license_version".into(),
                    resource_id: version.id.to_string(),
                    resource_name: Some(input.license_slug.clone()),
                    resource_url: None,
                },
                serde_json::json!({
                    "license_slug": input.license_slug,
                    "version": version.version,
                    "content_ref": version.content_ref,
                    "effective_date": version.effective_date.to_rfc3339(),
                }),
                None,
            ))
            .await;

        Ok(version.into())
    }
}
