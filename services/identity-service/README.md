# identity-service

Identity owns accounts and refresh sessions. It serves versioned signup, signin, refresh, logout, and current-user endpoints. Passwords use Argon2id. Access tokens are signed JWTs with a 15-minute lifetime; refresh tokens are random, stored only as SHA-256 hashes, rotated at refresh, and revoked at logout.

The service owns `identity_db` and runs its migration with `make migrate-up`. Runtime configuration is supplied through `DATABASE_URL`, `JWT_SECRET`, `BIND_ADDR`, and `DB_MAX_CONNECTIONS`. `JWT_SECRET` must be at least 32 bytes. The process fails at startup if required configuration is missing. Use `make run` after migration.

| Method | Route | Purpose |
| --- | --- | --- |
| POST | `/api/v1/auth/signup` | Create customer account |
| POST | `/api/v1/auth/signin` | Exchange credentials for tokens |
| POST | `/api/v1/auth/refresh` | Rotate refresh token |
| POST | `/api/v1/auth/logout` | Revoke refresh token |
| GET | `/healthz` | Liveness |
| GET | `/readyz` | Postgres readiness |

This service does not emit or consume broker events. Password reset and email verification are outside the first runnable identity slice and will be added before identity is treated as production complete.

