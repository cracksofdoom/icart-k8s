# iCart API collection

Import `icart.postman_collection.json` and one of the `*.postman_environment.json` files into Postman or Bruno. Each environment JSON contains both Postman's `values` array and Bruno's `variables` array, so the same file works in either importer. In Bruno, import the collection first, then open **Environments → Configure → Import** and select the environment JSON. `icart.openapi.json` is the OpenAPI 3 document for the same HTTP routes. The collection includes each service's health endpoints, including notification, which has no other HTTP routes. The outbox relay has no HTTP routes.

## Local Compose

From the repository root, run `docker compose -f compose.yaml -f contracts/openapi/compose.ports.yaml up -d --build`. The override publishes the direct service ports needed for payment, inventory reservations, the order product replica, and service health checks. The root Compose file already publishes the gateway on `127.0.0.1:3000` and order on `127.0.0.1:13005`.

Import `icart.local.postman_environment.json` and select **iCart Local Compose**. For clients running inside the Compose `platform` network, select **iCart Docker network** instead. That environment uses service DNS names and cannot resolve from a normal host process.

Set `accessToken` after signing in, `adminToken` from an admin account, and `internalToken` to the value of `INTERNAL_TOKEN` in the local root `.env`. Keep these values in your API client's local environment; the checked-in files contain no credentials. Set `refreshToken` from the sign-in response. Replace the zero UUID values with IDs returned by earlier requests. `guestId` is a sample UUIDv4; give each guest a distinct value.

Typical flow: sign up or sign in, create a category and product with an admin token, set stock, add the product to a cart, then create an order. Use a fresh `orderIdempotencyKey` for each new checkout and a fresh `paymentIdempotencyKey` for each new payment intent. The guest cart examples use `X-Guest-ID`; the authenticated cart examples use bearer auth. Inventory reservations, payments, and the order product replica use `X-Internal-Token` and direct service URLs because the gateway does not expose these internal routes. Payment refunds currently return 503.

`generate.py` is the source for the JSON artifacts. Run `python3 contracts/openapi/generate.py` after changing its route inventory.
