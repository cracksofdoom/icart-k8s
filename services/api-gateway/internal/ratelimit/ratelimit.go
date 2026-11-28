package ratelimit

import (
	"log/slog"
	"net"
	"net/http"
	"time"

	"icart/common/httpx"

	"github.com/go-chi/chi/v5/middleware"
	"github.com/redis/go-redis/v9"
)

var bucket = redis.NewScript(`
	local key=KEYS[1]
	local now=tonumber(ARGV[1])
	local capacity=tonumber(ARGV[2])
	local refill=tonumber(ARGV[3])
	local data=redis.call('HMGET',key,'tokens','updated')
	local tokens=tonumber(data[1]) or capacity
	local updated=tonumber(data[2]) or now
	tokens=math.min(capacity,tokens+math.max(0,now-updated)*refill)
	local allowed=0
	if tokens>=1 then tokens=tokens-1 allowed=1 end
	redis.call('HSET',key,'tokens',tokens,'updated',now)
	redis.call('EXPIRE',key,120)
	return allowed
`)

func Middleware(rdb *redis.Client, logger *slog.Logger) func(http.Handler) http.Handler {
	return func(next http.Handler) http.Handler {
		return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
			host, _, err := net.SplitHostPort(r.RemoteAddr)
			if err != nil {
				host = r.RemoteAddr
			}
			capacity := 60
			if r.URL.Path == "/api/v1/auth/signin" || r.URL.Path == "/api/v1/auth/signup" {
				capacity = 30
			}
			result, err := bucket.Run(r.Context(), rdb, []string{"gateway:ratelimit:" + host}, float64(time.Now().UnixNano())/1e9, capacity, float64(capacity)/60).Int()
			if err != nil {
				logger.Error("rate limiter unavailable; allowing request", "error", err)
			} else if result == 0 {
				httpx.Failure(w, http.StatusTooManyRequests, "RATE_LIMITED", "rate limit exceeded", middleware.GetReqID(r.Context()))
				return
			}
			next.ServeHTTP(w, r)
		})
	}
}
