CREATE TABLE IF NOT EXISTS shop.orders_by_user (
    user_id UUID,
    created_at TIMESTAMP,
    order_id UUID,
    total_amount DECIMAL,
    currency TEXT,
    status TEXT,
    payment_status TEXT,
    PRIMARY KEY ((user_id), created_at, order_id)
) WITH CLUSTERING ORDER BY (created_at DESC, order_id ASC);
