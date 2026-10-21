CREATE TABLE IF NOT EXISTS shop.brands (
    brand_id UUID PRIMARY KEY,
    name TEXT,
    slug TEXT,
    logo_url TEXT,
    status TEXT,
    created_at TIMESTAMP,
    updated_at TIMESTAMP
);
