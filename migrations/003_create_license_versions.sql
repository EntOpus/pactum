CREATE TABLE license_versions (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    license_id      UUID NOT NULL REFERENCES licenses(id) ON DELETE CASCADE,
    version         VARCHAR(50) NOT NULL,
    content_ref     TEXT NOT NULL,
    effective_date  TIMESTAMPTZ NOT NULL,
    superseded_date TIMESTAMPTZ,
    published_by    VARCHAR(255) NOT NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    UNIQUE(license_id, version)
);

CREATE INDEX idx_license_versions_license_id ON license_versions (license_id);
CREATE INDEX idx_license_versions_effective_date ON license_versions (effective_date);

-- Partial index for fast lookup of the current (non-superseded) version
CREATE INDEX idx_license_versions_current ON license_versions (license_id)
    WHERE superseded_date IS NULL;
