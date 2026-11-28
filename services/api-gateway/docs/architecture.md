# Architecture

The gateway owns no data. It proxies authentication, cart, inventory, catalog and order routes to their service owners. JWT signatures are checked before protected proxy calls. Rate limiting uses Redis and fails open if Redis is unavailable. The circuit breaker is per upstream service and opens after three transport or 5xx failures. Notification and payment services are internal only.
