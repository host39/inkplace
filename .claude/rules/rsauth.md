---
paths:
  - "apps/api/src/helpers/auth.rs"
  - "**/*auth*"
  - "**/*session*"
  - "**/*password*"
---

# RSAuth Integration

For account features, follow [DotMCP security](https://github.com/atb00ker/dotmcp/blob/main/development/rules/SECURITY.md) and the [RSAuth integration guide](https://github.com/atb00ker/rsauth/blob/main/docs/integration.md).

[ADR-005](../../docs/adr/005-authentication-with-rsauth.md) describes the integration boundary. RSAuth's router serves `/api/auth` and `/api/admin`. Every other route under `/api` sits behind its guard. The guard reads a body of up to 2 MB and checks the session again. Routes that take files sit behind `guard().stream()` and pass their body through `transfer::content_of`, which does that check itself. What Inkspace hands out itself, such as the token of an editor window, counts only while `Accounts::admit` says so. `apps/api/src/helpers/auth.rs` is the only module outside the composition root and the route list that names RSAuth. Core knows a `Caller`, never an account. Reference `auth.users (id)` for account relationships.
