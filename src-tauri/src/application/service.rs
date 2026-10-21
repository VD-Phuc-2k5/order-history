use std::sync::Arc;

use crate::domain::*;

use super::ShopRepository;

#[derive(Clone)]
pub struct ShopService {
    repository: Arc<dyn ShopRepository>,
}

impl ShopService {
    pub fn new(repository: Arc<dyn ShopRepository>) -> Self {
        Self { repository }
    }

    pub async fn bootstrap_demo(&self) -> Result<Storefront, String> {
        self.repository.bootstrap_demo().await
    }

    pub async fn storefront(&self) -> Result<Storefront, String> {
        self.repository.storefront().await
    }

    pub async fn cart(&self, user_id: &str) -> Result<CartView, String> {
        require_id(user_id, "người dùng")?;
        self.repository.cart(user_id).await
    }

    pub async fn add_to_cart(&self, input: AddCartItemInput) -> Result<CartView, String> {
        require_id(&input.user_id, "người dùng")?;
        require_id(&input.variant_id, "phiên bản")?;
        if input.quantity < 1 || input.quantity > 10 {
            return Err("Số lượng phải từ 1 đến 10.".into());
        }
        self.repository.add_to_cart(input).await
    }

    pub async fn update_cart_item(&self, input: UpdateCartItemInput) -> Result<CartView, String> {
        require_id(&input.user_id, "người dùng")?;
        require_id(&input.variant_id, "phiên bản")?;
        if !(0..=10).contains(&input.quantity) {
            return Err("Số lượng phải từ 0 đến 10.".into());
        }
        self.repository.update_cart_item(input).await
    }

    pub async fn checkout(&self, input: CheckoutInput) -> Result<CheckoutResult, String> {
        if input.shipping_name.trim().len() < 2 {
            return Err("Họ tên nhận hàng phải có ít nhất 2 ký tự.".into());
        }
        if input.shipping_phone.trim().len() < 9 {
            return Err("Số điện thoại nhận hàng chưa hợp lệ.".into());
        }
        if !input.shipping_email.contains('@') {
            return Err("Email nhận hàng chưa hợp lệ.".into());
        }
        if input.shipping_address.trim().len() < 8 {
            return Err("Địa chỉ nhận hàng phải có ít nhất 8 ký tự.".into());
        }
        if input.idempotency_key.trim().is_empty() {
            return Err("Thiếu mã chống tạo đơn trùng.".into());
        }
        self.repository.checkout(input).await
    }

    pub async fn orders(&self, user_id: &str) -> Result<Vec<OrderSummary>, String> {
        require_id(user_id, "người dùng")?;
        self.repository.orders(user_id).await
    }

    pub async fn order_detail(&self, order_id: &str) -> Result<OrderDetail, String> {
        require_id(order_id, "đơn hàng")?;
        self.repository.order_detail(order_id).await
    }

    pub async fn admin_dashboard(&self) -> Result<AdminDashboard, String> {
        self.repository.admin_dashboard().await
    }

    pub async fn update_order_status(&self, input: UpdateOrderStatusInput) -> Result<(), String> {
        const ALLOWED: [&str; 5] = ["pending", "confirmed", "shipping", "completed", "cancelled"];
        if !ALLOWED.contains(&input.status.as_str()) {
            return Err("Trạng thái đơn hàng không được hỗ trợ.".into());
        }
        self.repository.update_order_status(input).await
    }
}

fn require_id(value: &str, label: &str) -> Result<(), String> {
    uuid::Uuid::parse_str(value)
        .map(|_| ())
        .map_err(|_| format!("Mã {label} không hợp lệ."))
}
