---
paths:
  - "apps/api/src/helpers/auth.rs"
  - "**/*auth*"
  - "**/*session*"
  - "**/*password*"
---

# RSAuth Integration

For account features, follow [DotMCP security](https://github.com/atb00ker/dotmcp/blob/main/development/rules/SECURITY.md) and the [RSAuth integration guide](https://github.com/atb00ker/rsauth/blob/main/docs/integration.md).

[ADR-005](../../docs/adr/005-authentication-with-rsauth.md) describes the integration boundary. RSAuth's router serves `/api/auth` and `/api/admin`. Every other route under `/api` sits behind its guard. `apps/api/src/helpers/auth.rs` is the only module outside the composition root and the route list that names RSAuth. Core knows a `Caller`, never an account. Reference `auth.users (id)` for account relationships.
