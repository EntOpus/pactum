pub mod acceptance;
pub mod audit;
pub mod license;
pub mod withdrawal;

pub use acceptance::AcceptanceRepository;
pub use audit::AuditRepository;
pub use license::LicenseRepository;
pub use withdrawal::WithdrawalRepository;

use sqlx::PgPool;

#[derive(Clone)]
pub struct RepositoryManager {
    pool: PgPool,
}

impl RepositoryManager {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub fn licenses(&self) -> LicenseRepository {
        LicenseRepository::new(self.pool.clone())
    }

    pub fn acceptances(&self) -> AcceptanceRepository {
        AcceptanceRepository::new(self.pool.clone())
    }

    pub fn withdrawals(&self) -> WithdrawalRepository {
        WithdrawalRepository::new(self.pool.clone())
    }

    pub fn audit(&self) -> AuditRepository {
        AuditRepository::new(self.pool.clone())
    }
}
