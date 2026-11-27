module icart/api-gateway

go 1.26.0

require (
	github.com/go-chi/chi/v5 v5.2.3
	github.com/redis/go-redis/v9 v9.24.0
	icart/common v0.0.0
)

require (
	github.com/cespare/xxhash/v2 v2.3.0 // indirect
	go.uber.org/atomic v1.12.0 // indirect
	golang.org/x/sys v0.50.0 // indirect
)

replace icart/common => ../../libs/go-common
