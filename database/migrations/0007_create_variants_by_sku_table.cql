CREATE TABLE IF NOT EXISTS shop.variants_by_sku (
    sku TEXT PRIMARY KEY,
    variant_id UUID,
    product_id UUID,
    status TEXT
);
