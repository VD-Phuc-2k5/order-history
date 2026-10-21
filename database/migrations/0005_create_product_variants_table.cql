CREATE TABLE IF NOT EXISTS shop.product_variants (
    variant_id UUID PRIMARY KEY,
    product_id UUID,
    sku TEXT,
    color_name TEXT,
    color_code TEXT,
    storage_gb INT,
    ram_gb INT,
    price DECIMAL,
    original_price DECIMAL,
    currency TEXT,
    image_url TEXT,
    status TEXT,
    created_at TIMESTAMP,
    updated_at TIMESTAMP
);
