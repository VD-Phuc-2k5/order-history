CREATE TABLE IF NOT EXISTS shop.orders_by_id (
    order_id UUID PRIMARY KEY,
    user_id UUID,
    created_at TIMESTAMP,
    subtotal_amount DECIMAL,
    discount_amount DECIMAL,
    shipping_fee DECIMAL,
    total_amount DECIMAL,
    currency TEXT,
    status TEXT,
    payment_status TEXT,
    shipping_name TEXT,
    shipping_phone TEXT,
    shipping_email TEXT,
    shipping_address TEXT,
    shipping_note TEXT,
    idempotency_key TEXT,
    updated_at TIMESTAMP
);
