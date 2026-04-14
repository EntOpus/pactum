CREATE TABLE licenses (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    slug            VARCHAR(255) NOT NULL UNIQUE,
    name            VARCHAR(500) NOT NULL,
    description     TEXT,
    resource_type   VARCHAR(50) NOT NULL
                    CHECK (resource_type IN (
                        'software_artifact', 'media_asset', 'documentation',
                        'feature', 'marketing_communication', 'data_processing',
                        'general'
                    )),
    withdrawable    BOOLEAN NOT NULL DEFAULT false,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_licenses_slug ON licenses (slug);
CREATE INDEX idx_licenses_resource_type ON licenses (resource_type);
CREATE INDEX idx_licenses_withdrawable ON licenses (withdrawable);

CREATE TRIGGER update_licenses_updated_at
    BEFORE UPDATE ON licenses
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();
