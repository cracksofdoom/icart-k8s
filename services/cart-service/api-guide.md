# Cart client guide

Generate a random UUIDv4 for a guest cart and keep it on the client. Send it in `X-Guest-ID` until signin. After signin, call merge with that ID and the access token. Each write refreshes the seven-day TTL.

```sh
curl -H 'X-Guest-ID: 907db35e-0df2-494b-ad15-bb2f405b9cef' http://localhost:3000/api/v1/cart
```

