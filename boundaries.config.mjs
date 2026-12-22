// Dependency boundaries between workspace crates, checked by `pnpm boundaries`
// (scripts/boundaries.mjs). Cargo already limits a crate to what its Cargo.toml lists; these
// rules stop the wrong entries from being added there.
//
// `from` is a crate name; `to` lists crates it must not depend on directly (normal or build
// dependencies; dev-dependencies are only compiled for tests and are not checked).

/** @type {{ forbidden: { name: string, severity: "error" | "warn", comment: string, from: string, to: string[] }[] }} */
export default {
  forbidden: [
    {
      name: "core-no-infrastructure",
      severity: "error",
      comment:
        "packages/core must not depend on database, apps, contracts, or HTTP/database/logging implementations",
      from: "inkspace-core",
      to: [
        "inkspace-api",
        "inkspace-cloud",
        "inkspace-contracts",
        "inkspace-database",
        "inkspace-editor",
        "inkspace-logger",
        "inkspace-middleware",
        "inkspace-security",
        "inkspace-storage",
        "aes-gcm",
        "aws-lc-rs",
        "axum",
        "cap-std",
        "hyper",
        "reqwest",
        "rsauth",
        "sqlx",
        "tower",
        "tower-http",
        "tracing-subscriber",
        "utoipa",
      ],
    },
    {
      name: "cloud-adapter-only",
      severity: "error",
      comment:
        "packages/cloud only talks to Nextcloud and OxiCloud: no routes, database or accounts",
      from: "inkspace-cloud",
      to: [
        "inkspace-api",
        "inkspace-contracts",
        "inkspace-database",
        "inkspace-editor",
        "inkspace-middleware",
        "inkspace-storage",
        "axum",
        "rsauth",
        "sqlx",
      ],
    },
    {
      name: "editor-adapter-only",
      severity: "error",
      comment: "packages/editor only talks to the document server: no routes, database or accounts",
      from: "inkspace-editor",
      to: [
        "inkspace-api",
        "inkspace-cloud",
        "inkspace-contracts",
        "inkspace-database",
        "inkspace-middleware",
        "inkspace-storage",
        "axum",
        "rsauth",
        "sqlx",
      ],
    },
    {
      name: "security-adapter-only",
      severity: "error",
      comment:
        "packages/security holds the cipher and the HTTP client of the adapters: no routes, database or accounts",
      from: "inkspace-security",
      to: [
        "inkspace-api",
        "inkspace-cloud",
        "inkspace-contracts",
        "inkspace-database",
        "inkspace-editor",
        "inkspace-middleware",
        "inkspace-storage",
        "axum",
        "rsauth",
        "sqlx",
      ],
    },
    {
      name: "storage-adapter-only",
      severity: "error",
      comment: "packages/storage only reads and writes files: no routes, database or accounts",
      from: "inkspace-storage",
      to: [
        "inkspace-api",
        "inkspace-cloud",
        "inkspace-contracts",
        "inkspace-database",
        "inkspace-editor",
        "inkspace-middleware",
        "inkspace-security",
        "axum",
        "rsauth",
        "sqlx",
        "reqwest",
      ],
    },
    {
      name: "database-no-apps",
      severity: "error",
      comment: "packages/database must not depend on apps or HTTP crates",
      from: "inkspace-database",
      to: ["inkspace-api", "inkspace-middleware", "axum", "tower-http", "utoipa"],
    },
    {
      name: "middleware-no-database",
      severity: "error",
      comment: "packages/middleware must not depend on packages/database",
      from: "inkspace-middleware",
      to: ["inkspace-database", "sqlx"],
    },
    {
      name: "logger-no-database",
      severity: "error",
      comment: "packages/logger must not depend on packages/database",
      from: "inkspace-logger",
      to: ["inkspace-database", "sqlx"],
    },
    {
      name: "contracts-no-infrastructure",
      severity: "error",
      comment: "packages/contracts must stay transport-agnostic (no database, apps, axum, or sqlx)",
      from: "inkspace-contracts",
      to: ["inkspace-api", "inkspace-database", "axum", "sqlx"],
    },
  ],
};
