CREATE TABLE IF NOT EXISTS shop.users_by_email (
    email TEXT PRIMARY KEY,
    user_id UUID,
    full_name TEXT,
    status TEXT
);
