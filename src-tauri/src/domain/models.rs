use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryView {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VariantView {
    pub id: String,
    pub sku: String,
    pub color_name: String,
    pub storage_gb: i32,
    pub ram_gb: i32,
    pub price: String,
    pub original_price: String,
    pub currency: String,
    pub image_url: String,
    pub available_quantity: i32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductView {
    pub id: String,
    pub brand_id: String,
    pub category_id: String,
    pub brand_name: String,
    pub category_name: String,
    pub name: String,
    pub description: String,
    pub thumbnail_url: String,
    pub created_at: String,
    pub variants: Vec<VariantView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Storefront {
    pub categories: Vec<CategoryView>,
    pub products: Vec<ProductView>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginInput {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthenticatedUser {
    pub id: String,
    pub full_name: String,
    pub email: String,
    pub role: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthSession {
    pub token: String,
    pub user: AuthenticatedUser,
}

#[derive(Debug, Clone)]
pub struct UserCredentials {
    pub user: AuthenticatedUser,
    pub password_hash: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CartItemView {
    pub variant_id: String,
    pub product_id: String,
    pub product_name: String,
    pub sku: String,
    pub color_name: String,
    pub storage_gb: i32,
    pub unit_price: String,
    pub currency: String,
    pub quantity: i32,
    pub image_url: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CartView {
    pub items: Vec<CartItemView>,
    pub total_amount: String,
    pub currency: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddCartItemInput {
    pub user_id: String,
    pub variant_id: String,
    pub quantity: i32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCartItemInput {
    pub user_id: String,
    pub variant_id: String,
    pub quantity: i32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckoutInput {
    pub user_id: String,
    pub shipping_name: String,
    pub shipping_phone: String,
    pub shipping_email: String,
    pub shipping_address: String,
    pub shipping_note: String,
    pub idempotency_key: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckoutResult {
    pub order_id: String,
    pub total_amount: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderSummary {
    pub order_id: String,
    pub created_at: String,
    pub total_amount: String,
    pub currency: String,
    pub status: String,
    pub payment_status: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderItemView {
    pub product_name: String,
    pub sku: String,
    pub color_name: String,
    pub storage_gb: i32,
    pub ram_gb: i32,
    pub unit_price: String,
    pub currency: String,
    pub quantity: i32,
    pub line_total: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderDetail {
    pub order: OrderSummary,
    pub shipping_name: String,
    pub shipping_phone: String,
    pub shipping_email: String,
    pub shipping_address: String,
    pub shipping_note: String,
    pub items: Vec<OrderItemView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InventorySummary {
    pub variant_id: String,
    pub sku: String,
    pub product_name: String,
    pub available_quantity: i32,
    pub reserved_quantity: i32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminDashboard {
    pub date: String,
    pub revenue: String,
    pub order_count: i64,
    pub orders: Vec<OrderSummary>,
    pub inventory: Vec<InventorySummary>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductSalesDay {
    pub date: String,
    pub product_name: String,
    pub quantity_sold: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateOrderStatusInput {
    pub order_id: String,
    pub status: String,
}
