use std::{
    collections::{HashMap, HashSet},
    env,
    net::{IpAddr, Ipv4Addr, SocketAddr},
    str::FromStr,
    sync::Arc,
};

use argon2::{Argon2, PasswordHasher, password_hash::SaltString};
use async_trait::async_trait;
use bigdecimal::BigDecimal;
use chrono::{DateTime, NaiveDate, Utc};
use scylla::{
    client::session::Session,
    client::session_builder::SessionBuilder,
    errors::TranslationError,
    policies::address_translator::{AddressTranslator, UntranslatedPeer},
    value::Counter,
};
use tokio::sync::OnceCell;
use uuid::Uuid;

use crate::{application::ShopRepository, domain::*};

const DEMO_USER_ID: &str = "10000000-0000-4000-8000-000000000001";
const ADMIN_USER_ID: &str = "10000000-0000-4000-8000-000000000002";
const PHONE_CATEGORY_ID: &str = "20000000-0000-4000-8000-000000000001";
const STORE_TOTAL_CATEGORY_ID: &str = "00000000-0000-0000-0000-000000000000";

pub struct CassandraShopRepository {
    endpoint: String,
    session: OnceCell<Session>,
}

struct LocalDockerAddressTranslator;

#[async_trait]
impl AddressTranslator for LocalDockerAddressTranslator {
    async fn translate_address(
        &self,
        untranslated_peer: &UntranslatedPeer,
    ) -> Result<SocketAddr, TranslationError> {
        Ok(SocketAddr::new(
            IpAddr::V4(Ipv4Addr::LOCALHOST),
            untranslated_peer.untranslated_address().port(),
        ))
    }
}

#[derive(Clone)]
struct SeedProduct {
    id: Uuid,
    brand_id: Uuid,
    name: &'static str,
    slug: &'static str,
    description: &'static str,
}

#[derive(Clone)]
struct SeedVariant {
    id: Uuid,
    product_id: Uuid,
    sku: &'static str,
    color: &'static str,
    color_code: &'static str,
    storage: i32,
    ram: i32,
    price: &'static str,
    original_price: &'static str,
    stock: i32,
}

impl CassandraShopRepository {
    pub fn from_env() -> Self {
        let host = env::var("CASSANDRA_HOST").unwrap_or_else(|_| "127.0.0.1".into());
        let port = env::var("CASSANDRA_PORT").unwrap_or_else(|_| "9042".into());
        Self {
            endpoint: format!("{host}:{port}"),
            session: OnceCell::new(),
        }
    }

    async fn session(&self) -> Result<&Session, String> {
        self.session
            .get_or_try_init(|| async {
                let mut builder = SessionBuilder::new().known_node(&self.endpoint);
                if self.endpoint.starts_with("127.0.0.1:")
                    || self.endpoint.starts_with("localhost:")
                {
                    builder = builder.address_translator(Arc::new(LocalDockerAddressTranslator));
                }
                builder
                    .build()
                    .await
                    .map_err(|error| {
                        format!(
                            "Không thể kết nối Cassandra tại {}. Hãy chạy docker compose up -d. Chi tiết: {error}",
                            self.endpoint
                        )
                    })
            })
            .await
    }

    fn parse_id(value: &str, label: &str) -> Result<Uuid, String> {
        Uuid::parse_str(value).map_err(|_| format!("Mã {label} không hợp lệ."))
    }

    fn money(value: &str) -> Result<BigDecimal, String> {
        BigDecimal::from_str(value).map_err(|error| format!("Giá trị tiền không hợp lệ: {error}"))
    }

    fn db_error(context: &str, error: impl std::fmt::Display) -> String {
        format!("{context}: {error}")
    }

    fn password_hash(password: &str, salt: &str) -> Result<String, String> {
        let salt = SaltString::encode_b64(salt.as_bytes())
            .map_err(|error| format!("Không thể tạo salt mật khẩu: {error}"))?;
        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|hash| hash.to_string())
            .map_err(|error| format!("Không thể băm mật khẩu: {error}"))
    }

    async fn product_name(&self, product_id: Uuid) -> Result<String, String> {
        let rows = self
            .session()
            .await?
            .query_unpaged(
                "SELECT name FROM shop.products WHERE product_id = ?",
                (product_id,),
            )
            .await
            .map_err(|error| Self::db_error("Không thể đọc sản phẩm", error))?
            .into_rows_result()
            .map_err(|error| Self::db_error("Dữ liệu sản phẩm không hợp lệ", error))?;
        rows.maybe_first_row::<(String,)>()
            .map_err(|error| Self::db_error("Không thể giải mã sản phẩm", error))?
            .map(|row| row.0)
            .ok_or_else(|| "Không tìm thấy sản phẩm.".into())
    }

    async fn variant_inventory(&self, variant_id: Uuid) -> Result<(i32, i32), String> {
        let rows = self
            .session()
            .await?
            .query_unpaged(
                "SELECT available_quantity, reserved_quantity FROM shop.inventory_by_variant WHERE variant_id = ?",
                (variant_id,),
            )
            .await
            .map_err(|error| Self::db_error("Không thể đọc tồn kho", error))?
            .into_rows_result()
            .map_err(|error| Self::db_error("Dữ liệu tồn kho không hợp lệ", error))?;
        rows.maybe_first_row::<(i32, i32)>()
            .map_err(|error| Self::db_error("Không thể giải mã tồn kho", error))?
            .ok_or_else(|| "Chưa có thông tin tồn kho cho phiên bản này.".into())
    }

    async fn cart_rows(&self, user_id: Uuid) -> Result<Vec<CartItemView>, String> {
        let result = self
            .session()
            .await?
            .query_unpaged(
                "SELECT variant_id, product_id, product_name, sku, color_name, storage_gb, unit_price, currency, quantity, image_url FROM shop.carts_by_user WHERE user_id = ?",
                (user_id,),
            )
            .await
            .map_err(|error| Self::db_error("Không thể đọc giỏ hàng", error))?
            .into_rows_result()
            .map_err(|error| Self::db_error("Dữ liệu giỏ hàng không hợp lệ", error))?;

        result
            .rows::<(
                Uuid,
                Uuid,
                String,
                String,
                String,
                i32,
                BigDecimal,
                String,
                i32,
                String,
            )>()
            .map_err(|error| Self::db_error("Không thể giải mã giỏ hàng", error))?
            .map(|row| {
                let (
                    variant_id,
                    product_id,
                    product_name,
                    sku,
                    color_name,
                    storage_gb,
                    unit_price,
                    currency,
                    quantity,
                    image_url,
                ) =
                    row.map_err(|error| Self::db_error("Không thể giải mã dòng giỏ hàng", error))?;
                Ok(CartItemView {
                    variant_id: variant_id.to_string(),
                    product_id: product_id.to_string(),
                    product_name,
                    sku,
                    color_name,
                    storage_gb,
                    unit_price: unit_price.to_string(),
                    currency,
                    quantity,
                    image_url,
                })
            })
            .collect()
    }

    fn cart_view(items: Vec<CartItemView>) -> Result<CartView, String> {
        let total = items.iter().try_fold(BigDecimal::from(0), |sum, item| {
            Ok::<_, String>(sum + Self::money(&item.unit_price)? * BigDecimal::from(item.quantity))
        })?;
        Ok(CartView {
            items,
            total_amount: total.to_string(),
            currency: "VND".into(),
        })
    }

    fn seed_products() -> Result<(Vec<SeedProduct>, Vec<SeedVariant>), String> {
        let apple = Self::parse_id("30000000-0000-4000-8000-000000000001", "hãng")?;
        let samsung = Self::parse_id("30000000-0000-4000-8000-000000000002", "hãng")?;
        let xiaomi = Self::parse_id("30000000-0000-4000-8000-000000000003", "hãng")?;
        let products = vec![
            SeedProduct {
                id: Self::parse_id("40000000-0000-4000-8000-000000000001", "sản phẩm")?,
                brand_id: apple,
                name: "iPhone 16 Pro",
                slug: "iphone-16-pro",
                description: "Khung titan, camera chuyên nghiệp và hiệu năng mạnh mẽ cho công việc hằng ngày.",
            },
            SeedProduct {
                id: Self::parse_id("40000000-0000-4000-8000-000000000002", "sản phẩm")?,
                brand_id: samsung,
                name: "Galaxy S25 Ultra",
                slug: "galaxy-s25-ultra",
                description: "Màn hình lớn, bút S Pen và trải nghiệm AI linh hoạt cho người dùng sáng tạo.",
            },
            SeedProduct {
                id: Self::parse_id("40000000-0000-4000-8000-000000000003", "sản phẩm")?,
                brand_id: xiaomi,
                name: "Xiaomi 15",
                slug: "xiaomi-15",
                description: "Thiết kế gọn, sạc nhanh và camera chất lượng cao trong phân khúc flagship.",
            },
        ];
        let variants = vec![
            SeedVariant {
                id: Self::parse_id("50000000-0000-4000-8000-000000000001", "phiên bản")?,
                product_id: products[0].id,
                sku: "IP16P-256-TI",
                color: "Titan tự nhiên",
                color_code: "#b7aa98",
                storage: 256,
                ram: 8,
                price: "28990000",
                original_price: "31990000",
                stock: 12,
            },
            SeedVariant {
                id: Self::parse_id("50000000-0000-4000-8000-000000000002", "phiên bản")?,
                product_id: products[0].id,
                sku: "IP16P-512-BK",
                color: "Titan đen",
                color_code: "#252525",
                storage: 512,
                ram: 8,
                price: "34990000",
                original_price: "37990000",
                stock: 7,
            },
            SeedVariant {
                id: Self::parse_id("50000000-0000-4000-8000-000000000003", "phiên bản")?,
                product_id: products[1].id,
                sku: "S25U-256-SV",
                color: "Titan bạc",
                color_code: "#c7c7c5",
                storage: 256,
                ram: 12,
                price: "26990000",
                original_price: "30990000",
                stock: 15,
            },
            SeedVariant {
                id: Self::parse_id("50000000-0000-4000-8000-000000000004", "phiên bản")?,
                product_id: products[1].id,
                sku: "S25U-512-BL",
                color: "Titan xanh",
                color_code: "#70818b",
                storage: 512,
                ram: 12,
                price: "31990000",
                original_price: "34990000",
                stock: 9,
            },
            SeedVariant {
                id: Self::parse_id("50000000-0000-4000-8000-000000000005", "phiên bản")?,
                product_id: products[2].id,
                sku: "MI15-256-GR",
                color: "Xanh lá",
                color_code: "#809b8d",
                storage: 256,
                ram: 12,
                price: "19990000",
                original_price: "22990000",
                stock: 18,
            },
            SeedVariant {
                id: Self::parse_id("50000000-0000-4000-8000-000000000006", "phiên bản")?,
                product_id: products[2].id,
                sku: "MI15-512-WH",
                color: "Trắng",
                color_code: "#eeeeea",
                storage: 512,
                ram: 12,
                price: "22990000",
                original_price: "24990000",
                stock: 11,
            },
        ];
        Ok((products, variants))
    }
}

#[async_trait]
impl ShopRepository for CassandraShopRepository {
    async fn bootstrap_demo(&self) -> Result<Storefront, String> {
        let session = self.session().await?;
        let now = Utc::now();
        let category_id = Self::parse_id(PHONE_CATEGORY_ID, "danh mục")?;
        let user_id = Self::parse_id(DEMO_USER_ID, "người dùng")?;
        let admin_id = Self::parse_id(ADMIN_USER_ID, "quản trị viên")?;
        let brands = [
            (
                Self::parse_id("30000000-0000-4000-8000-000000000001", "hãng")?,
                "Apple",
                "apple",
            ),
            (
                Self::parse_id("30000000-0000-4000-8000-000000000002", "hãng")?,
                "Samsung",
                "samsung",
            ),
            (
                Self::parse_id("30000000-0000-4000-8000-000000000003", "hãng")?,
                "Xiaomi",
                "xiaomi",
            ),
        ];

        session
            .query_unpaged(
                "INSERT INTO shop.categories (category_id, name, slug, description, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
                (category_id, "Điện thoại", "dien-thoai", "Điện thoại thông minh chính hãng", "active", now, now),
            )
            .await
            .map_err(|error| Self::db_error("Không thể tạo danh mục mẫu", error))?;

        for (brand_id, name, slug) in brands {
            session
                .query_unpaged(
                    "INSERT INTO shop.brands (brand_id, name, slug, logo_url, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
                    (brand_id, name, slug, "", "active", now, now),
                )
                .await
                .map_err(|error| Self::db_error("Không thể tạo hãng mẫu", error))?;
        }

        let demo_users = [
            (
                user_id,
                "Khách hàng Demo",
                "customer@phonestore.local",
                "Customer@123",
                "customer",
                "0901234567",
                "phonestore-customer",
            ),
            (
                admin_id,
                "Quản trị viên",
                "admin@phonestore.local",
                "Admin@123",
                "admin",
                "0900000000",
                "phonestore-admin",
            ),
        ];
        for (id, name, email, password, role, phone, salt) in demo_users {
            let password_hash = Self::password_hash(password, salt)?;
            session.query_unpaged(
                "INSERT INTO shop.users (user_id, full_name, email, password_hash, phone, role, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
                (id, name, email, password_hash.as_str(), phone, role, "active", now, now),
            ).await.map_err(|error| Self::db_error("Không thể tạo người dùng mẫu", error))?;
            session.query_unpaged(
                "INSERT INTO shop.users_by_email (email, user_id, full_name, role, status) VALUES (?, ?, ?, ?, ?)",
                (email, id, name, role, "active"),
            ).await.map_err(|error| Self::db_error("Không thể tạo chỉ mục email mẫu", error))?;
        }

        let existing_storefront = self.storefront().await?;
        if !existing_storefront.products.is_empty() {
            return Ok(existing_storefront);
        }

        let (products, variants) = Self::seed_products()?;
        for product in &products {
            session
                .query_unpaged(
                    "INSERT INTO shop.products (product_id, brand_id, category_id, name, slug, description, thumbnail_url, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                    (product.id, product.brand_id, category_id, product.name, product.slug, product.description, "", "active", now, now),
                )
                .await
                .map_err(|error| Self::db_error("Không thể tạo sản phẩm mẫu", error))?;
            session
                .query_unpaged(
                    "INSERT INTO shop.products_by_category (category_id, created_at, product_id, brand_id, name, thumbnail_url, status) VALUES (?, ?, ?, ?, ?, ?, ?)",
                    (category_id, now, product.id, product.brand_id, product.name, "", "active"),
                )
                .await
                .map_err(|error| Self::db_error("Không thể cập nhật sản phẩm theo danh mục", error))?;
            session
                .query_unpaged(
                    "INSERT INTO shop.products_by_brand (brand_id, created_at, product_id, category_id, name, thumbnail_url, status) VALUES (?, ?, ?, ?, ?, ?, ?)",
                    (product.brand_id, now, product.id, category_id, product.name, "", "active"),
                )
                .await
                .map_err(|error| Self::db_error("Không thể cập nhật sản phẩm theo hãng", error))?;
            let payload =
                serde_json::json!({ "productId": product.id, "operation": "upsert" }).to_string();
            session
                .query_unpaged(
                    "INSERT INTO shop.search_sync_events_by_day (event_date, event_id, entity_type, entity_id, operation, payload, created_at, status, retry_count) VALUES (?, now(), ?, ?, ?, ?, ?, ?, ?)",
                    (now.date_naive(), "product", product.id, "upsert", payload, now, "pending", 0_i32),
                )
                .await
                .map_err(|error| Self::db_error("Không thể tạo hàng đợi tìm kiếm", error))?;
        }

        for variant in variants {
            let price = Self::money(variant.price)?;
            let original_price = Self::money(variant.original_price)?;
            session
                .query_unpaged(
                    "INSERT INTO shop.product_variants (variant_id, product_id, sku, color_name, color_code, storage_gb, ram_gb, price, original_price, currency, image_url, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                    (variant.id, variant.product_id, variant.sku, variant.color, variant.color_code, variant.storage, variant.ram, &price, &original_price, "VND", "", "active", now, now),
                )
                .await
                .map_err(|error| Self::db_error("Không thể tạo phiên bản mẫu", error))?;
            session
                .query_unpaged(
                    "INSERT INTO shop.variants_by_product (product_id, variant_id, sku, color_name, color_code, storage_gb, ram_gb, price, original_price, currency, image_url, status) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                    (variant.product_id, variant.id, variant.sku, variant.color, variant.color_code, variant.storage, variant.ram, &price, &original_price, "VND", "", "active"),
                )
                .await
                .map_err(|error| Self::db_error("Không thể cập nhật phiên bản theo sản phẩm", error))?;
            session
                .query_unpaged(
                    "INSERT INTO shop.variants_by_sku (sku, variant_id, product_id, status) VALUES (?, ?, ?, ?)",
                    (variant.sku, variant.id, variant.product_id, "active"),
                )
                .await
                .map_err(|error| Self::db_error("Không thể cập nhật phiên bản theo SKU", error))?;
            session
                .query_unpaged(
                    "INSERT INTO shop.inventory_by_variant (variant_id, available_quantity, reserved_quantity, updated_at) VALUES (?, ?, ?, ?)",
                    (variant.id, variant.stock, 0_i32, now),
                )
                .await
                .map_err(|error| Self::db_error("Không thể tạo tồn kho mẫu", error))?;
        }
        self.storefront().await
    }

    async fn storefront(&self) -> Result<Storefront, String> {
        let session = self.session().await?;
        let categories_result = session
            .query_unpaged("SELECT category_id, name FROM shop.categories", &[])
            .await
            .map_err(|error| Self::db_error("Không thể đọc danh mục", error))?
            .into_rows_result()
            .map_err(|error| Self::db_error("Dữ liệu danh mục không hợp lệ", error))?;
        let categories: Vec<(Uuid, String)> = categories_result
            .rows::<(Uuid, String)>()
            .map_err(|error| Self::db_error("Không thể giải mã danh mục", error))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| Self::db_error("Không thể giải mã dòng danh mục", error))?;

        let mut products = Vec::new();
        let mut seen_product_ids = HashSet::new();
        for (category_id, category_name) in &categories {
            let product_rows = session
                .query_unpaged(
                    "SELECT product_id, brand_id, name, thumbnail_url, created_at FROM shop.products_by_category WHERE category_id = ?",
                    (*category_id,),
                )
                .await
                .map_err(|error| Self::db_error("Không thể đọc sản phẩm theo danh mục", error))?
                .into_rows_result()
                .map_err(|error| Self::db_error("Dữ liệu sản phẩm không hợp lệ", error))?;
            let product_rows = product_rows
                .rows::<(Uuid, Uuid, String, String, DateTime<Utc>)>()
                .map_err(|error| Self::db_error("Không thể giải mã sản phẩm", error))?;
            for row in product_rows {
                let (product_id, brand_id, product_name, thumbnail_url, created_at) =
                    row.map_err(|error| Self::db_error("Không thể giải mã dòng sản phẩm", error))?;
                if !seen_product_ids.insert(product_id) {
                    continue;
                }
                let details = session
                    .query_unpaged(
                        "SELECT description FROM shop.products WHERE product_id = ?",
                        (product_id,),
                    )
                    .await
                    .map_err(|error| Self::db_error("Không thể đọc mô tả sản phẩm", error))?
                    .into_rows_result()
                    .map_err(|error| Self::db_error("Mô tả sản phẩm không hợp lệ", error))?
                    .maybe_first_row::<(String,)>()
                    .map_err(|error| Self::db_error("Không thể giải mã mô tả", error))?
                    .map(|row| row.0)
                    .unwrap_or_default();
                let brand_name = session
                    .query_unpaged(
                        "SELECT name FROM shop.brands WHERE brand_id = ?",
                        (brand_id,),
                    )
                    .await
                    .map_err(|error| Self::db_error("Không thể đọc hãng", error))?
                    .into_rows_result()
                    .map_err(|error| Self::db_error("Dữ liệu hãng không hợp lệ", error))?
                    .maybe_first_row::<(String,)>()
                    .map_err(|error| Self::db_error("Không thể giải mã hãng", error))?
                    .map(|row| row.0)
                    .unwrap_or_else(|| "Khác".into());
                let variant_rows = session
                    .query_unpaged(
                        "SELECT variant_id, sku, color_name, storage_gb, ram_gb, price, original_price, currency, image_url FROM shop.variants_by_product WHERE product_id = ?",
                        (product_id,),
                    )
                    .await
                    .map_err(|error| Self::db_error("Không thể đọc phiên bản", error))?
                    .into_rows_result()
                    .map_err(|error| Self::db_error("Dữ liệu phiên bản không hợp lệ", error))?;
                let mut variants = Vec::new();
                for variant_row in variant_rows
                    .rows::<(
                        Uuid,
                        String,
                        String,
                        i32,
                        i32,
                        BigDecimal,
                        BigDecimal,
                        String,
                        String,
                    )>()
                    .map_err(|error| Self::db_error("Không thể giải mã phiên bản", error))?
                {
                    let (
                        variant_id,
                        sku,
                        color_name,
                        storage_gb,
                        ram_gb,
                        price,
                        original_price,
                        currency,
                        image_url,
                    ) = variant_row.map_err(|error| {
                        Self::db_error("Không thể giải mã dòng phiên bản", error)
                    })?;
                    let (available_quantity, _) =
                        self.variant_inventory(variant_id).await.unwrap_or((0, 0));
                    variants.push(VariantView {
                        id: variant_id.to_string(),
                        sku,
                        color_name,
                        storage_gb,
                        ram_gb,
                        price: price.to_string(),
                        original_price: original_price.to_string(),
                        currency,
                        image_url,
                        available_quantity,
                    });
                }
                products.push(ProductView {
                    id: product_id.to_string(),
                    brand_id: brand_id.to_string(),
                    category_id: category_id.to_string(),
                    brand_name,
                    category_name: category_name.clone(),
                    name: product_name,
                    description: details,
                    thumbnail_url,
                    created_at: created_at.to_rfc3339(),
                    variants,
                });
            }
        }
        Ok(Storefront {
            categories: categories
                .into_iter()
                .map(|(id, name)| CategoryView {
                    id: id.to_string(),
                    name,
                })
                .collect(),
            products,
        })
    }

    async fn user_credentials(&self, email: &str) -> Result<Option<UserCredentials>, String> {
        let session = self.session().await?;
        let index = session
            .query_unpaged(
                "SELECT user_id, full_name, role, status FROM shop.users_by_email WHERE email = ?",
                (email,),
            )
            .await
            .map_err(|error| Self::db_error("Không thể đọc tài khoản", error))?
            .into_rows_result()
            .map_err(|error| Self::db_error("Dữ liệu tài khoản không hợp lệ", error))?
            .maybe_first_row::<(Uuid, String, String, String)>()
            .map_err(|error| Self::db_error("Không thể giải mã tài khoản", error))?;
        let Some((user_id, full_name, role, status)) = index else {
            return Ok(None);
        };
        if status != "active" {
            return Ok(None);
        }
        let password_hash = session
            .query_unpaged(
                "SELECT password_hash FROM shop.users WHERE user_id = ?",
                (user_id,),
            )
            .await
            .map_err(|error| Self::db_error("Không thể đọc mật khẩu", error))?
            .into_rows_result()
            .map_err(|error| Self::db_error("Dữ liệu mật khẩu không hợp lệ", error))?
            .maybe_first_row::<(String,)>()
            .map_err(|error| Self::db_error("Không thể giải mã mật khẩu", error))?
            .map(|row| row.0);
        Ok(password_hash.map(|password_hash| UserCredentials {
            user: AuthenticatedUser {
                id: user_id.to_string(),
                full_name,
                email: email.into(),
                role,
            },
            password_hash,
        }))
    }

    async fn order_owner(&self, order_id: &str) -> Result<String, String> {
        let order_id = Self::parse_id(order_id, "đơn hàng")?;
        self.session()
            .await?
            .query_unpaged(
                "SELECT user_id FROM shop.orders_by_id WHERE order_id = ?",
                (order_id,),
            )
            .await
            .map_err(|error| Self::db_error("Không thể đọc chủ đơn hàng", error))?
            .into_rows_result()
            .map_err(|error| Self::db_error("Dữ liệu chủ đơn không hợp lệ", error))?
            .maybe_first_row::<(Uuid,)>()
            .map_err(|error| Self::db_error("Không thể giải mã chủ đơn", error))?
            .map(|row| row.0.to_string())
            .ok_or_else(|| "Không tìm thấy đơn hàng.".into())
    }

    async fn cart(&self, user_id: &str) -> Result<CartView, String> {
        Self::cart_view(
            self.cart_rows(Self::parse_id(user_id, "người dùng")?)
                .await?,
        )
    }

    async fn add_to_cart(&self, input: AddCartItemInput) -> Result<CartView, String> {
        let user_id = Self::parse_id(&input.user_id, "người dùng")?;
        let variant_id = Self::parse_id(&input.variant_id, "phiên bản")?;
        let (available, _) = self.variant_inventory(variant_id).await?;
        let session = self.session().await?;
        let variant_result = session
            .query_unpaged(
                "SELECT product_id, sku, color_name, storage_gb, price, currency, image_url FROM shop.product_variants WHERE variant_id = ?",
                (variant_id,),
            )
            .await
            .map_err(|error| Self::db_error("Không thể đọc phiên bản", error))?
            .into_rows_result()
            .map_err(|error| Self::db_error("Dữ liệu phiên bản không hợp lệ", error))?;
        let (product_id, sku, color_name, storage_gb, price, currency, image_url) = variant_result
            .maybe_first_row::<(Uuid, String, String, i32, BigDecimal, String, String)>()
            .map_err(|error| Self::db_error("Không thể giải mã phiên bản", error))?
            .ok_or_else(|| "Không tìm thấy phiên bản sản phẩm.".to_string())?;
        let existing = self
            .cart_rows(user_id)
            .await?
            .into_iter()
            .find(|item| item.variant_id == input.variant_id);
        let quantity = existing.map_or(input.quantity, |item| item.quantity + input.quantity);
        if quantity > available {
            return Err(format!("Chỉ còn {available} sản phẩm trong kho."));
        }
        let product_name = self.product_name(product_id).await?;
        session
            .query_unpaged(
                "INSERT INTO shop.carts_by_user (user_id, variant_id, product_id, product_name, sku, color_name, storage_gb, unit_price, currency, quantity, image_url, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                (user_id, variant_id, product_id, product_name, sku, color_name, storage_gb, price, currency, quantity, image_url, Utc::now()),
            )
            .await
            .map_err(|error| Self::db_error("Không thể thêm vào giỏ hàng", error))?;
        self.cart(&input.user_id).await
    }

    async fn update_cart_item(&self, input: UpdateCartItemInput) -> Result<CartView, String> {
        let user_id = Self::parse_id(&input.user_id, "người dùng")?;
        let variant_id = Self::parse_id(&input.variant_id, "phiên bản")?;
        let session = self.session().await?;
        if input.quantity == 0 {
            session
                .query_unpaged(
                    "DELETE FROM shop.carts_by_user WHERE user_id = ? AND variant_id = ?",
                    (user_id, variant_id),
                )
                .await
                .map_err(|error| Self::db_error("Không thể xóa sản phẩm khỏi giỏ", error))?;
        } else {
            let (available, _) = self.variant_inventory(variant_id).await?;
            if input.quantity > available {
                return Err(format!("Chỉ còn {available} sản phẩm trong kho."));
            }
            session.query_unpaged("UPDATE shop.carts_by_user SET quantity = ?, updated_at = ? WHERE user_id = ? AND variant_id = ?", (input.quantity, Utc::now(), user_id, variant_id)).await
                .map_err(|error| Self::db_error("Không thể cập nhật giỏ hàng", error))?;
        }
        self.cart(&input.user_id).await
    }

    async fn checkout(&self, input: CheckoutInput) -> Result<CheckoutResult, String> {
        let user_id = Self::parse_id(&input.user_id, "người dùng")?;
        let session = self.session().await?;
        let existing = session.query_unpaged(
            "SELECT order_id FROM shop.orders_by_idempotency_key WHERE user_id = ? AND idempotency_key = ?",
            (user_id, input.idempotency_key.as_str()),
        ).await.map_err(|error| Self::db_error("Không thể kiểm tra mã đơn", error))?
            .into_rows_result().map_err(|error| Self::db_error("Dữ liệu mã đơn không hợp lệ", error))?
            .maybe_first_row::<(Uuid,)>().map_err(|error| Self::db_error("Không thể giải mã mã đơn", error))?;
        if let Some((order_id,)) = existing {
            let detail = self.order_detail(&order_id.to_string()).await?;
            return Ok(CheckoutResult {
                order_id: order_id.to_string(),
                total_amount: detail.order.total_amount,
                status: detail.order.status,
            });
        }

        let items = self.cart_rows(user_id).await?;
        if items.is_empty() {
            return Err("Giỏ hàng đang trống.".into());
        }
        for item in &items {
            let (available, _) = self
                .variant_inventory(Self::parse_id(&item.variant_id, "phiên bản")?)
                .await?;
            if item.quantity > available {
                return Err(format!(
                    "{} chỉ còn {available} sản phẩm.",
                    item.product_name
                ));
            }
        }

        let now = Utc::now();
        let order_id = Uuid::new_v4();
        let payment_id = Uuid::new_v4();
        let subtotal = items.iter().try_fold(BigDecimal::from(0), |sum, item| {
            Ok::<_, String>(sum + Self::money(&item.unit_price)? * BigDecimal::from(item.quantity))
        })?;
        let discount = BigDecimal::from(0);
        let shipping_fee = if subtotal >= Self::money("20000000")? {
            BigDecimal::from(0)
        } else {
            Self::money("30000")?
        };
        let total = &subtotal - &discount + &shipping_fee;

        session.query_unpaged(
            "INSERT INTO shop.orders_by_idempotency_key (user_id, idempotency_key, order_id, created_at) VALUES (?, ?, ?, ?) IF NOT EXISTS",
            (user_id, input.idempotency_key.as_str(), order_id, now),
        ).await.map_err(|error| Self::db_error("Không thể giữ mã tạo đơn", error))?;
        session.query_unpaged(
            "INSERT INTO shop.orders_by_id (order_id, user_id, created_at, subtotal_amount, discount_amount, shipping_fee, total_amount, currency, status, payment_status, shipping_name, shipping_phone, shipping_email, shipping_address, shipping_note, idempotency_key) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            (order_id, user_id, now, &subtotal, &discount, &shipping_fee, &total, "VND", "pending", "cod_pending", input.shipping_name.as_str(), input.shipping_phone.as_str(), input.shipping_email.as_str(), input.shipping_address.as_str(), input.shipping_note.as_str(), input.idempotency_key.as_str()),
        ).await.map_err(|error| Self::db_error("Không thể tạo đơn hàng", error))?;
        session.query_unpaged(
            "INSERT INTO shop.orders_by_user (user_id, created_at, order_id, total_amount, currency, status, payment_status) VALUES (?, ?, ?, ?, ?, ?, ?)",
            (user_id, now, order_id, &total, "VND", "pending", "cod_pending"),
        ).await.map_err(|error| Self::db_error("Không thể cập nhật lịch sử đơn", error))?;
        session.query_unpaged(
            "INSERT INTO shop.orders_by_day (order_date, created_at, order_id, user_id, total_amount, currency, status, payment_status) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
            (now.date_naive(), now, order_id, user_id, &total, "VND", "pending", "cod_pending"),
        ).await.map_err(|error| Self::db_error("Không thể cập nhật đơn theo ngày", error))?;

        let mut revenue_by_category: HashMap<Uuid, BigDecimal> = HashMap::new();
        for item in &items {
            let variant_id = Self::parse_id(&item.variant_id, "phiên bản")?;
            let product_id = Self::parse_id(&item.product_id, "sản phẩm")?;
            let item_id = Uuid::new_v4();
            let variant = session
                .query_unpaged(
                    "SELECT ram_gb FROM shop.product_variants WHERE variant_id = ?",
                    (variant_id,),
                )
                .await
                .map_err(|error| Self::db_error("Không thể đọc RAM phiên bản", error))?
                .into_rows_result()
                .map_err(|error| Self::db_error("Dữ liệu RAM không hợp lệ", error))?
                .maybe_first_row::<(i32,)>()
                .map_err(|error| Self::db_error("Không thể giải mã RAM", error))?
                .map(|row| row.0)
                .unwrap_or(0);
            let unit_price = Self::money(&item.unit_price)?;
            let line_total = &unit_price * BigDecimal::from(item.quantity);
            session.query_unpaged(
                "INSERT INTO shop.order_items_by_order (order_id, item_id, product_id, variant_id, sku, product_name, color_name, storage_gb, ram_gb, unit_price, currency, quantity, line_discount, line_total) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                (order_id, item_id, product_id, variant_id, item.sku.as_str(), item.product_name.as_str(), item.color_name.as_str(), item.storage_gb, variant, &unit_price, item.currency.as_str(), item.quantity, BigDecimal::from(0), &line_total),
            ).await.map_err(|error| Self::db_error("Không thể lưu chi tiết đơn", error))?;
            session
                .query_unpaged(
                    "UPDATE shop.product_sales_by_day SET quantity_sold = quantity_sold + ? WHERE product_id = ? AND sales_date = ?",
                    (Counter(i64::from(item.quantity)), product_id, now.date_naive()),
                )
                .await
                .map_err(|error| Self::db_error("Không thể cập nhật số lượng bán theo ngày", error))?;
            let (available, reserved) = self.variant_inventory(variant_id).await?;
            session.query_unpaged(
                "UPDATE shop.inventory_by_variant SET available_quantity = ?, reserved_quantity = ?, updated_at = ? WHERE variant_id = ?",
                (available - item.quantity, reserved + item.quantity, now, variant_id),
            ).await.map_err(|error| Self::db_error("Không thể cập nhật tồn kho", error))?;
            let category_id = session
                .query_unpaged(
                    "SELECT category_id FROM shop.products WHERE product_id = ?",
                    (product_id,),
                )
                .await
                .map_err(|error| Self::db_error("Không thể đọc danh mục sản phẩm", error))?
                .into_rows_result()
                .map_err(|error| Self::db_error("Dữ liệu danh mục không hợp lệ", error))?
                .maybe_first_row::<(Uuid,)>()
                .map_err(|error| Self::db_error("Không thể giải mã danh mục", error))?
                .map(|row| row.0)
                .unwrap_or(Self::parse_id(PHONE_CATEGORY_ID, "danh mục")?);
            *revenue_by_category
                .entry(category_id)
                .or_insert_with(|| BigDecimal::from(0)) += line_total;
            session
                .query_unpaged(
                    "DELETE FROM shop.carts_by_user WHERE user_id = ? AND variant_id = ?",
                    (user_id, variant_id),
                )
                .await
                .map_err(|error| Self::db_error("Không thể dọn giỏ hàng", error))?;
        }

        session.query_unpaged(
            "INSERT INTO shop.payments_by_order (order_id, payment_id, provider, provider_transaction_id, amount, currency, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
            (order_id, payment_id, "cod", format!("COD-{order_id}"), &total, "VND", "pending", now, now),
        ).await.map_err(|error| Self::db_error("Không thể tạo thanh toán", error))?;
        session.query_unpaged(
            "INSERT INTO shop.payment_events (provider_event_id, order_id, payment_id, received_at, processed_at, status) VALUES (?, ?, ?, ?, ?, ?)",
            (format!("checkout-{order_id}"), order_id, payment_id, now, now, "accepted"),
        ).await.map_err(|error| Self::db_error("Không thể lưu sự kiện thanh toán", error))?;

        revenue_by_category.insert(
            Self::parse_id(STORE_TOTAL_CATEGORY_ID, "danh mục tổng")?,
            total.clone(),
        );
        for (category_id, revenue) in revenue_by_category {
            let current = session.query_unpaged(
                "SELECT revenue, order_count FROM shop.sales_by_day WHERE sales_date = ? AND category_id = ?",
                (now.date_naive(), category_id),
            ).await.map_err(|error| Self::db_error("Không thể đọc doanh thu", error))?.into_rows_result()
                .map_err(|error| Self::db_error("Dữ liệu doanh thu không hợp lệ", error))?.maybe_first_row::<(BigDecimal, i64)>()
                .map_err(|error| Self::db_error("Không thể giải mã doanh thu", error))?;
            let (current_revenue, current_count) = current.unwrap_or((BigDecimal::from(0), 0));
            session.query_unpaged(
                "INSERT INTO shop.sales_by_day (sales_date, category_id, revenue, order_count, currency, updated_at) VALUES (?, ?, ?, ?, ?, ?)",
                (now.date_naive(), category_id, current_revenue + revenue, current_count + 1, "VND", now),
            ).await.map_err(|error| Self::db_error("Không thể cập nhật doanh thu", error))?;
        }

        Ok(CheckoutResult {
            order_id: order_id.to_string(),
            total_amount: total.to_string(),
            status: "pending".into(),
        })
    }

    async fn orders(&self, user_id: &str) -> Result<Vec<OrderSummary>, String> {
        let user_id = Self::parse_id(user_id, "người dùng")?;
        let result = self.session().await?.query_unpaged(
            "SELECT order_id, created_at, total_amount, currency, status, payment_status FROM shop.orders_by_user WHERE user_id = ?",
            (user_id,),
        ).await.map_err(|error| Self::db_error("Không thể đọc lịch sử đơn", error))?.into_rows_result()
            .map_err(|error| Self::db_error("Dữ liệu lịch sử đơn không hợp lệ", error))?;
        result
            .rows::<(Uuid, DateTime<Utc>, BigDecimal, String, String, String)>()
            .map_err(|error| Self::db_error("Không thể giải mã lịch sử đơn", error))?
            .map(|row| {
                let (order_id, created_at, total_amount, currency, status, payment_status) =
                    row.map_err(|error| Self::db_error("Không thể giải mã dòng đơn", error))?;
                Ok(OrderSummary {
                    order_id: order_id.to_string(),
                    created_at: created_at.to_rfc3339(),
                    total_amount: total_amount.to_string(),
                    currency,
                    status,
                    payment_status,
                })
            })
            .collect()
    }

    async fn order_detail(&self, order_id: &str) -> Result<OrderDetail, String> {
        let order_id = Self::parse_id(order_id, "đơn hàng")?;
        let session = self.session().await?;
        let order = session.query_unpaged(
            "SELECT created_at, total_amount, currency, status, payment_status, shipping_name, shipping_phone, shipping_email, shipping_address, shipping_note FROM shop.orders_by_id WHERE order_id = ?",
            (order_id,),
        ).await.map_err(|error| Self::db_error("Không thể đọc đơn hàng", error))?.into_rows_result()
            .map_err(|error| Self::db_error("Dữ liệu đơn hàng không hợp lệ", error))?.maybe_first_row::<(DateTime<Utc>, BigDecimal, String, String, String, String, String, String, String, String)>()
            .map_err(|error| Self::db_error("Không thể giải mã đơn hàng", error))?.ok_or_else(|| "Không tìm thấy đơn hàng.".to_string())?;
        let item_result = session.query_unpaged(
            "SELECT product_name, sku, color_name, storage_gb, ram_gb, unit_price, currency, quantity, line_total FROM shop.order_items_by_order WHERE order_id = ?",
            (order_id,),
        ).await.map_err(|error| Self::db_error("Không thể đọc chi tiết đơn", error))?.into_rows_result()
            .map_err(|error| Self::db_error("Dữ liệu chi tiết đơn không hợp lệ", error))?;
        let items = item_result
            .rows::<(
                String,
                String,
                String,
                i32,
                i32,
                BigDecimal,
                String,
                i32,
                BigDecimal,
            )>()
            .map_err(|error| Self::db_error("Không thể giải mã chi tiết đơn", error))?
            .map(|row| {
                let (
                    product_name,
                    sku,
                    color_name,
                    storage_gb,
                    ram_gb,
                    unit_price,
                    currency,
                    quantity,
                    line_total,
                ) =
                    row.map_err(|error| Self::db_error("Không thể giải mã dòng chi tiết", error))?;
                Ok(OrderItemView {
                    product_name,
                    sku,
                    color_name,
                    storage_gb,
                    ram_gb,
                    unit_price: unit_price.to_string(),
                    currency,
                    quantity,
                    line_total: line_total.to_string(),
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(OrderDetail {
            order: OrderSummary {
                order_id: order_id.to_string(),
                created_at: order.0.to_rfc3339(),
                total_amount: order.1.to_string(),
                currency: order.2,
                status: order.3,
                payment_status: order.4,
            },
            shipping_name: order.5,
            shipping_phone: order.6,
            shipping_email: order.7,
            shipping_address: order.8,
            shipping_note: order.9,
            items,
        })
    }

    async fn admin_dashboard(&self) -> Result<AdminDashboard, String> {
        let session = self.session().await?;
        let date: NaiveDate = Utc::now().date_naive();
        let total_category = Self::parse_id(STORE_TOTAL_CATEGORY_ID, "danh mục tổng")?;
        let sales = session.query_unpaged("SELECT revenue, order_count FROM shop.sales_by_day WHERE sales_date = ? AND category_id = ?", (date, total_category)).await
            .map_err(|error| Self::db_error("Không thể đọc tổng doanh thu", error))?.into_rows_result()
            .map_err(|error| Self::db_error("Dữ liệu doanh thu không hợp lệ", error))?.maybe_first_row::<(BigDecimal, i64)>()
            .map_err(|error| Self::db_error("Không thể giải mã doanh thu", error))?.unwrap_or((BigDecimal::from(0), 0));
        let order_result = session.query_unpaged("SELECT order_id, created_at, total_amount, currency, status, payment_status FROM shop.orders_by_day WHERE order_date = ?", (date,)).await
            .map_err(|error| Self::db_error("Không thể đọc đơn theo ngày", error))?.into_rows_result()
            .map_err(|error| Self::db_error("Dữ liệu đơn theo ngày không hợp lệ", error))?;
        let orders = order_result
            .rows::<(Uuid, DateTime<Utc>, BigDecimal, String, String, String)>()
            .map_err(|error| Self::db_error("Không thể giải mã đơn theo ngày", error))?
            .map(|row| {
                let (id, created, total, currency, status, payment_status) =
                    row.map_err(|error| Self::db_error("Không thể giải mã dòng đơn", error))?;
                Ok(OrderSummary {
                    order_id: id.to_string(),
                    created_at: created.to_rfc3339(),
                    total_amount: total.to_string(),
                    currency,
                    status,
                    payment_status,
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let inventory_result = session.query_unpaged("SELECT variant_id, available_quantity, reserved_quantity FROM shop.inventory_by_variant", &[]).await
            .map_err(|error| Self::db_error("Không thể đọc tồn kho quản trị", error))?.into_rows_result()
            .map_err(|error| Self::db_error("Dữ liệu tồn kho không hợp lệ", error))?;
        let mut inventory = Vec::new();
        for row in inventory_result
            .rows::<(Uuid, i32, i32)>()
            .map_err(|error| Self::db_error("Không thể giải mã tồn kho", error))?
        {
            let (variant_id, available_quantity, reserved_quantity) =
                row.map_err(|error| Self::db_error("Không thể giải mã dòng tồn kho", error))?;
            let variant = session
                .query_unpaged(
                    "SELECT product_id, sku FROM shop.product_variants WHERE variant_id = ?",
                    (variant_id,),
                )
                .await
                .map_err(|error| Self::db_error("Không thể đọc phiên bản quản trị", error))?
                .into_rows_result()
                .map_err(|error| Self::db_error("Dữ liệu phiên bản không hợp lệ", error))?
                .maybe_first_row::<(Uuid, String)>()
                .map_err(|error| Self::db_error("Không thể giải mã phiên bản quản trị", error))?;
            if let Some((product_id, sku)) = variant {
                inventory.push(InventorySummary {
                    variant_id: variant_id.to_string(),
                    sku,
                    product_name: self.product_name(product_id).await?,
                    available_quantity,
                    reserved_quantity,
                });
            }
        }
        inventory.sort_by(|left, right| {
            left.product_name
                .cmp(&right.product_name)
                .then(left.sku.cmp(&right.sku))
        });
        Ok(AdminDashboard {
            date: date.to_string(),
            revenue: sales.0.to_string(),
            order_count: sales.1,
            orders,
            inventory,
        })
    }

    async fn product_sales_by_day(&self, product_id: &str) -> Result<Vec<ProductSalesDay>, String> {
        let product_id = Self::parse_id(product_id, "sản phẩm")?;
        let product_name = self.product_name(product_id).await?;
        let rows = self
            .session()
            .await?
            .query_unpaged(
                "SELECT sales_date, quantity_sold FROM shop.product_sales_by_day WHERE product_id = ?",
                (product_id,),
            )
            .await
            .map_err(|error| Self::db_error("Không thể đọc thống kê sản phẩm", error))?
            .into_rows_result()
            .map_err(|error| Self::db_error("Dữ liệu thống kê sản phẩm không hợp lệ", error))?;
        rows.rows::<(NaiveDate, Counter)>()
            .map_err(|error| Self::db_error("Không thể giải mã thống kê sản phẩm", error))?
            .map(|row| {
                let (date, quantity_sold) =
                    row.map_err(|error| Self::db_error("Không thể giải mã dòng thống kê", error))?;
                Ok(ProductSalesDay {
                    date: date.to_string(),
                    product_name: product_name.clone(),
                    quantity_sold: quantity_sold.0,
                })
            })
            .collect()
    }

    async fn update_order_status(&self, input: UpdateOrderStatusInput) -> Result<(), String> {
        let order_id = Self::parse_id(&input.order_id, "đơn hàng")?;
        let session = self.session().await?;
        let identity = session
            .query_unpaged(
                "SELECT user_id, created_at FROM shop.orders_by_id WHERE order_id = ?",
                (order_id,),
            )
            .await
            .map_err(|error| Self::db_error("Không thể đọc đơn cần cập nhật", error))?
            .into_rows_result()
            .map_err(|error| Self::db_error("Dữ liệu đơn không hợp lệ", error))?
            .maybe_first_row::<(Uuid, DateTime<Utc>)>()
            .map_err(|error| Self::db_error("Không thể giải mã đơn cần cập nhật", error))?
            .ok_or_else(|| "Không tìm thấy đơn hàng.".to_string())?;
        let now = Utc::now();
        session
            .query_unpaged(
                "UPDATE shop.orders_by_id SET status = ?, updated_at = ? WHERE order_id = ?",
                (input.status.as_str(), now, order_id),
            )
            .await
            .map_err(|error| Self::db_error("Không thể cập nhật đơn chính", error))?;
        session.query_unpaged("UPDATE shop.orders_by_user SET status = ? WHERE user_id = ? AND created_at = ? AND order_id = ?", (input.status.as_str(), identity.0, identity.1, order_id)).await
            .map_err(|error| Self::db_error("Không thể cập nhật lịch sử người dùng", error))?;
        session.query_unpaged("UPDATE shop.orders_by_day SET status = ? WHERE order_date = ? AND created_at = ? AND order_id = ?", (input.status.as_str(), identity.1.date_naive(), identity.1, order_id)).await
            .map_err(|error| Self::db_error("Không thể cập nhật đơn theo ngày", error))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn cassandra_purchase_flow_smoke_test() {
        let repository = CassandraShopRepository::from_env();
        let storefront = repository
            .bootstrap_demo()
            .await
            .expect("demo catalog should be written to Cassandra");

        assert_eq!(storefront.products.len(), 3);
        assert!(
            storefront
                .products
                .iter()
                .all(|product| !product.variants.is_empty())
        );

        let service =
            crate::application::ShopService::new(Arc::new(CassandraShopRepository::from_env()));
        let customer_session = service
            .login(LoginInput {
                email: "customer@phonestore.local".into(),
                password: "Customer@123".into(),
            })
            .await
            .expect("customer should log in with the seeded password");
        assert_eq!(customer_session.user.role, "customer");
        assert!(
            service
                .admin_dashboard(&customer_session.token)
                .await
                .is_err(),
            "customer must not access the admin dashboard"
        );
        service
            .logout(&customer_session.token)
            .await
            .expect("logout should revoke the session");
        assert!(service.cart(&customer_session.token).await.is_err());

        let admin_session = service
            .login(LoginInput {
                email: "admin@phonestore.local".into(),
                password: "Admin@123".into(),
            })
            .await
            .expect("admin should log in with the seeded password");
        assert_eq!(admin_session.user.role, "admin");
        service
            .admin_dashboard(&admin_session.token)
            .await
            .expect("admin should access the dashboard");

        let variant_id = storefront.products[0].variants[0].id.clone();
        let cart = repository
            .add_to_cart(AddCartItemInput {
                user_id: DEMO_USER_ID.into(),
                variant_id: variant_id.clone(),
                quantity: 1,
            })
            .await
            .expect("a catalog variant should be added to the cart");

        assert!(cart.items.iter().any(|item| item.variant_id == variant_id));

        let checkout = repository
            .checkout(CheckoutInput {
                user_id: DEMO_USER_ID.into(),
                shipping_name: "Khách hàng Smoke Test".into(),
                shipping_phone: "0901234567".into(),
                shipping_email: "smoke@phonestore.local".into(),
                shipping_address: "123 Đường kiểm thử, TP. Hồ Chí Minh".into(),
                shipping_note: "Đơn xác minh tích hợp".into(),
                idempotency_key: "cassandra-purchase-flow-smoke-v1".into(),
            })
            .await
            .expect("the cart should create an idempotent order");

        let detail = repository
            .order_detail(&checkout.order_id)
            .await
            .expect("the order detail should be readable");
        assert!(!detail.items.is_empty());

        repository
            .update_order_status(UpdateOrderStatusInput {
                order_id: checkout.order_id.clone(),
                status: "confirmed".into(),
            })
            .await
            .expect("the denormalized order status should be updated");

        let orders = repository
            .orders(DEMO_USER_ID)
            .await
            .expect("the user order history should be readable");
        assert!(
            orders
                .iter()
                .any(|order| order.order_id == checkout.order_id)
        );

        // A repeated smoke run returns the existing idempotent order before clearing the new cart.
        repository
            .update_cart_item(UpdateCartItemInput {
                user_id: DEMO_USER_ID.into(),
                variant_id,
                quantity: 0,
            })
            .await
            .expect("the smoke-test cart should be empty after verification");

        let dashboard = repository
            .admin_dashboard()
            .await
            .expect("the inventory dashboard should read Cassandra");
        assert_eq!(dashboard.inventory.len(), 6);

        let counter_product_id = Uuid::new_v4();
        let counter_date = Utc::now().date_naive();
        repository
            .session()
            .await
            .expect("Cassandra should be connected")
            .query_unpaged(
                "UPDATE shop.product_sales_by_day SET quantity_sold = quantity_sold + ? WHERE product_id = ? AND sales_date = ?",
                (Counter(1), counter_product_id, counter_date),
            )
            .await
            .expect("the Scylla Counter type should serialize");
        let counter = repository
            .session()
            .await
            .expect("Cassandra should be connected")
            .query_unpaged(
                "SELECT quantity_sold FROM shop.product_sales_by_day WHERE product_id = ? AND sales_date = ?",
                (counter_product_id, counter_date),
            )
            .await
            .expect("the counter should be readable")
            .into_rows_result()
            .expect("counter rows should be valid")
            .first_row::<(Counter,)>()
            .expect("the counter row should exist");
        assert_eq!(counter.0.0, 1);
        repository
            .session()
            .await
            .expect("Cassandra should be connected")
            .query_unpaged(
                "DELETE FROM shop.product_sales_by_day WHERE product_id = ?",
                (counter_product_id,),
            )
            .await
            .expect("the temporary counter should be removed");
    }
}
