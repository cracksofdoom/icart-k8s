# Architecture

The auth controller validates JSON and calls the auth service. The service owns hashing, JWT issuance and session rotation; the repository owns SQL. `identity_db` contains `users`, `refresh_tokens` and `audit_log`. There are no cross-service database references. Identity does not participate in checkout saga steps and has no broker events.

