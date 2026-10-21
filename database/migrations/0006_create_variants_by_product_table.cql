CREATE TABLE IF NOT EXISTS shop.variants_by_product (
    product_id UUID,
    variant_id UUID,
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
    PRIMARY KEY ((product_id), variant_id)
);
