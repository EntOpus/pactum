use std::collections::HashMap;

use chrono::{DateTime, Utc};
use crate::error::{PactumError, PactumResult};
use crate::models::{License, LicenseVersion};
use crate::types::{PaginatedResponse, Pagination};
use sqlx::PgPool;
use uuid::Uuid;

use crate::db::models::{LicenseRow, LicenseVersionRow};

#[derive(Clone)]
pub struct LicenseRepository {
    pool: PgPool,
}

impl LicenseRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create_license(
        &self,
        slug: &str,
        name: &str,
        description: Option<&str>,
        resource_type: &str,
        withdrawable: bool,
    ) -> PactumResult<License> {
        let row = sqlx::query_as::<_, LicenseRow>(
            r#"
            INSERT INTO licenses (slug, name, description, resource_type, withdrawable)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id, slug, name, description, resource_type, withdrawable, created_at, updated_at
            "#,
        )
        .bind(slug)
        .bind(name)
        .bind(description)
        .bind(resource_type)
        .bind(withdrawable)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match &e {
            sqlx::Error::Database(db_err) if db_err.constraint() == Some("licenses_slug_key") => {
                PactumError::LicenseAlreadyExists {
                    slug: slug.to_string(),
                }
            }
            _ => PactumError::from(e),
        })?;

        Ok(row.into())
    }

    pub async fn get_license_by_slug(&self, slug: &str) -> PactumResult<Option<License>> {
        let row = sqlx::query_as::<_, LicenseRow>(
            "SELECT id, slug, name, description, resource_type, withdrawable, created_at, updated_at FROM licenses WHERE slug = $1",
        )
        .bind(slug)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(Into::into))
    }

    pub async fn get_license_by_id(&self, id: Uuid) -> PactumResult<Option<License>> {
        let row = sqlx::query_as::<_, LicenseRow>(
            "SELECT id, slug, name, description, resource_type, withdrawable, created_at, updated_at FROM licenses WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(Into::into))
    }

    pub async fn update_license(
        &self,
        id: Uuid,
        name: Option<&str>,
        description: Option<&str>,
        resource_type: Option<&str>,
    ) -> PactumResult<License> {
        let row = sqlx::query_as::<_, LicenseRow>(
            r#"
            UPDATE licenses
            SET name = COALESCE($2, name),
                description = COALESCE($3, description),
                resource_type = COALESCE($4, resource_type)
            WHERE id = $1
            RETURNING id, slug, name, description, resource_type, withdrawable, created_at, updated_at
            "#,
        )
        .bind(id)
        .bind(name)
        .bind(description)
        .bind(resource_type)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.into())
    }

    pub async fn list_licenses(
        &self,
        resource_type: Option<&str>,
        pagination: &Pagination,
    ) -> PactumResult<PaginatedResponse<License>> {
        let total_count: i64 = if let Some(rt) = resource_type {
            sqlx::query_scalar("SELECT COUNT(*) FROM licenses WHERE resource_type = $1")
                .bind(rt)
                .fetch_one(&self.pool)
                .await?
        } else {
            sqlx::query_scalar("SELECT COUNT(*) FROM licenses")
                .fetch_one(&self.pool)
                .await?
        };

        let rows: Vec<LicenseRow> = if let Some(rt) = resource_type {
            sqlx::query_as::<_, LicenseRow>(
                r#"
                SELECT id, slug, name, description, resource_type, withdrawable, created_at, updated_at
                FROM licenses
                WHERE resource_type = $1
                ORDER BY created_at DESC
                LIMIT $2 OFFSET $3
                "#,
            )
            .bind(rt)
            .bind(pagination.limit as i64)
            .bind(pagination.offset as i64)
            .fetch_all(&self.pool)
            .await?
        } else {
            sqlx::query_as::<_, LicenseRow>(
                r#"
                SELECT id, slug, name, description, resource_type, withdrawable, created_at, updated_at
                FROM licenses
                ORDER BY created_at DESC
                LIMIT $1 OFFSET $2
                "#,
            )
            .bind(pagination.limit as i64)
            .bind(pagination.offset as i64)
            .fetch_all(&self.pool)
            .await?
        };

        let items: Vec<License> = rows.into_iter().map(Into::into).collect();
        let has_more = (pagination.offset as i64 + items.len() as i64) < total_count;

        Ok(PaginatedResponse {
            items,
            total_count,
            has_more,
        })
    }

    pub async fn list_all_licenses(&self) -> PactumResult<Vec<License>> {
        let rows = sqlx::query_as::<_, LicenseRow>(
            "SELECT id, slug, name, description, resource_type, withdrawable, created_at, updated_at FROM licenses ORDER BY created_at DESC",
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    pub async fn create_version(
        &self,
        license_id: Uuid,
        version: &str,
        content_ref: &str,
        effective_date: DateTime<Utc>,
        published_by: &str,
    ) -> PactumResult<LicenseVersion> {
        let row = sqlx::query_as::<_, LicenseVersionRow>(
            r#"
            INSERT INTO license_versions (license_id, version, content_ref, effective_date, published_by)
            VALUES ($1, $2, $3, $4, $5)
            RETURNING id, license_id, version, content_ref, effective_date, superseded_date, published_by, created_at
            "#,
        )
        .bind(license_id)
        .bind(version)
        .bind(content_ref)
        .bind(effective_date)
        .bind(published_by)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match &e {
            sqlx::Error::Database(db_err)
                if db_err.constraint() == Some("license_versions_license_id_version_key") =>
            {
                PactumError::VersionAlreadyExists {
                    slug: license_id.to_string(),
                    version: version.to_string(),
                }
            }
            _ => PactumError::from(e),
        })?;

        Ok(row.into())
    }

    pub async fn get_current_version(
        &self,
        license_id: Uuid,
    ) -> PactumResult<Option<LicenseVersion>> {
        let row = sqlx::query_as::<_, LicenseVersionRow>(
            r#"
            SELECT id, license_id, version, content_ref, effective_date, superseded_date, published_by, created_at
            FROM license_versions
            WHERE license_id = $1 AND superseded_date IS NULL
            "#,
        )
        .bind(license_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(Into::into))
    }

    pub async fn get_all_versions(
        &self,
        license_id: Uuid,
    ) -> PactumResult<Vec<LicenseVersion>> {
        let rows = sqlx::query_as::<_, LicenseVersionRow>(
            r#"
            SELECT id, license_id, version, content_ref, effective_date, superseded_date, published_by, created_at
            FROM license_versions
            WHERE license_id = $1
            ORDER BY effective_date DESC
            "#,
        )
        .bind(license_id)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(Into::into).collect())
    }

    pub async fn supersede_current_version(&self, license_id: Uuid) -> PactumResult<()> {
        sqlx::query(
            "UPDATE license_versions SET superseded_date = NOW() WHERE license_id = $1 AND superseded_date IS NULL",
        )
        .bind(license_id)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_version_by_id(
        &self,
        version_id: Uuid,
    ) -> PactumResult<Option<LicenseVersion>> {
        let row = sqlx::query_as::<_, LicenseVersionRow>(
            r#"
            SELECT id, license_id, version, content_ref, effective_date, superseded_date, published_by, created_at
            FROM license_versions
            WHERE id = $1
            "#,
        )
        .bind(version_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(Into::into))
    }

    /// Batch-load all versions for multiple licenses in a single query.
    /// Returns a map from license_id to its versions (ordered by effective_date DESC).
    pub async fn get_versions_for_licenses(
        &self,
        license_ids: &[Uuid],
    ) -> PactumResult<HashMap<Uuid, Vec<LicenseVersion>>> {
        if license_ids.is_empty() {
            return Ok(HashMap::new());
        }

        let rows = sqlx::query_as::<_, LicenseVersionRow>(
            r#"
            SELECT id, license_id, version, content_ref, effective_date, superseded_date, published_by, created_at
            FROM license_versions
            WHERE license_id = ANY($1)
            ORDER BY effective_date DESC
            "#,
        )
        .bind(license_ids)
        .fetch_all(&self.pool)
        .await?;

        let mut map: HashMap<Uuid, Vec<LicenseVersion>> = HashMap::new();
        for row in rows {
            let version: LicenseVersion = row.into();
            map.entry(version.license_id).or_default().push(version);
        }

        Ok(map)
    }
}
