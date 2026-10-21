CREATE TABLE IF NOT EXISTS shop.users (
    user_id UUID PRIMARY KEY,
    full_name TEXT,
    email TEXT,
    password_hash TEXT,
    phone TEXT,
    status TEXT,
    created_at TIMESTAMP,
    updated_at TIMESTAMP
);
