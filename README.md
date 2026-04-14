# Pactum

## Description

Pactum is the consent management backend service for the enterprise software platform. The name comes from the Latin word for "agreement" or "pact." It provides an append-only, auditable record of user consent -- license acceptance, marketing opt-in, data processing agreements, and other forms of consent -- and enables other services to gate access to resources based on consent status.

The platform is written in Rust and provides a GraphQL API for all operations. Pactum manages consent definitions (called "licenses"), versioned terms, immutable acceptance records, and consent withdrawal. It does not store the actual terms text -- instead it references documents in Adeptus, external URLs, or other canonical sources. When a new version of a license is published, existing acceptances of the old version no longer satisfy the consent check, triggering re-acceptance flows.

Other platform services query Pactum before granting access to gated resources:

- **Artemis** checks Pactum before generating pre-signed download URLs for firmware and software artifacts
- **Sparta** checks Pactum before serving 3D model, CAD file, and media downloads
- **Adeptus** checks Pactum before granting access to restricted documentation
- **Frontend** checks Pactum before enabling gated features, and manages opt-in/opt-out flows for marketing and data processing consent

Pactum answers three fundamental questions:

1. **Has this user given active consent for this license?** (consent gate)
2. **What is the complete consent history for this user?** (audit trail)
3. **Has this user withdrawn consent, and was that withdrawal permitted?** (withdrawal management)

### Consent vs. Withdrawal

Not all consent is withdrawable. Pactum distinguishes between two categories:

- **Non-withdrawable consent** -- Consent tied to a completed, irreversible action. For example, accepting a EULA before downloading a firmware binary. The download has already occurred; withdrawing acceptance after the fact has no practical effect. These licenses are marked `withdrawable = false`.
- **Withdrawable consent** -- Consent for ongoing relationships or processing. For example, marketing communications opt-in, data processing agreements, beta feature participation, or newsletter subscriptions. Users can withdraw this consent at any time, and the withdrawal takes immediate effect. These licenses are marked `withdrawable = true`.

The `withdrawable` flag is set on the license definition and cannot be changed after the license has any acceptance records. This prevents retroactive changes to withdrawal policy.

## Features

### Core Features

- **License Definitions**: Create and manage named consent agreements with machine-readable slugs, human-readable names, resource type classification, and a `withdrawable` flag that determines whether users can later withdraw their consent
- **Versioned Terms**: Publish immutable versions of each license. Each version references the actual terms text via an Adeptus document ID, external URL, or other canonical source. Versions are never edited after publication
- **Acceptance Recording**: Append-only, immutable records of user consent. Each record captures the license version, subject ID, timestamp, IP address, user agent, and contextual metadata (what triggered the acceptance)
- **Consent Withdrawal**: For withdrawable licenses, users can withdraw their consent at any time. Withdrawal is recorded as a separate append-only record with a timestamp and optional reason. Withdrawal of non-withdrawable licenses is rejected by the API
- **Consent Gating**: A single query (`consentStatus`) tells any calling service whether a user has active consent for a given license. This is the synchronous gate that Artemis, Sparta, and the frontend call before granting access. The gate checks both acceptance and withdrawal status
- **Re-acceptance on Version Change**: When a new license version is published, it supersedes the previous version. Existing acceptances of the old version no longer satisfy the gate. Users must accept the new version before accessing gated resources
- **Re-acceptance After Withdrawal**: For withdrawable licenses, a user who has withdrawn consent can later re-accept the current version. This creates a new acceptance record and the consent becomes active again
- **Pending Consents**: Query which licenses a user has not yet accepted the current version of -- used by the frontend to show acceptance dialogs at login or before feature access
- **Bulk Acceptance**: Record acceptance of multiple licenses in a single mutation (e.g., TOS + privacy policy + cookie policy on first login)
- **Consent History**: Full audit trail of every consent event (acceptance and withdrawal) for a given user, across all licenses or filtered by a specific license

### Technical Features

- **GraphQL API**: Modern, type-safe API using async-graphql with introspection and a built-in playground
- **Append-Only Storage**: Acceptance and withdrawal records are never updated or deleted. The database enforces immutability for legal compliance
- **No PII Storage**: Only opaque subject identifiers from Ory Kratos -- identity is never stored in Pactum
- **Authentication & Authorisation**: Ory ecosystem integration with Zanzibar-style fine-grained permissions via Ory Keto
- **Comprehensive Audit Logging**: Tamper-evident logs of all mutations referencing subject IDs, never personal data
- **API Rate Limiting**: Powered by the `governor` crate with configurable global, per-user, and per-IP limits and burst allowance
- **OpenTelemetry Integration**: Distributed tracing, Prometheus metrics, and structured logging
- **Containerised Deployment**: Docker and Kubernetes ready with Helm charts

## Architecture

### Project Structure

```
pactum/
├── Cargo.toml                  # Package configuration
├── Dockerfile                  # Container build configuration
├── README.md                   # This file
├── charts/pactum/              # Helm chart
│   ├── Chart.yaml
│   ├── values.yaml
│   └── templates/
├── migrations/                 # sqlx database migrations
├── config/                     # Configuration files
└── src/
    ├── main.rs                 # Server entrypoint
    ├── lib.rs                  # Crate root, AppState
    ├── config.rs               # Configuration structs
    ├── error.rs                # Error types (PactumError, PactumResult)
    ├── models.rs               # Domain models (License, Acceptance, etc.)
    ├── types.rs                # Enums and shared types (ResourceType, Pagination)
    ├── platform_events.rs      # PlatformEvent envelope for NATS
    ├── events.rs               # NATS JetStream EventPublisher
    ├── keto.rs                 # Ory Keto permission client
    ├── observability.rs        # OpenTelemetry, Prometheus, logging
    ├── db/
    │   ├── mod.rs              # DatabaseManager, connection pool
    │   ├── models.rs           # sqlx row types and From impls
    │   └── repositories/
    │       ├── mod.rs           # RepositoryManager
    │       ├── acceptance.rs
    │       ├── audit.rs
    │       ├── license.rs
    │       └── withdrawal.rs
    ├── graphql/
    │   ├── mod.rs
    │   ├── schema.rs           # Schema builder, handlers
    │   ├── query.rs            # Query resolvers, GQL types
    │   └── mutation.rs         # Mutation resolvers
    ├── handlers/
    │   └── health.rs           # Health/readiness/liveness
    └── middleware/
        ├── auth.rs             # Subject extraction from headers
        └── rate_limit.rs       # Governor rate limiting
```

### Technology Stack

| Concern | Choice | Rationale |
|---------|--------|-----------|
| **Language** | Rust 2024 Edition | Performance, safety, single-binary deployment |
| **Web Framework** | Axum with Tower middleware | Async, composable middleware, ergonomic |
| **GraphQL** | async-graphql | Strong typing, introspection, dataloader support |
| **Database** | PostgreSQL 18+ | Mature, JSONB support for consent context, partial indexes |
| **ORM** | sqlx (async) | Compile-time query checking, migration system |
| **Authentication** | Ory Oathkeeper (JWT) + Ory Kratos | Zero-trust API gateway, no PII in service |
| **Authorisation** | Ory Keto (Zanzibar) | Fine-grained relation-based access control |
| **Observability** | OpenTelemetry + Prometheus | Vendor-neutral tracing, metrics, structured logging |
| **Rate Limiting** | governor | Token-bucket rate limiting with burst allowance |
| **Containerisation** | Docker + Helm | Kubernetes-native, reproducible deployments |

### System Context

```
                                 ┌──────────────────┐
                                 │  Ory Oathkeeper  │
                                 │  (API Gateway)   │
                                 └────────┬─────────┘
                                          │ Authenticated request
                                          │ (subject ID in JWT)
                                          v
┌──────────────┐  consent check  ┌───────────────────┐  permission   ┌───────────────┐
│   Artemis    │────────────────>│     Pactum        │──────────────>│   Ory Keto    │
│ (artifacts)  │                 │    (consent       │               │ (permissions) │
└──────────────┘                 │    management)    │               └───────────────┘
                                 └───────────────────┘
                                    ^            ^
                  consent check     │            │  consent check
                           ┌────────┘            └────────┐
                           │                              │
                  ┌──────────────┐               ┌──────────────┐
                  │   Sparta     │               │   Frontend   │
                  │ (spare parts)│               │   (Dioxus)   │
                  └──────────────┘               └──────────────┘
                                          │
                                          v
                                 ┌──────────────────┐
                                 │    Adeptus       │
                                 │ (terms content)  │
                                 └──────────────────┘
```

### Data Flow

```
Client
  |
  |  HTTP (Bearer JWT)
  v
Ory Oathkeeper (API Gateway) -- validates JWT, extracts subject ID
  |
  v
Axum Server (pactum)
  |
  +---> /health, /ready, /live    Health endpoints
  +---> /graphql                  GraphQL API
  |
  +---> Business logic            Consent validation, withdrawal rules
  +---> PostgreSQL                Licenses, versions, acceptances,
  |                               withdrawals, audit
  +---> OpenTelemetry             Spans and traces
```

## Core Concepts

### License

A **license** is a named consent agreement that governs access to a category of resources or represents a user's opt-in to a service. Each license has a unique machine-readable `slug` (e.g., `firmware-eula`, `3d-model-terms`, `marketing-opt-in`, `data-processing-consent`) and a human-readable name.

Licenses are classified by `ResourceType` to indicate what they govern, and carry a `withdrawable` flag:

- `withdrawable = false` -- For consent tied to irreversible actions (e.g., accepting a EULA before downloading a file). Once the download occurs, withdrawal is not meaningful.
- `withdrawable = true` -- For ongoing consent (e.g., marketing communications, data processing, beta features). Users can withdraw at any time.

A license by itself does not contain the terms text. It is a container that holds one or more versioned terms documents.

### License Version

A **license version** is a specific revision of a license's terms. Each version is immutable once published -- terms text is never edited in place. Instead, a new version is published that supersedes the previous one.

The version references the actual terms content via a `content_ref` string. This reference can be:

- An **Adeptus document ID** (e.g., `adeptus:doc-uuid-here`) for terms managed as structured documentation
- An **external URL** (e.g., `https://legal.example.com/eula/v2`) for terms hosted elsewhere
- An **inline identifier** for simple terms that need no external document

When a new version is published, the previous version's `superseded_date` is populated. Only the non-superseded (current) version is checked during consent gating.

### Acceptance Record

An **acceptance record** is an immutable, append-only entry proving that a specific user accepted a specific license version at a specific time. These records are the legal evidence that a user consented to terms before accessing a resource.

Each acceptance captures:

- **Who**: The opaque subject ID from Ory Kratos (never PII)
- **What**: Which license version was accepted
- **When**: The exact timestamp of acceptance
- **Where**: IP address and user agent for legal compliance
- **Why**: A JSONB context field recording what triggered the acceptance (e.g., downloading a specific artifact, opting in to marketing)

Acceptance records are never updated or deleted. If a user accepts the same version multiple times (e.g., from different devices or sessions), each acceptance is recorded as a separate row.

### Withdrawal Record

A **withdrawal record** is an immutable, append-only entry proving that a user withdrew their consent for a specific license. Withdrawals are only permitted for licenses marked `withdrawable = true`.

Each withdrawal captures:

- **Who**: The opaque subject ID
- **What**: Which license the consent was withdrawn for (references the acceptance being withdrawn)
- **When**: The exact timestamp of withdrawal
- **Why**: An optional reason provided by the user
- **Where**: IP address and user agent

After withdrawal, the user's consent status for that license becomes `Withdrawn`. The user can later re-accept the current version, which creates a new acceptance record and restores active consent.

**Why non-withdrawable licenses exist:** Some consent is tied to an action that has already been completed and cannot be undone. For example, if a user accepts a EULA and downloads a firmware binary, the download has already occurred. Withdrawing the EULA acceptance after the fact does not un-download the file. In these cases, the license is marked `withdrawable = false` and the API rejects withdrawal requests with a clear error explaining why.

### Consent Gate

The **consent gate** is the synchronous check that other services perform before granting access to a gated resource. The gate query is:

> "Does subject X have active consent for license Y?"

Pactum resolves this by:

1. Finding the license by its slug
2. Finding the current (non-superseded) version of that license
3. Checking whether an acceptance record exists for the subject and that version
4. Checking whether a withdrawal record exists that post-dates the most recent acceptance
5. Returning `Active` (consent given and not withdrawn), `Withdrawn` (consent was given then withdrawn), or `NotGiven` (never accepted the current version)

This pattern mirrors how services already query Ory Keto for permission checks -- a lightweight, synchronous call that returns a status with context.

## Domain Model

### Entity Relationship Overview

```
┌────────────────────────────────────────────────────────────────────┐
│                            License                                 │
│  slug, name, description, resource_type, withdrawable              │
└────────────┬───────────────────────────────────────────────────────┘
             │ 1:N
             v
┌────────────────────────────────────────────────────────────────────┐
│                        LicenseVersion                              │
│  version, content_ref, effective_date, superseded_date             │
└────────────┬───────────────────────────────────────────────────────┘
             │ 1:N
             v
┌────────────────────────────────────────────────────────────────────┐
│                         Acceptance                                 │
│  subject_id, accepted_at, ip_address, user_agent, context          │
└────────────┬───────────────────────────────────────────────────────┘
             │ 0:N (only if license.withdrawable = true)
             v
┌────────────────────────────────────────────────────────────────────┐
│                         Withdrawal                                 │
│  subject_id, withdrawn_at, reason, ip_address, user_agent          │
└────────────────────────────────────────────────────────────────────┘
```

### Core Entities

#### License

The top-level consent definition. Represents a named agreement or opt-in.

```rust
pub struct License {
    pub id: Uuid,
    pub slug: String,              // Unique, machine-readable (e.g., "firmware-eula")
    pub name: String,              // Human-readable (e.g., "Firmware End-User License Agreement")
    pub description: Option<String>,
    pub resource_type: ResourceType,
    pub withdrawable: bool,        // Whether users can withdraw consent after accepting
    pub created_at: DateTime,
    pub updated_at: DateTime,
}
```

#### LicenseVersion

A specific, immutable revision of a license's terms. Once published, a version is never edited.

```rust
pub struct LicenseVersion {
    pub id: Uuid,
    pub license_id: Uuid,              // FK to licenses
    pub version: String,               // e.g., "1.0", "2.0", "2025-01"
    pub content_ref: String,           // Adeptus doc ID, external URL, or inline ref
    pub effective_date: DateTime,      // When this version became active
    pub superseded_date: Option<DateTime>, // When a newer version replaced it (None = current)
    pub published_by: String,          // Opaque subject ID
    pub created_at: DateTime,
}
```

#### Acceptance

An immutable record that a user accepted a specific license version. Append-only.

```rust
pub struct Acceptance {
    pub id: Uuid,
    pub license_version_id: Uuid,      // FK to license_versions
    pub subject_id: String,            // Opaque user ID from Ory Kratos
    pub accepted_at: DateTime,         // When the user accepted
    pub ip_address: Option<IpAddr>,    // For legal compliance
    pub user_agent: Option<String>,    // For legal compliance
    pub context: Option<serde_json::Value>, // What triggered the acceptance
}
```

#### Withdrawal

An immutable record that a user withdrew consent for a license. Append-only. Only created for licenses where `withdrawable = true`.

```rust
pub struct Withdrawal {
    pub id: Uuid,
    pub license_id: Uuid,             // FK to licenses (not to a specific version)
    pub subject_id: String,           // Opaque user ID from Ory Kratos
    pub withdrawn_at: DateTime,       // When the user withdrew consent
    pub reason: Option<String>,       // User-provided reason (optional)
    pub ip_address: Option<IpAddr>,   // For legal compliance
    pub user_agent: Option<String>,   // For legal compliance
}
```

### Enumerations

```rust
pub enum ResourceType {
    SoftwareArtifact,      // Artemis downloads (firmware, installers)
    MediaAsset,            // Sparta media downloads (3D models, CAD files)
    Documentation,         // Adeptus document access
    Feature,               // Frontend feature usage gating
    MarketingCommunication,// Marketing emails, newsletters, promotions
    DataProcessing,        // Data processing consent (analytics, telemetry)
    General,               // Site-wide terms (TOS, privacy policy)
}

pub enum ConsentStatus {
    /// User has accepted the current version and has not withdrawn consent.
    Active {
        accepted_at: DateTime,
        license_version: String,
    },
    /// User accepted but later withdrew consent (only for withdrawable licenses).
    Withdrawn {
        accepted_at: DateTime,
        withdrawn_at: DateTime,
        reason: Option<String>,
    },
    /// User has never accepted the current version.
    NotGiven {
        license: License,
        current_version: LicenseVersion,
    },
}

pub enum AuditAction {
    LicenseCreated,
    LicenseUpdated,
    LicenseVersionPublished,
    AcceptanceRecorded,
    BulkAcceptanceRecorded,
    ConsentWithdrawn,
}
```

### Consent Status Resolution

The consent status for a given subject and license is resolved as follows:

```
Find current (non-superseded) version of the license
  │
  ├── No current version exists → NotGiven
  │
  └── Find the most recent acceptance for (subject, current version)
       │
       ├── No acceptance found → NotGiven
       │
       └── Acceptance found at time T1
            │
            ├── License is non-withdrawable → Active
            │
            └── License is withdrawable
                 │
                 ├── Find most recent withdrawal for (subject, license) at time T2
                 │    │
                 │    ├── No withdrawal found → Active
                 │    ├── T2 > T1 (withdrawal after acceptance) → Withdrawn
                 │    └── T2 < T1 (acceptance after withdrawal) → Active
                 │
                 └── (re-acceptance after withdrawal restores Active status)
```

## Database Schema

Pactum uses PostgreSQL with sqlx (async, compile-time checked queries) for the persistence layer. All tables use UUIDs as primary keys and include standard timestamp columns. The schema enforces append-only semantics for acceptances and withdrawals -- there are no UPDATE or DELETE operations on either table.

### Tables

#### `licenses`

License definitions. One row per named consent agreement.

```sql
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
```

#### `license_versions`

Immutable versioned terms. Each version references external content and tracks whether it has been superseded.

```sql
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
```

#### `acceptances`

Append-only acceptance records. Never updated or deleted.

```sql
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
```

#### `withdrawals`

Append-only withdrawal records. Never updated or deleted. Only inserted for licenses where `withdrawable = true` (enforced by the application, not the schema).

```sql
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
```

#### `audit_logs`

Standard platform audit log table. Records every mutation with the subject ID, action, and a JSONB diff of changes.

```sql
CREATE TABLE audit_logs (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    entity_type VARCHAR(100) NOT NULL,
    entity_id   UUID NOT NULL,
    action      VARCHAR(50) NOT NULL,
    user_id     VARCHAR(255) NOT NULL,
    changes     JSONB NOT NULL DEFAULT '{}',
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_audit_logs_entity ON audit_logs (entity_type, entity_id);
CREATE INDEX idx_audit_logs_user_id ON audit_logs (user_id);
CREATE INDEX idx_audit_logs_created_at ON audit_logs (created_at);
```

### Schema Design Principles

- **Append-only acceptances and withdrawals**: Both the `acceptances` and `withdrawals` tables are insert-only. No UPDATE or DELETE operations are permitted by the application. This ensures a tamper-evident legal record of all consent events.
- **Withdrawals reference the license, not the version**: A withdrawal applies to the license as a whole. When a user withdraws consent, it does not matter which version they originally accepted -- their consent for that license is withdrawn. If they later re-accept, they accept the current version.
- **Partial index for current version**: The `idx_license_versions_current` partial index on `WHERE superseded_date IS NULL` accelerates the most common query pattern -- finding the current version of a license.
- **Composite indexes for consent resolution**: The `idx_acceptances_subject_version` and `idx_withdrawals_subject_license` indexes directly support the consent status resolution algorithm, which compares the most recent acceptance timestamp against the most recent withdrawal timestamp.
- **External references as strings**: References to Adeptus documents, external URLs, and subject IDs are stored as opaque strings. Pactum never joins across service databases.
- **JSONB for variable context**: The acceptance `context` field uses JSONB to accommodate varying trigger scenarios (download, feature access, marketing opt-in) without schema changes.

## API Reference (GraphQL)

Pactum exposes a GraphQL API at `/graphql` with queries and mutations.

### Types

```graphql
scalar DateTime
scalar UUID
scalar JSON

type License {
  id: UUID!
  slug: String!
  name: String!
  description: String
  resourceType: ResourceType!
  withdrawable: Boolean!
  createdAt: DateTime!
  updatedAt: DateTime!

  # Resolved relationships
  currentVersion: LicenseVersion
  allVersions: [LicenseVersion!]!
}

enum ResourceType {
  SOFTWARE_ARTIFACT
  MEDIA_ASSET
  DOCUMENTATION
  FEATURE
  MARKETING_COMMUNICATION
  DATA_PROCESSING
  GENERAL
}

type LicenseVersion {
  id: UUID!
  licenseId: UUID!
  version: String!
  contentRef: String!
  effectiveDate: DateTime!
  supersededDate: DateTime
  publishedBy: String!
  createdAt: DateTime!
  isCurrent: Boolean!
}

type Acceptance {
  id: UUID!
  licenseVersionId: UUID!
  subjectId: String!
  acceptedAt: DateTime!
  ipAddress: String
  userAgent: String
  context: JSON

  # Resolved relationships
  licenseVersion: LicenseVersion!
}

type Withdrawal {
  id: UUID!
  licenseId: UUID!
  subjectId: String!
  withdrawnAt: DateTime!
  reason: String
  ipAddress: String
  userAgent: String

  # Resolved relationships
  license: License!
}

union ConsentStatus = Active | Withdrawn | NotGiven

type Active {
  acceptedAt: DateTime!
  licenseVersion: String!
}

type Withdrawn {
  acceptedAt: DateTime!
  withdrawnAt: DateTime!
  reason: String
}

type NotGiven {
  license: License!
  currentVersion: LicenseVersion!
}
```

### Queries

```graphql
type Query {
  # --- Consent Gating ---

  # Primary gate query: does this subject have active consent for this license?
  # Returns Active, Withdrawn, or NotGiven.
  consentStatus(subjectId: String!, licenseSlug: String!): ConsentStatus!

  # Which licenses has this subject NOT yet given active consent for?
  # Includes licenses never accepted AND licenses where consent was withdrawn.
  # Used by the frontend to show acceptance dialogs at login or before feature access.
  pendingConsents(subjectId: String!): [License!]!

  # Check consent status for multiple licenses at once.
  # Convenience query for checking multiple gates in a single round-trip.
  consentStatusAll(subjectId: String!, licenseSlugs: [String!]!): [ConsentCheck!]!

  # --- Consent History ---

  # Full consent history for a subject (acceptances and withdrawals),
  # optionally filtered by license.
  consentHistory(
    subjectId: String!
    licenseSlug: String
    pagination: Pagination
  ): ConsentEventConnection!

  # --- License Management ---

  # Get a license by its slug
  license(slug: String!): License

  # Get a license by internal ID
  licenseById(id: UUID!): License

  # List all licenses, optionally filtered by resource type
  licenses(resourceType: ResourceType, pagination: Pagination): LicenseConnection!

  # --- Audit Logs ---

  # Query audit logs. Requires consent:*#view permission.
  auditLogs(
    entityType: String
    entityId: UUID
    pagination: Pagination
  ): AuditLogConnection!
}
```

### Mutations

```graphql
type Mutation {
  # --- Consent Recording ---

  # Record a single consent acceptance
  recordAcceptance(input: RecordAcceptanceInput!): Acceptance!

  # Record acceptance of multiple licenses at once (e.g., TOS + privacy + cookies)
  recordBulkAcceptance(input: RecordBulkAcceptanceInput!): [Acceptance!]!

  # Withdraw consent for a withdrawable license.
  # Returns an error if the license is not withdrawable.
  withdrawConsent(input: WithdrawConsentInput!): Withdrawal!

  # --- License Management ---

  # Create a new license definition
  createLicense(input: CreateLicenseInput!): License!

  # Update a license's name, description, or resource type (not its slug or withdrawable flag)
  updateLicense(input: UpdateLicenseInput!): License!

  # Publish a new version of a license (supersedes the previous current version)
  publishLicenseVersion(input: PublishLicenseVersionInput!): LicenseVersion!
}
```

### Input Types

```graphql
input RecordAcceptanceInput {
  licenseSlug: String!
  # Subject ID extracted from JWT, not provided by client
  context: JSON
}

input RecordBulkAcceptanceInput {
  licenseSlugs: [String!]!
  # Subject ID extracted from JWT, not provided by client
  context: JSON
}

input WithdrawConsentInput {
  licenseSlug: String!
  reason: String
  # Subject ID extracted from JWT, not provided by client
}

input CreateLicenseInput {
  slug: String!
  name: String!
  description: String
  resourceType: ResourceType!
  withdrawable: Boolean!
}

input UpdateLicenseInput {
  slug: String!
  name: String
  description: String
  resourceType: ResourceType
  # Note: withdrawable cannot be changed after creation
}

input PublishLicenseVersionInput {
  licenseSlug: String!
  version: String!
  contentRef: String!
  effectiveDate: DateTime!
}

input Pagination {
  limit: Int = 50
  offset: Int = 0
}
```

### Supporting Types

```graphql
type ConsentCheck {
  licenseSlug: String!
  status: ConsentStatus!
}

# A union of acceptance and withdrawal events, ordered chronologically
union ConsentEvent = Acceptance | Withdrawal

type ConsentEventConnection {
  items: [ConsentEvent!]!
  totalCount: Int!
  hasMore: Boolean!
}

type LicenseConnection {
  items: [License!]!
  totalCount: Int!
  hasMore: Boolean!
}

type AuditLog {
  id: UUID!
  entityType: String!
  entityId: UUID!
  action: String!
  userId: String!
  changes: JSON!
  createdAt: DateTime!
}

type AuditLogConnection {
  items: [AuditLog!]!
  totalCount: Int!
  hasMore: Boolean!
}
```

### Example Queries

**Check if a user has active consent for the firmware EULA before downloading:**

```graphql
query CheckFirmwareEula {
  consentStatus(subjectId: "user-uuid-abc123", licenseSlug: "firmware-eula") {
    ... on Active {
      acceptedAt
      licenseVersion
    }
    ... on Withdrawn {
      acceptedAt
      withdrawnAt
      reason
    }
    ... on NotGiven {
      license {
        name
        slug
      }
      currentVersion {
        version
        contentRef
      }
    }
  }
}
```

**Get all pending consents for a user at login:**

```graphql
query PendingAtLogin {
  pendingConsents(subjectId: "user-uuid-abc123") {
    slug
    name
    resourceType
    withdrawable
    currentVersion {
      version
      contentRef
      effectiveDate
    }
  }
}
```

**Record acceptance of terms before downloading a 3D model:**

```graphql
mutation AcceptBeforeDownload {
  recordAcceptance(input: {
    licenseSlug: "3d-model-terms"
    context: {
      resource_type: "media_asset"
      resource_id: "sparta-media-uuid-xyz"
      action: "download"
    }
  }) {
    id
    acceptedAt
    licenseVersion {
      version
    }
  }
}
```

**Bulk accept TOS, privacy policy, and marketing opt-in:**

```graphql
mutation FirstLoginAcceptance {
  recordBulkAcceptance(input: {
    licenseSlugs: ["terms-of-service", "privacy-policy", "marketing-opt-in"]
    context: {
      action: "first_login"
    }
  }) {
    id
    acceptedAt
    licenseVersion {
      version
      licenseId
    }
  }
}
```

**Withdraw consent for marketing communications:**

```graphql
mutation OptOutMarketing {
  withdrawConsent(input: {
    licenseSlug: "marketing-opt-in"
    reason: "No longer wish to receive marketing emails"
  }) {
    id
    withdrawnAt
    reason
    license {
      name
      slug
    }
  }
}
```

**Attempt to withdraw a non-withdrawable license (will return an error):**

```graphql
# This will fail because "firmware-eula" has withdrawable = false.
# The error message explains that consent tied to completed downloads
# cannot be withdrawn.
mutation AttemptWithdrawEula {
  withdrawConsent(input: {
    licenseSlug: "firmware-eula"
  }) {
    id
  }
}
# Error: "Cannot withdraw consent for 'Firmware EULA': this license is
# non-withdrawable because it is tied to completed resource downloads.
# Acceptance of this license was a precondition for an action that has
# already been performed."
```

**Publish a new version of the firmware EULA (supersedes the current version):**

```graphql
mutation PublishNewEula {
  publishLicenseVersion(input: {
    licenseSlug: "firmware-eula"
    version: "2.0"
    contentRef: "adeptus:doc-eula-v2-uuid"
    effectiveDate: "2026-03-01T00:00:00Z"
  }) {
    id
    version
    effectiveDate
  }
}
```

**Query a user's full consent history (acceptances and withdrawals) for audit:**

```graphql
query AuditTrail {
  consentHistory(
    subjectId: "user-uuid-abc123"
    pagination: { limit: 50 }
  ) {
    items {
      ... on Acceptance {
        id
        acceptedAt
        ipAddress
        userAgent
        context
      }
      ... on Withdrawal {
        id
        withdrawnAt
        reason
        ipAddress
      }
    }
    totalCount
    hasMore
  }
}
```

**Query a user's consent history filtered by a specific license:**

```graphql
query LicenseAuditTrail {
  consentHistory(
    subjectId: "user-uuid-abc123"
    licenseSlug: "firmware-eula"
    pagination: { limit: 50 }
  ) {
    items {
      ... on Acceptance {
        id
        acceptedAt
      }
      ... on Withdrawal {
        id
        withdrawnAt
        reason
      }
    }
    totalCount
    hasMore
  }
}
```

**Query audit logs (requires consent:*#view permission):**

```graphql
query ViewAuditLogs {
  auditLogs(
    entityType: "license"
    pagination: { limit: 25, offset: 0 }
  ) {
    items {
      id
      entityType
      entityId
      action
      userId
      changes
      createdAt
    }
    totalCount
    hasMore
  }
}
```

### REST Endpoints

In addition to the GraphQL API, Pactum exposes REST endpoints for operational concerns:

- `GET /health` -- Health check with component status (database, Keto connectivity)
- `GET /ready` -- Kubernetes readiness probe
- `GET /live` -- Kubernetes liveness probe
- `GET /metrics` -- Prometheus metrics endpoint

## Cross-Service Integration

Pactum is queried by other services and the frontend before granting access to gated resources. It follows the same synchronous gate pattern used for Ory Keto permission checks.

### Gate Pattern

Other services query Pactum's `consentStatus` endpoint as part of their access control flow. The check happens after authentication (Ory Oathkeeper) and permission verification (Ory Keto), but before the resource is served:

```
Client request
  │
  ├──> Ory Oathkeeper: Is this user authenticated?
  │    └── Yes (JWT with subject ID)
  │
  ├──> Ory Keto: Does this user have permission to access this resource?
  │    └── Yes
  │
  ├──> Pactum: Does this user have active consent for the required license?
  │    ├── Active    → Proceed (serve resource)
  │    ├── Withdrawn → 451 Unavailable For Legal Reasons (consent was withdrawn)
  │    └── NotGiven  → 451 Unavailable For Legal Reasons (with license details)
  │
  └──> Resource served
```

The HTTP 451 response includes the license slug, current version details, and whether the license is withdrawable, enabling the frontend to display the appropriate acceptance dialog and retry the request after the user accepts.

### Integration Points

#### With Artemis (Software Artifact Distribution)

Before generating a pre-signed download URL for a software artifact, Artemis queries Pactum to verify that the user has active consent for the applicable EULA or download terms.

```
User requests artifact download
  → Artemis checks Ory Keto (artifact:fw-v2.1.0#download@user:abc123)
  → Artemis checks Pactum: consentStatus(subjectId, "firmware-eula")
  → If not Active: return 451 with license details
  → If Active: generate pre-signed URL and proceed
```

The firmware EULA is `withdrawable = false` because the download is an irreversible action.

#### With Sparta (Spare Parts Tracking)

Before serving download links for 3D models, CAD files, or other gated media assets, Sparta queries Pactum.

```
User requests 3D model download
  → Sparta checks Ory Keto (spare_part:SP-XYZ#download@user:abc123)
  → Sparta checks Pactum: consentStatus(subjectId, "3d-model-terms")
  → If not Active: return 451 with license details
  → If Active: serve media download link
```

The 3D model download terms are `withdrawable = false` because the download is an irreversible action.

#### With Adeptus (Technical Documentation)

Restricted documentation (e.g., confidential service bulletins that require NDA acceptance) can be gated through Pactum.

```
User requests restricted document
  → Adeptus checks Ory Keto (document:SB-2025-004#view@user:abc123)
  → Adeptus checks Pactum: consentStatus(subjectId, "confidential-nda")
  → If not Active: return 451 with license details
  → If Active: serve document content
```

#### With Frontend (Dioxus)

The frontend queries Pactum at login time and before feature access to determine which acceptance dialogs to show. It also provides a consent management page where users can view their active consents and withdraw from withdrawable licenses.

```
User logs in
  → Frontend queries: pendingConsents(subjectId)
  → If pending: show acceptance dialog(s)
  → User accepts: recordBulkAcceptance(...)
  → Continue to application

User navigates to gated feature
  → Frontend queries: consentStatus(subjectId, "beta-feature-agreement")
  → If not Active: show acceptance dialog
  → User accepts: recordAcceptance(...)
  → Enable feature

User visits consent management page
  → Frontend queries: consentHistory(subjectId)
  → Shows all active consents with withdraw buttons for withdrawable licenses
  → User clicks withdraw: withdrawConsent(...)
  → Consent status updated to Withdrawn
```

### How Pactum References Other Services

| Question | Pactum stores | Resolved via |
|----------|---------------|-------------|
| What are the actual terms? | Content reference (Adeptus doc ID or URL) | **Adeptus**: rendered document, or external URL |
| Who accepted/withdrew? | Opaque subject ID | **Ory Kratos**: identity resolution (never by Pactum) |
| Who can manage licenses? | Nothing -- delegates to Keto | **Ory Keto**: `license:*#manage@group:legal#member` |

### Resolution Pattern

Pactum does not make runtime calls to sibling services. The frontend resolves the terms content by querying Adeptus (or fetching the external URL) using the `content_ref` returned by Pactum. This keeps services decoupled -- if Adeptus is temporarily unavailable, the consent gate still functions (the user just cannot view the terms text until Adeptus recovers).

## Authentication & Permissions

Pactum follows the platform-wide authentication and authorisation architecture using the Ory ecosystem.

### Authentication Flow

1. Client authenticates via Ory Kratos (login) and obtains an OAuth2 token from Ory Hydra
2. Requests pass through Ory Oathkeeper, which validates the JWT and extracts the subject identifier
3. Pactum receives the authenticated request with a verified subject ID in the request context
4. For acceptance and withdrawal recording, the subject ID is extracted from the JWT -- clients cannot impersonate other users

### No PII Storage

Pactum stores only opaque subject identifiers:

- `subject_id` in acceptance and withdrawal records
- `published_by` in license versions
- `user_id` in audit logs

These are opaque strings (e.g., UUIDs) that map to real identities in Ory Kratos. Pactum never stores names, email addresses, or any personally identifiable information.

### Permission Model (Ory Keto)

Access control is expressed as Zanzibar-style relation tuples. Pactum queries Keto for every administrative action.

#### Relation Tuples

```
# Legal team can manage all licenses and view all consent records
license:*#manage@group:legal#member
consent:*#view@group:legal#member

# Engineering admins can manage licenses
license:*#manage@group:engineering-admin#member

# Compliance team can view all consent records for audit purposes
consent:*#view@group:compliance#member

# Data protection officer can view consent and withdrawal records
consent:*#view@group:dpo#member

# Any authenticated user can record their own acceptance or withdrawal
# (enforced by the application -- subject ID from JWT must match)

# Any authenticated service can query consentStatus
# (service-to-service calls use service account JWTs)
```

#### Permission Matrix

| Action | Any User | Legal Team | Compliance | DPO | Engineering Admin |
|--------|----------|------------|------------|-----|-------------------|
| Accept a license (own) | Yes | Yes | -- | -- | Yes |
| Withdraw consent (own, if withdrawable) | Yes | Yes | -- | -- | Yes |
| View own consent history | Yes | -- | -- | -- | -- |
| View any user's consent records | -- | Yes | Yes | Yes | -- |
| Check consentStatus (gate query) | -- | Yes | Yes | -- | Yes (service-to-service) |
| Create / update licenses | -- | Yes | -- | -- | Yes |
| Publish license versions | -- | Yes | -- | -- | Yes |
| View audit logs | -- | Yes | Yes | Yes | -- |

#### Authorisation Flow

```
┌──────────────┐     ┌───────────────┐     ┌──────────────┐
│   Request    │────>│    Pactum     │────>│   Ory Keto   │
│ (subject ID  │     │ (extract      │     │ (check:      │
│  from JWT)   │     │  resource +   │     │  license:*#  │
│              │     │  action)      │     │  manage@     │
│              │<────│               │<────│  subject)    │
│ 200 or 403   │     │ allow/deny    │     │ true/false   │
└──────────────┘     └───────────────┘     └──────────────┘
```

**Note on acceptance and withdrawal recording:** When a user records their own acceptance or withdrawal, Pactum does not query Keto. Any authenticated user can accept or withdraw consent on their own behalf -- the subject ID is extracted from the JWT and cannot be spoofed. Keto is only queried for administrative actions (managing licenses, viewing other users' consent records).

### Audit Logging

Every mutation in Pactum produces an audit log entry:

- **Entity type**: Which table was affected (e.g., `license`, `license_version`, `acceptance`, `withdrawal`)
- **Entity ID**: The UUID of the affected record
- **Action**: What was done (e.g., `license_created`, `version_published`, `acceptance_recorded`, `consent_withdrawn`)
- **User ID**: The opaque subject ID from the JWT
- **Changes**: A JSONB diff showing the relevant details

Audit logs are append-only and immutable. They are never deleted or modified.

## Configuration

Pactum is configured through TOML files and environment variables. Environment variables use the prefix `PACTUM__` with double underscores for nested values.

### Configuration Files

- `config/default.toml` -- Default configuration
- `config/local.toml` -- Local overrides (gitignored)
- `.env` -- Environment variables for development

### Server Configuration

```toml
[server]
host = "0.0.0.0"
port = 3004
workers = 4
request_timeout = 30
cors_enabled = true
cors_origins = ["*"]
```

### Database Configuration

```toml
[database]
url = "postgres://pactum:password@localhost:5432/pactum"
max_connections = 20
min_connections = 5
auto_migrate = true
```

### Authentication Configuration

```toml
[auth.ory]
keto_read_url = "http://keto:4466"
keto_write_url = "http://keto:4467"
oathkeeper_url = "http://oathkeeper:4456"
kratos_url = "http://kratos:4433"
```

### Observability Configuration

```toml
[observability.logging]
level = "info"
format = "json"

[observability.tracing]
enabled = true

[observability.tracing.otlp]
endpoint = "http://localhost:4317"

[observability.metrics]
enabled = true
```

### Environment Variables

All configuration keys can be overridden with environment variables using the `PACTUM__` prefix:

```bash
# Database
PACTUM__DATABASE__URL=postgresql://pactum:password@host:5432/pactum

# Auth
PACTUM__AUTH__ORY__KETO_READ_URL=http://keto:4466
PACTUM__AUTH__ORY__KETO_WRITE_URL=http://keto:4467

# Observability
PACTUM__OBSERVABILITY__TRACING__OTLP__ENDPOINT=http://otel-collector:4317
```

## Development

### Prerequisites

- **Rust** -- 2024 edition (stable toolchain)
- **PostgreSQL 18+**
- **sqlx-cli** -- For migration management (`cargo install sqlx-cli --features postgres`)
- Ory stack (Kratos, Hydra, Keto, Oathkeeper) -- via docker-compose or Ory Network

### Setup

```bash
cd pactum

# Copy and edit environment configuration
cp .env.example .env
# Edit .env with your database URL and Ory stack endpoints
```

### Database Setup

```bash
# Start PostgreSQL (e.g., via container)
podman run --name pactum-postgres \
  -e POSTGRES_DB=pactum \
  -e POSTGRES_USER=pactum \
  -e POSTGRES_PASSWORD=password \
  -p 5436:5432 -d postgres:18

# Migrations run automatically on server startup (database.auto_migrate = true)
# Or run manually:
sqlx migrate run --source db/migrations --database-url "postgresql://pactum:password@localhost:5436/pactum"

# Create a new migration:
sqlx migrate add --source db/migrations create_new_table

# Check migration status:
sqlx migrate info --source db/migrations --database-url "postgresql://pactum:password@localhost:5436/pactum"
```

### Building

```bash
# Build all crates
cargo build

# Build optimised release
cargo build --release

# Check without building
cargo check
```

### Running

```bash
# Run the server (loads .env automatically)
cargo run --bin pactum

# Run with debug logging
RUST_LOG=debug cargo run --bin pactum

# Run with trace-level logging for a specific crate
RUST_LOG=pactum=trace cargo run --bin pactum
```

The server starts on `http://0.0.0.0:3004` by default. Verify with:

```bash
curl http://localhost:3004/live    # 200 OK (always)
curl http://localhost:3004/ready   # 200 OK if database is up
curl http://localhost:3004/health  # JSON health report
```

### Testing

```bash
# Run all tests
cargo test

# Run a specific test
cargo test test_name

# Run with output
cargo test -- --nocapture
```

### Code Quality

```bash
cargo fmt --all          # Format all crates
cargo clippy --all       # Lint all crates
```

## Deployment

### Container Image

```dockerfile
FROM docker.io/rust:1.85-bookworm AS builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates libpq5 && rm -rf /var/lib/apt/lists/*
RUN groupadd -r pactum && useradd -r -g pactum pactum
WORKDIR /app
USER pactum
COPY --from=builder /app/target/release/pactum /usr/local/bin/pactum
EXPOSE 3004
HEALTHCHECK --interval=30s --timeout=10s --start-period=5s --retries=3 \
    CMD curl -f http://localhost:3004/health || exit 1
CMD ["pactum"]
```

### Kubernetes (Helm)

Pactum ships with a Helm chart in `charts/pactum/`.

```bash
# Install with default values
helm install pactum charts/pactum/ --namespace pactum --create-namespace

# Install with production overrides
helm install pactum charts/pactum/ --namespace pactum --create-namespace \
  --set image.repository=registry.example.com/pactum \
  --set image.tag=v0.1.0 \
  --set secrets.databaseUrl="postgresql://pactum:secret@db:5432/pactum" \
  --set ingress.hosts[0].host=api.pactum.prod.example.com

# Upgrade an existing release
helm upgrade pactum charts/pactum/ --namespace pactum

# Render templates without installing (dry run)
helm template pactum charts/pactum/
```

Key values to override per environment:

| Value | Description | Default |
|-------|-------------|---------|
| `image.repository` | Container image | `pactum` |
| `image.tag` | Image tag | `latest` |
| `secrets.databaseUrl` | PostgreSQL connection string | dev placeholder |
| `config.natsUrl` | NATS server URL | `nats://nats:4222` |
| `config.ketoReadUrl` | Ory Keto read API | `http://keto:4466` |
| `config.otlpEndpoint` | OpenTelemetry collector | `http://otel-collector:4317` |
| `ingress.hosts[0].host` | Ingress hostname | `api.pactum.example.com` |
| `replicaCount` | Pod replicas (ignored when HPA enabled) | `3` |
| `autoscaling.enabled` | Enable HorizontalPodAutoscaler | `true` |
| `podDisruptionBudget.enabled` | Enable PodDisruptionBudget | `true` |

See `charts/pactum/values.yaml` for the full list of configurable values.

### Environment Checklist

Before deploying to production, ensure the following are configured:

- [ ] `DATABASE_URL` pointing to a PostgreSQL 18+ instance
- [ ] Ory stack endpoints (Oathkeeper, Hydra, Keto, Kratos)
- [ ] OpenTelemetry collector endpoint for trace collection
- [ ] TLS termination at the load balancer or ingress controller
- [ ] Initial licenses and versions created (e.g., TOS, privacy policy, firmware EULA, marketing opt-in)
