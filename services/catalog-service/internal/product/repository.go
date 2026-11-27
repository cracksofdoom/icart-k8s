package product

import (
	"context"

	"github.com/google/uuid"
	"github.com/jackc/pgx/v5"
	"github.com/jackc/pgx/v5/pgxpool"
)

const columns = "id,category_id,name,description,price_minor,currency"

type Repository struct{ DB *pgxpool.Pool }

func (repo Repository) ByID(ctx context.Context, id uuid.UUID) (Product, error) {
	var p Product
	err := repo.DB.QueryRow(ctx, "SELECT "+columns+" FROM products WHERE id=$1", id).Scan(&p.ID, &p.CategoryID, &p.Name, &p.Description, &p.PriceMinor, &p.Currency)
	return p, err
}

func (repo Repository) List(ctx context.Context, cursor uuid.UUID, category uuid.UUID, name string, limit int) ([]Product, error) {
	rows, err := repo.DB.Query(ctx, `SELECT id,category_id,name,description,price_minor,currency FROM products
        WHERE ($1::uuid='00000000-0000-0000-0000-000000000000' OR id>$1)
          AND ($2::uuid='00000000-0000-0000-0000-000000000000' OR category_id=$2)
          AND ($3::text='' OR name ILIKE '%'||$3||'%')
        ORDER BY id LIMIT $4`, cursor, category, name, limit)
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	items := make([]Product, 0, limit)
	for rows.Next() {
		var p Product
		if err := rows.Scan(&p.ID, &p.CategoryID, &p.Name, &p.Description, &p.PriceMinor, &p.Currency); err != nil {
			return nil, err
		}
		items = append(items, p)
	}
	return items, rows.Err()
}

func (repo Repository) Create(ctx context.Context, tx pgx.Tx, p Product) error {
	_, err := tx.Exec(ctx, "INSERT INTO products(id,category_id,name,description,price_minor,currency) VALUES($1,$2,$3,$4,$5,$6)", p.ID, p.CategoryID, p.Name, p.Description, p.PriceMinor, p.Currency)
	return err
}

func (repo Repository) Update(ctx context.Context, tx pgx.Tx, p Product) error {
	_, err := tx.Exec(ctx, "UPDATE products SET category_id=$2,name=$3,description=$4,price_minor=$5,currency=$6,updated_at=now() WHERE id=$1", p.ID, p.CategoryID, p.Name, p.Description, p.PriceMinor, p.Currency)
	return err
}
