package order

import (
	"context"

	"github.com/google/uuid"
	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
)

func ByID(ctx context.Context, pool *pgxpool.Pool, id uuid.UUID) (View, error) {
	var view View
	err := pool.QueryRow(ctx, "SELECT id,user_id,state,total_minor,currency,COALESCE(phone,''),COALESCE(email,'') FROM orders WHERE id=$1", id).Scan(&view.ID, &view.UserID, &view.State, &view.TotalMinor, &view.Currency, &view.Phone, &view.Email)
	if err != nil {
		return view, err
	}
	rows, err := pool.Query(ctx, "SELECT product_id,name,price_minor,quantity FROM order_items WHERE order_id=$1 ORDER BY id", id)
	if err != nil {
		return view, err
	}
	defer rows.Close()
	view.Items = []Item{}
	for rows.Next() {
		var item Item
		if err := rows.Scan(&item.ProductID, &item.Name, &item.PriceMinor, &item.Quantity); err != nil {
			return view, err
		}
		view.Items = append(view.Items, item)
	}
	return view, rows.Err()
}

func ByKey(ctx context.Context, tx pgx.Tx, userID uuid.UUID, key string) (uuid.UUID, []byte, error) {
	var id uuid.UUID
	var hash []byte
	err := tx.QueryRow(ctx, "SELECT id,request_hash FROM orders WHERE user_id=$1 AND idempotency_key=$2", userID, key).Scan(&id, &hash)
	return id, hash, err
}

func Price(ctx context.Context, tx pgx.Tx, productID uuid.UUID) (string, int64, string, error) {
	var name, currency string
	var price int64
	err := tx.QueryRow(ctx, "SELECT name,price_minor,currency FROM product_replica WHERE product_id=$1", productID).Scan(&name, &price, &currency)
	return name, price, currency, err
}

func Insert(ctx context.Context, tx pgx.Tx, view View, key string, hash []byte) error {
	_, err := tx.Exec(ctx, "INSERT INTO orders(id,user_id,idempotency_key,request_hash,state,total_minor,currency,phone,email) VALUES($1,$2,$3,$4,'PENDING',$5,$6,$7,$8)", view.ID, view.UserID, key, hash, view.TotalMinor, view.Currency, view.Phone, view.Email)
	if err != nil {
		return err
	}
	for _, item := range view.Items {
		id, err := uuid.NewV7()
		if err != nil {
			return err
		}
		if _, err := tx.Exec(ctx, "INSERT INTO order_items(id,order_id,product_id,name,price_minor,quantity) VALUES($1,$2,$3,$4,$5,$6)", id, view.ID, item.ProductID, item.Name, item.PriceMinor, item.Quantity); err != nil {
			return err
		}
	}
	return nil
}
