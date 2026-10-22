-- Baseline migration runner for the local Cassandra container.
-- Run from the repository root:
-- docker compose exec cassandra cqlsh -f /migrations/migrate.cql

SOURCE '/migrations/0001_create_shop_keyspace.cql';
SOURCE '/migrations/0002_create_brands_table.cql';
SOURCE '/migrations/0003_create_categories_table.cql';
SOURCE '/migrations/0004_create_products_table.cql';
SOURCE '/migrations/0005_create_product_variants_table.cql';
SOURCE '/migrations/0006_create_variants_by_product_table.cql';
SOURCE '/migrations/0007_create_variants_by_sku_table.cql';
SOURCE '/migrations/0008_create_products_by_category_table.cql';
SOURCE '/migrations/0009_create_products_by_brand_table.cql';
SOURCE '/migrations/0010_create_inventory_by_variant_table.cql';
SOURCE '/migrations/0011_create_users_table.cql';
SOURCE '/migrations/0012_create_users_by_email_table.cql';
SOURCE '/migrations/0013_create_carts_by_user_table.cql';
SOURCE '/migrations/0014_create_orders_by_id_table.cql';
SOURCE '/migrations/0015_create_orders_by_user_table.cql';
SOURCE '/migrations/0016_create_order_items_by_order_table.cql';
SOURCE '/migrations/0017_create_orders_by_day_table.cql';
SOURCE '/migrations/0018_create_orders_by_idempotency_key_table.cql';
SOURCE '/migrations/0019_create_payments_by_order_table.cql';
SOURCE '/migrations/0020_create_payment_events_table.cql';
SOURCE '/migrations/0021_create_sales_by_day_table.cql';
SOURCE '/migrations/0022_create_search_sync_events_by_day_table.cql';
SOURCE '/migrations/0023_add_role_to_users.cql';
SOURCE '/migrations/0024_add_role_to_users_by_email.cql';
SOURCE '/migrations/0025_create_product_sales_by_day_table.cql';
