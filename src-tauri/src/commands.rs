use tauri::State;

use crate::{application::ShopService, domain::*};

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
    user_id: String,
    service: State<'_, ShopService>,
) -> Result<CartView, String> {
    service.cart(&user_id).await
}

#[tauri::command]
pub async fn add_to_cart(
    input: AddCartItemInput,
    service: State<'_, ShopService>,
) -> Result<CartView, String> {
    service.add_to_cart(input).await
}

#[tauri::command]
pub async fn update_cart_item(
    input: UpdateCartItemInput,
    service: State<'_, ShopService>,
) -> Result<CartView, String> {
    service.update_cart_item(input).await
}

#[tauri::command]
pub async fn checkout(
    input: CheckoutInput,
    service: State<'_, ShopService>,
) -> Result<CheckoutResult, String> {
    service.checkout(input).await
}

#[tauri::command]
pub async fn get_orders(
    user_id: String,
    service: State<'_, ShopService>,
) -> Result<Vec<OrderSummary>, String> {
    service.orders(&user_id).await
}

#[tauri::command]
pub async fn get_order_detail(
    order_id: String,
    service: State<'_, ShopService>,
) -> Result<OrderDetail, String> {
    service.order_detail(&order_id).await
}

#[tauri::command]
pub async fn get_admin_dashboard(
    service: State<'_, ShopService>,
) -> Result<AdminDashboard, String> {
    service.admin_dashboard().await
}

#[tauri::command]
pub async fn update_order_status(
    input: UpdateOrderStatusInput,
    service: State<'_, ShopService>,
) -> Result<(), String> {
    service.update_order_status(input).await
}
