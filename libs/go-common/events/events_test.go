package events

import "testing"

func TestTopic(t *testing.T) {
	tests := []struct {
		eventType string
		want      string
	}{
		{"catalog.product.created.v1", "catalog-product-created"},
		{"order.order.stock_reserved.v1", "order-order-stock-reserved"},
		{"payment.payment.failed.v1", "payment-payment-failed"},
	}
	for _, test := range tests {
		got, err := Topic(test.eventType)
		if err != nil || got != test.want {
			t.Errorf("Topic(%q) = %q, %v; want %q", test.eventType, got, err, test.want)
		}
	}
}
