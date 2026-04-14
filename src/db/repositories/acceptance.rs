use crate::error::PactumResult;
use crate::models::Acceptance;
use crate::types::{PaginatedResponse, Pagination};
use sqlx::PgPool;
use uuid::Uuid;

use crate::db::models::AcceptanceRow;

#[derive(Clone)]
pub struct AcceptanceRepository {
    pool: PgPool,
}

impl AcceptanceRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn record_acceptance(
        &self,
        license_version_id: Uuid,
        subject_id: &str,
        ip_address: Option<&str>,
        user_agent: Option<&str>,
        context: Option<&serde_json::Value>,
    ) -> PactumResult<Acceptance> {
        let row = sqlx::query_as::<_, AcceptanceRow>(
            r#"
            INSERT INTO acceptances (license_version_id, subject_id, ip_address, user_agent, context)
            VALUES ($1, $2, $3::INET, $4, $5)
            RETURNING id, license_version_id, subject_id, accepted_at,
                      host(ip_address)::TEXT as ip_address, user_agent, context
            "#,
        )
        .bind(license_version_id)
        .bind(subject_id)
        .bind(ip_address)
        .bind(user_agent)
        .bind(context)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.into())
    }

    pub async fn get_latest_acceptance(
        &self,
        subject_id: &str,
        license_version_id: Uuid,
    ) -> PactumResult<Option<Acceptance>> {
        let row = sqlx::query_as::<_, AcceptanceRow>(
            r#"
            SELECT id, license_version_id, subject_id, accepted_at,
                   host(ip_address)::TEXT as ip_address, user_agent, context
            FROM acceptances
            WHERE subject_id = $1 AND license_version_id = $2
            ORDER BY accepted_at DESC
            LIMIT 1
            "#,
        )
        .bind(subject_id)
        .bind(license_version_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(Into::into))
    }

    pub async fn get_acceptances_by_subject(
        &self,
        subject_id: &str,
        pagination: &Pagination,
    ) -> PactumResult<PaginatedResponse<Acceptance>> {
        let total_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM acceptances WHERE subject_id = $1")
                .bind(subject_id)
                .fetch_one(&self.pool)
                .await?;

        let rows = sqlx::query_as::<_, AcceptanceRow>(
            r#"
            SELECT id, license_version_id, subject_id, accepted_at,
                   host(ip_address)::TEXT as ip_address, user_agent, context
            FROM acceptances
            WHERE subject_id = $1
            ORDER BY accepted_at DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(subject_id)
        .bind(pagination.limit as i64)
        .bind(pagination.offset as i64)
        .fetch_all(&self.pool)
        .await?;

        let items: Vec<Acceptance> = rows.into_iter().map(Into::into).collect();
        let has_more = (pagination.offset as i64 + items.len() as i64) < total_count;

        Ok(PaginatedResponse {
            items,
            total_count,
            has_more,
        })
    }

    pub async fn get_acceptances_by_subject_and_license(
        &self,
        subject_id: &str,
        license_slug: &str,
        pagination: &Pagination,
    ) -> PactumResult<PaginatedResponse<Acceptance>> {
        let total_count: i64 = sqlx::query_scalar(
            r#"
            SELECT COUNT(*)
            FROM acceptances a
            JOIN license_versions lv ON a.license_version_id = lv.id
            JOIN licenses l ON lv.license_id = l.id
            WHERE a.subject_id = $1 AND l.slug = $2
            "#,
        )
        .bind(subject_id)
        .bind(license_slug)
        .fetch_one(&self.pool)
        .await?;

        let rows = sqlx::query_as::<_, AcceptanceRow>(
            r#"
            SELECT a.id, a.license_version_id, a.subject_id, a.accepted_at,
                   host(a.ip_address)::TEXT as ip_address, a.user_agent, a.context
            FROM acceptances a
            JOIN license_versions lv ON a.license_version_id = lv.id
            JOIN licenses l ON lv.license_id = l.id
            WHERE a.subject_id = $1 AND l.slug = $2
            ORDER BY a.accepted_at DESC
            LIMIT $3 OFFSET $4
            "#,
        )
        .bind(subject_id)
        .bind(license_slug)
        .bind(pagination.limit as i64)
        .bind(pagination.offset as i64)
        .fetch_all(&self.pool)
        .await?;

        let items: Vec<Acceptance> = rows.into_iter().map(Into::into).collect();
        let has_more = (pagination.offset as i64 + items.len() as i64) < total_count;

        Ok(PaginatedResponse {
            items,
            total_count,
            has_more,
        })
    }
}
