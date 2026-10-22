use crate::{application::ShopService, domain::*};
use tauri::State;

#[tauri::command]
pub async fn login(
    input: LoginInput,
    service: State<'_, ShopService>,
) -> Result<AuthSession, String> {
    service.login(input).await
}
#[tauri::command]
pub async fn restore_session(
    session_token: String,
    service: State<'_, ShopService>,
) -> Result<AuthenticatedUser, String> {
    service.restore_session(&session_token).await
}
#[tauri::command]
pub async fn logout(session_token: String, service: State<'_, ShopService>) -> Result<(), String> {
    service.logout(&session_token).await
}
#[tauri::command]
pub async fn bootstrap_demo(service: State<'_, ShopService>) -> Result<Storefront, String> {
    service.bootstrap_demo().await
}
#[tauri::command]
pub async fn get_storefront(service: State<'_, ShopService>) -> Result<Storefront, String> {
    service.storefront().await
}
#[tauri::command]
pub async fn get_cart(
    session_token: String,
    service: State<'_, ShopService>,
) -> Result<CartView, String> {
    service.cart(&session_token).await
}
#[tauri::command]
pub async fn add_to_cart(
    session_token: String,
    input: AddCartItemInput,
    service: State<'_, ShopService>,
) -> Result<CartView, String> {
    service.add_to_cart(&session_token, input).await
}
#[tauri::command]
pub async fn update_cart_item(
    session_token: String,
    input: UpdateCartItemInput,
    service: State<'_, ShopService>,
) -> Result<CartView, String> {
    service.update_cart_item(&session_token, input).await
}
#[tauri::command]
pub async fn checkout(
    session_token: String,
    input: CheckoutInput,
    service: State<'_, ShopService>,
) -> Result<CheckoutResult, String> {
    service.checkout(&session_token, input).await
}
#[tauri::command]
pub async fn get_orders(
    session_token: String,
    service: State<'_, ShopService>,
) -> Result<Vec<OrderSummary>, String> {
    service.orders(&session_token).await
}
#[tauri::command]
pub async fn get_order_detail(
    session_token: String,
    order_id: String,
    service: State<'_, ShopService>,
) -> Result<OrderDetail, String> {
    service.order_detail(&session_token, &order_id).await
}
#[tauri::command]
pub async fn get_admin_dashboard(
    session_token: String,
    service: State<'_, ShopService>,
) -> Result<AdminDashboard, String> {
    service.admin_dashboard(&session_token).await
}
#[tauri::command]
pub async fn get_product_sales_by_day(
    session_token: String,
    product_id: String,
    service: State<'_, ShopService>,
) -> Result<Vec<ProductSalesDay>, String> {
    service
        .product_sales_by_day(&session_token, &product_id)
        .await
}
#[tauri::command]
pub async fn update_order_status(
    session_token: String,
    input: UpdateOrderStatusInput,
    service: State<'_, ShopService>,
) -> Result<(), String> {
    service.update_order_status(&session_token, input).await
}
