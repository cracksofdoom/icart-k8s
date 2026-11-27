package auth

import "testing"

func TestVerifyRejectsMalformedToken(t *testing.T) {
	if _, err := VerifyHS256("not-a-token", []byte("a-secret")); err == nil {
		t.Fatal("malformed token was accepted")
	}
}
