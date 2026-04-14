CREATE TABLE withdrawals (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    license_id      UUID NOT NULL REFERENCES licenses(id),
    subject_id      VARCHAR(255) NOT NULL,
    withdrawn_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    reason          TEXT,
    ip_address      INET,
    user_agent      TEXT
);

CREATE INDEX idx_withdrawals_subject_id ON withdrawals (subject_id);
CREATE INDEX idx_withdrawals_license_id ON withdrawals (license_id);
CREATE INDEX idx_withdrawals_withdrawn_at ON withdrawals (withdrawn_at);

-- Composite index for the consent status resolution query
CREATE INDEX idx_withdrawals_subject_license ON withdrawals (subject_id, license_id);
