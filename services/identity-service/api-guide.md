# Identity client guide

Signup and signin use the same email and password shape. Signin returns a 15-minute bearer access token and a rotating refresh token. Store the refresh token securely and replace it after each refresh.

```sh
curl -X POST http://localhost:3001/api/v1/auth/signup -H 'Content-Type: application/json' -d '{"email":"user@example.com","password":"correct-horse-battery"}'
curl -X POST http://localhost:3001/api/v1/auth/signin -H 'Content-Type: application/json' -d '{"email":"user@example.com","password":"correct-horse-battery"}'
```

