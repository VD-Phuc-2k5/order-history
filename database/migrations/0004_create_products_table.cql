CREATE TABLE IF NOT EXISTS shop.products (
    product_id UUID PRIMARY KEY,
    brand_id UUID,
    category_id UUID,
    name TEXT,
    slug TEXT,
    description TEXT,
    specifications MAP<TEXT, TEXT>,
    thumbnail_url TEXT,
    gallery_urls LIST<TEXT>,
    status TEXT,
    created_at TIMESTAMP,
    updated_at TIMESTAMP
);
