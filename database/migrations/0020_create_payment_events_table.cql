CREATE TABLE IF NOT EXISTS shop.payment_events (
    provider_event_id TEXT PRIMARY KEY,
    order_id UUID,
    payment_id UUID,
    received_at TIMESTAMP,
    processed_at TIMESTAMP,
    status TEXT
);
