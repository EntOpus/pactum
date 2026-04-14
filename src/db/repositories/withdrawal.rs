use crate::error::PactumResult;
use crate::models::Withdrawal;
use crate::types::{PaginatedResponse, Pagination};
use sqlx::PgPool;
use uuid::Uuid;

use crate::db::models::WithdrawalRow;

#[derive(Clone)]
pub struct WithdrawalRepository {
    pool: PgPool,
}

impl WithdrawalRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn record_withdrawal(
        &self,
        license_id: Uuid,
        subject_id: &str,
        reason: Option<&str>,
        ip_address: Option<&str>,
        user_agent: Option<&str>,
    ) -> PactumResult<Withdrawal> {
        let row = sqlx::query_as::<_, WithdrawalRow>(
            r#"
            INSERT INTO withdrawals (license_id, subject_id, reason, ip_address, user_agent)
            VALUES ($1, $2, $3, $4::INET, $5)
            RETURNING id, license_id, subject_id, withdrawn_at, reason,
                      host(ip_address)::TEXT as ip_address, user_agent
            "#,
        )
        .bind(license_id)
        .bind(subject_id)
        .bind(reason)
        .bind(ip_address)
        .bind(user_agent)
        .fetch_one(&self.pool)
        .await?;

        Ok(row.into())
    }

    pub async fn get_latest_withdrawal(
        &self,
        subject_id: &str,
        license_id: Uuid,
    ) -> PactumResult<Option<Withdrawal>> {
        let row = sqlx::query_as::<_, WithdrawalRow>(
            r#"
            SELECT id, license_id, subject_id, withdrawn_at, reason,
                   host(ip_address)::TEXT as ip_address, user_agent
            FROM withdrawals
            WHERE subject_id = $1 AND license_id = $2
            ORDER BY withdrawn_at DESC
            LIMIT 1
            "#,
        )
        .bind(subject_id)
        .bind(license_id)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(Into::into))
    }

    pub async fn get_withdrawals_by_subject(
        &self,
        subject_id: &str,
        pagination: &Pagination,
    ) -> PactumResult<PaginatedResponse<Withdrawal>> {
        let total_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM withdrawals WHERE subject_id = $1")
                .bind(subject_id)
                .fetch_one(&self.pool)
                .await?;

        let rows = sqlx::query_as::<_, WithdrawalRow>(
            r#"
            SELECT id, license_id, subject_id, withdrawn_at, reason,
                   host(ip_address)::TEXT as ip_address, user_agent
            FROM withdrawals
            WHERE subject_id = $1
            ORDER BY withdrawn_at DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(subject_id)
        .bind(pagination.limit as i64)
        .bind(pagination.offset as i64)
        .fetch_all(&self.pool)
        .await?;

        let items: Vec<Withdrawal> = rows.into_iter().map(Into::into).collect();
        let has_more = (pagination.offset as i64 + items.len() as i64) < total_count;

        Ok(PaginatedResponse {
            items,
            total_count,
            has_more,
        })
    }

    pub async fn get_withdrawals_by_subject_and_license(
        &self,
        subject_id: &str,
        license_slug: &str,
        pagination: &Pagination,
    ) -> PactumResult<PaginatedResponse<Withdrawal>> {
        let total_count: i64 = sqlx::query_scalar(
            r#"
            SELECT COUNT(*)
            FROM withdrawals w
            JOIN licenses l ON w.license_id = l.id
            WHERE w.subject_id = $1 AND l.slug = $2
            "#,
        )
        .bind(subject_id)
        .bind(license_slug)
        .fetch_one(&self.pool)
        .await?;

        let rows = sqlx::query_as::<_, WithdrawalRow>(
            r#"
            SELECT w.id, w.license_id, w.subject_id, w.withdrawn_at, w.reason,
                   host(w.ip_address)::TEXT as ip_address, w.user_agent
            FROM withdrawals w
            JOIN licenses l ON w.license_id = l.id
            WHERE w.subject_id = $1 AND l.slug = $2
            ORDER BY w.withdrawn_at DESC
            LIMIT $3 OFFSET $4
            "#,
        )
        .bind(subject_id)
        .bind(license_slug)
        .bind(pagination.limit as i64)
        .bind(pagination.offset as i64)
        .fetch_all(&self.pool)
        .await?;

        let items: Vec<Withdrawal> = rows.into_iter().map(Into::into).collect();
        let has_more = (pagination.offset as i64 + items.len() as i64) < total_count;

        Ok(PaginatedResponse {
            items,
            total_count,
            has_more,
        })
    }
}
