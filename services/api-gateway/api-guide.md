# Gateway client guide

Call the gateway on port 3000. Signup and signin are public. Pass the returned access token as `Authorization: Bearer <token>` on protected routes and retain the `X-Request-ID` response header when reporting an error.

