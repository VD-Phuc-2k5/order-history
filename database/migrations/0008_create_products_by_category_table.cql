CREATE TABLE IF NOT EXISTS shop.products_by_category (
    category_id UUID,
    created_at TIMESTAMP,
    product_id UUID,
    brand_id UUID,
    name TEXT,
    thumbnail_url TEXT,
    status TEXT,
    PRIMARY KEY ((category_id), created_at, product_id)
) WITH CLUSTERING ORDER BY (created_at DESC, product_id ASC);
