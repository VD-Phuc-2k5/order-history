CREATE TABLE IF NOT EXISTS shop.orders_by_idempotency_key (
    user_id UUID,
    idempotency_key TEXT,
    order_id UUID,
    created_at TIMESTAMP,
    PRIMARY KEY ((user_id), idempotency_key)
);
