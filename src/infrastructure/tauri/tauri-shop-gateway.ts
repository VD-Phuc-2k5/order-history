import { invoke } from "@tauri-apps/api/core";

import type { ShopGateway } from "@/application/ports/shop-gateway";
import type {
  AdminDashboard,
  AuthSession,
  AuthenticatedUser,
  Cart,
  CheckoutForm,
  OrderDetail,
  OrderSummary,
  ProductSalesDay,
  Storefront,
} from "@/domain/shop";

interface CheckoutResult {
  orderId: string;
}

export class TauriShopGateway implements ShopGateway {
  login(email: string, password: string): Promise<AuthSession> {
    return invoke("login", { input: { email, password } });
  }

  restoreSession(token: string): Promise<AuthenticatedUser> {
    return invoke("restore_session", { sessionToken: token });
  }

  logout(token: string): Promise<void> {
    return invoke("logout", { sessionToken: token });
  }
  bootstrapDemo(): Promise<Storefront> {
    return invoke("bootstrap_demo");
  }

  getStorefront(): Promise<Storefront> {
    return invoke("get_storefront");
  }

  getCart(token: string): Promise<Cart> {
    return invoke("get_cart", { sessionToken: token });
  }

  addToCart(token: string, variantId: string, quantity: number): Promise<Cart> {
    return invoke("add_to_cart", {
      sessionToken: token,
      input: { userId: "", variantId, quantity },
    });
  }

  updateCartItem(token: string, variantId: string, quantity: number): Promise<Cart> {
    return invoke("update_cart_item", {
      sessionToken: token,
      input: { userId: "", variantId, quantity },
    });
  }

  async checkout(token: string, form: CheckoutForm, idempotencyKey: string): Promise<string> {
    const result = await invoke<CheckoutResult>("checkout", {
      sessionToken: token,
      input: { userId: "", ...form, idempotencyKey },
    });
    return result.orderId;
  }

  getOrders(token: string): Promise<OrderSummary[]> {
    return invoke("get_orders", { sessionToken: token });
  }

  getOrderDetail(token: string, orderId: string): Promise<OrderDetail> {
    return invoke("get_order_detail", { sessionToken: token, orderId });
  }

  getAdminDashboard(token: string): Promise<AdminDashboard> {
    return invoke("get_admin_dashboard", { sessionToken: token });
  }

  getProductSalesByDay(token: string, productId: string): Promise<ProductSalesDay[]> {
    return invoke("get_product_sales_by_day", { sessionToken: token, productId });
  }

  updateOrderStatus(token: string, orderId: string, status: string): Promise<void> {
    return invoke("update_order_status", { sessionToken: token, input: { orderId, status } });
  }
}
