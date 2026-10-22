CREATE TABLE IF NOT EXISTS shop.product_sales_by_day (
    product_id UUID,
    sales_date DATE,
    quantity_sold COUNTER,
    PRIMARY KEY ((product_id), sales_date)
) WITH CLUSTERING ORDER BY (sales_date DESC);
