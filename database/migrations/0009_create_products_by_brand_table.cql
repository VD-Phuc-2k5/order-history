CREATE TABLE IF NOT EXISTS shop.products_by_brand (
    brand_id UUID,
    created_at TIMESTAMP,
    product_id UUID,
    category_id UUID,
    name TEXT,
    thumbnail_url TEXT,
    status TEXT,
    PRIMARY KEY ((brand_id), created_at, product_id)
) WITH CLUSTERING ORDER BY (created_at DESC, product_id ASC);
