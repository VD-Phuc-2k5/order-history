CREATE TABLE IF NOT EXISTS shop.orders_by_day (
    order_date DATE,
    created_at TIMESTAMP,
    order_id UUID,
    user_id UUID,
    total_amount DECIMAL,
    currency TEXT,
    status TEXT,
    payment_status TEXT,
    PRIMARY KEY ((order_date), created_at, order_id)
) WITH CLUSTERING ORDER BY (created_at DESC, order_id ASC);
