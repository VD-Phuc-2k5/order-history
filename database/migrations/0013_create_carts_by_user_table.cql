CREATE TABLE IF NOT EXISTS shop.carts_by_user (
    user_id UUID,
    variant_id UUID,
    product_id UUID,
    product_name TEXT,
    sku TEXT,
    color_name TEXT,
    storage_gb INT,
    unit_price DECIMAL,
    currency TEXT,
    quantity INT,
    image_url TEXT,
    updated_at TIMESTAMP,
    PRIMARY KEY ((user_id), variant_id)
);
