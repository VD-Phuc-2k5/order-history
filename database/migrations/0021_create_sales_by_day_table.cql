CREATE TABLE IF NOT EXISTS shop.sales_by_day (
    sales_date DATE,
    category_id UUID,
    revenue DECIMAL,
    order_count BIGINT,
    currency TEXT,
    updated_at TIMESTAMP,
    PRIMARY KEY ((sales_date), category_id)
);
