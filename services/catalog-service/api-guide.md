# Catalog client guide

```sh
curl 'http://localhost:3000/api/v1/products?limit=20&name=shirt'
curl 'http://localhost:3000/api/v1/categories'
```

Admin writes require `Authorization: Bearer <access-token>` where the JWT role is `admin`. Product creation requires an existing category ID.

