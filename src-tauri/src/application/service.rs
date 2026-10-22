use std::{collections::HashMap, sync::Arc};

use argon2::{Argon2, PasswordHash, PasswordVerifier};
use chrono::{Duration, Utc};
use tokio::sync::RwLock;
use uuid::Uuid;

use super::ShopRepository;
use crate::domain::*;

#[derive(Clone)]
pub struct ShopService {
    repository: Arc<dyn ShopRepository>,
    sessions: Arc<RwLock<HashMap<String, SessionEntry>>>,
}

#[derive(Clone)]
struct SessionEntry {
    user: AuthenticatedUser,
    expires_at: chrono::DateTime<Utc>,
}

impl ShopService {
    pub fn new(repository: Arc<dyn ShopRepository>) -> Self {
        Self {
            repository,
            sessions: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn login(&self, input: LoginInput) -> Result<AuthSession, String> {
        let email = input.email.trim().to_lowercase();
        if email.is_empty() || input.password.is_empty() {
            return Err("Vui lòng nhập email và mật khẩu.".into());
        }
        let Some(credentials) = self.repository.user_credentials(&email).await? else {
            return Err("Email hoặc mật khẩu không đúng.".into());
        };
        let hash = PasswordHash::new(&credentials.password_hash)
            .map_err(|_| "Tài khoản chưa có mật khẩu hợp lệ.".to_string())?;
        Argon2::default()
            .verify_password(input.password.as_bytes(), &hash)
            .map_err(|_| "Email hoặc mật khẩu không đúng.".to_string())?;

        let token = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
        self.sessions.write().await.insert(
            token.clone(),
            SessionEntry {
                user: credentials.user.clone(),
                expires_at: Utc::now() + Duration::hours(12),
            },
        );
        Ok(AuthSession {
            token,
            user: credentials.user,
        })
    }

    pub async fn restore_session(&self, token: &str) -> Result<AuthenticatedUser, String> {
        self.require_user(token).await
    }

    pub async fn logout(&self, token: &str) -> Result<(), String> {
        self.sessions.write().await.remove(token);
        Ok(())
    }

    async fn require_user(&self, token: &str) -> Result<AuthenticatedUser, String> {
        let entry = self.sessions.read().await.get(token).cloned();
        match entry {
            Some(entry) if entry.expires_at > Utc::now() => Ok(entry.user),
            Some(_) => {
                self.sessions.write().await.remove(token);
                Err("Phiên đăng nhập đã hết hạn. Vui lòng đăng nhập lại.".into())
            }
            None => Err("Bạn cần đăng nhập để thực hiện thao tác này.".into()),
        }
    }

    async fn require_admin(&self, token: &str) -> Result<(), String> {
        if self.require_user(token).await?.role != "admin" {
            return Err("Bạn không có quyền quản trị.".into());
        }
        Ok(())
    }

    pub async fn bootstrap_demo(&self) -> Result<Storefront, String> {
        self.repository.bootstrap_demo().await
    }
    pub async fn storefront(&self) -> Result<Storefront, String> {
        self.repository.storefront().await
    }

    pub async fn cart(&self, token: &str) -> Result<CartView, String> {
        let user = self.require_user(token).await?;
        self.repository.cart(&user.id).await
    }

    pub async fn add_to_cart(
        &self,
        token: &str,
        mut input: AddCartItemInput,
    ) -> Result<CartView, String> {
        input.user_id = self.require_user(token).await?.id;
        require_id(&input.variant_id, "phiên bản")?;
        if input.quantity < 1 || input.quantity > 10 {
            return Err("Số lượng phải từ 1 đến 10.".into());
        }
        self.repository.add_to_cart(input).await
    }

    pub async fn update_cart_item(
        &self,
        token: &str,
        mut input: UpdateCartItemInput,
    ) -> Result<CartView, String> {
        input.user_id = self.require_user(token).await?.id;
        require_id(&input.variant_id, "phiên bản")?;
        if !(0..=10).contains(&input.quantity) {
            return Err("Số lượng phải từ 0 đến 10.".into());
        }
        self.repository.update_cart_item(input).await
    }

    pub async fn checkout(
        &self,
        token: &str,
        mut input: CheckoutInput,
    ) -> Result<CheckoutResult, String> {
        input.user_id = self.require_user(token).await?.id;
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

    pub async fn orders(&self, token: &str) -> Result<Vec<OrderSummary>, String> {
        let user = self.require_user(token).await?;
        self.repository.orders(&user.id).await
    }

    pub async fn order_detail(&self, token: &str, order_id: &str) -> Result<OrderDetail, String> {
        require_id(order_id, "đơn hàng")?;
        let user = self.require_user(token).await?;
        if user.role != "admin" && self.repository.order_owner(order_id).await? != user.id {
            return Err("Bạn không có quyền xem đơn hàng này.".into());
        }
        self.repository.order_detail(order_id).await
    }

    pub async fn admin_dashboard(&self, token: &str) -> Result<AdminDashboard, String> {
        self.require_admin(token).await?;
        self.repository.admin_dashboard().await
    }

    pub async fn product_sales_by_day(
        &self,
        token: &str,
        product_id: &str,
    ) -> Result<Vec<ProductSalesDay>, String> {
        self.require_admin(token).await?;
        require_id(product_id, "sản phẩm")?;
        self.repository.product_sales_by_day(product_id).await
    }

    pub async fn update_order_status(
        &self,
        token: &str,
        input: UpdateOrderStatusInput,
    ) -> Result<(), String> {
        self.require_admin(token).await?;
        const ALLOWED: [&str; 5] = ["pending", "confirmed", "shipping", "completed", "cancelled"];
        if !ALLOWED.contains(&input.status.as_str()) {
            return Err("Trạng thái đơn hàng không được hỗ trợ.".into());
        }
        self.repository.update_order_status(input).await
    }
}

fn require_id(value: &str, label: &str) -> Result<(), String> {
    Uuid::parse_str(value)
        .map(|_| ())
        .map_err(|_| format!("Mã {label} không hợp lệ."))
}
