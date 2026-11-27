# Architecture

Cart uses Redis as its ephemeral source of truth. Each cart is a hash keyed `cart:user:<id>` or `cart:guest:<id>`, with a seven-day TTL. Mutations and merge use atomic Redis commands or Lua scripts. Prices are not stored in the cart; order service later uses its product replica at checkout. Cart has no SQL schema and no broker events.

