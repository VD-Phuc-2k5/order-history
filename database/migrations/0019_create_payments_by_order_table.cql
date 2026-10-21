CREATE TABLE IF NOT EXISTS shop.payments_by_order (
    order_id UUID,
    payment_id UUID,
    provider TEXT,
    provider_transaction_id TEXT,
    amount DECIMAL,
    currency TEXT,
    status TEXT,
    created_at TIMESTAMP,
    updated_at TIMESTAMP,
    PRIMARY KEY ((order_id), payment_id)
);
