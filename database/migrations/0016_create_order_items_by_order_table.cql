CREATE TABLE IF NOT EXISTS shop.order_items_by_order (
    order_id UUID,
    item_id UUID,
    product_id UUID,
    variant_id UUID,
    sku TEXT,
    product_name TEXT,
    color_name TEXT,
    storage_gb INT,
    ram_gb INT,
    unit_price DECIMAL,
    currency TEXT,
    quantity INT,
    line_discount DECIMAL,
    line_total DECIMAL,
    PRIMARY KEY ((order_id), item_id)
);
