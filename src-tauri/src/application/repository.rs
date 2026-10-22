use async_trait::async_trait;

use crate::domain::*;

#[async_trait]
pub trait ShopRepository: Send + Sync {
    async fn bootstrap_demo(&self) -> Result<Storefront, String>;
    async fn storefront(&self) -> Result<Storefront, String>;
    async fn user_credentials(&self, email: &str) -> Result<Option<UserCredentials>, String>;
    async fn order_owner(&self, order_id: &str) -> Result<String, String>;
    async fn cart(&self, user_id: &str) -> Result<CartView, String>;
    async fn add_to_cart(&self, input: AddCartItemInput) -> Result<CartView, String>;
    async fn update_cart_item(&self, input: UpdateCartItemInput) -> Result<CartView, String>;
    async fn checkout(&self, input: CheckoutInput) -> Result<CheckoutResult, String>;
    async fn orders(&self, user_id: &str) -> Result<Vec<OrderSummary>, String>;
    async fn order_detail(&self, order_id: &str) -> Result<OrderDetail, String>;
    async fn admin_dashboard(&self) -> Result<AdminDashboard, String>;
    async fn product_sales_by_day(&self, product_id: &str) -> Result<Vec<ProductSalesDay>, String>;
    async fn update_order_status(&self, input: UpdateOrderStatusInput) -> Result<(), String>;
}
