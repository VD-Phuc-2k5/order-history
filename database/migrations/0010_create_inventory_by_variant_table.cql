CREATE TABLE IF NOT EXISTS shop.inventory_by_variant (
    variant_id UUID PRIMARY KEY,
    available_quantity INT,
    reserved_quantity INT,
    updated_at TIMESTAMP
);
