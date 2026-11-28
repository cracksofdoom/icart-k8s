package order

import (
	"github.com/google/uuid"
)

type CreateItem struct {
	ProductID uuid.UUID `json:"product_id"`
	Quantity  int64     `json:"quantity"`
}
type CreateRequest struct {
	Items []CreateItem `json:"items"`
	Phone string       `json:"phone"`
	Email string       `json:"email"`
}
type Item struct {
	ProductID  uuid.UUID `json:"product_id"`
	Name       string    `json:"name"`
	PriceMinor int64     `json:"price_minor"`
	Quantity   int64     `json:"quantity"`
}
type View struct {
	ID         uuid.UUID `json:"id"`
	UserID     uuid.UUID `json:"user_id"`
	State      string    `json:"state"`
	TotalMinor int64     `json:"total_minor"`
	Currency   string    `json:"currency"`
	Items      []Item    `json:"items"`
	Phone      string    `json:"phone"`
	Email      string    `json:"email"`
}
