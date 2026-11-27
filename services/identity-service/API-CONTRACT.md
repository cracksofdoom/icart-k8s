# Identity API contract

All JSON requests use `Content-Type: application/json`. Success responses use `{ "data": ... }`. Errors use `{ "code": string, "message": string, "request_id": string|null, "details": object|null }`.

| Method | Path | Request | 2xx response | Errors |
| --- | --- | --- | --- | --- |
| POST | `/api/v1/auth/signup` | `email`, `password` | 201 `data: {id,email,role}` | 400 INVALID_REQUEST, 409 CONFLICT |
| POST | `/api/v1/auth/signin` | `email`, `password` | 200 `data: {access_token,refresh_token,token_type,expires_in}` | 400 INVALID_REQUEST, 401 UNAUTHORIZED |
| POST | `/api/v1/auth/refresh` | `refresh_token` | 200 same token response | 400 INVALID_REQUEST, 401 UNAUTHORIZED |
| POST | `/api/v1/auth/logout` | `refresh_token` | 204 empty | 400 INVALID_REQUEST |
| GET | `/healthz` | none | 200 `data: {status}` | none |
| GET | `/readyz` | none | 200 `data: {status}` | 503 UNAVAILABLE |

