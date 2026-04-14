CREATE TABLE acceptances (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    license_version_id  UUID NOT NULL REFERENCES license_versions(id),
    subject_id          VARCHAR(255) NOT NULL,
    accepted_at         TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    ip_address          INET,
    user_agent          TEXT,
    context             JSONB
);

CREATE INDEX idx_acceptances_subject_id ON acceptances (subject_id);
CREATE INDEX idx_acceptances_license_version_id ON acceptances (license_version_id);
CREATE INDEX idx_acceptances_accepted_at ON acceptances (accepted_at);

-- Composite index for the primary gate query: "has subject X accepted version Y?"
CREATE INDEX idx_acceptances_subject_version ON acceptances (subject_id, license_version_id);

-- GIN index on context JSONB for querying by resource or action
CREATE INDEX idx_acceptances_context ON acceptances USING GIN (context);
