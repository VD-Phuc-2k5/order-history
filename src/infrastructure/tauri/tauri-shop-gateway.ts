import { invoke } from "@tauri-apps/api/core";

import type { ShopGateway } from "@/application/ports/shop-gateway";
import type {
  AdminDashboard,
  Cart,
  CheckoutForm,
  OrderDetail,
  OrderSummary,
  Storefront,
} from "@/domain/shop";

interface CheckoutResult {
  orderId: string;
}

export class TauriShopGateway implements ShopGateway {
  bootstrapDemo(): Promise<Storefront> {
    return invoke("bootstrap_demo");
  }

  getStorefront(): Promise<Storefront> {
    return invoke("get_storefront");
  }

  getCart(userId: string): Promise<Cart> {
    return invoke("get_cart", { userId });
  }

  addToCart(userId: string, variantId: string, quantity: number): Promise<Cart> {
    return invoke("add_to_cart", { input: { userId, variantId, quantity } });
  }

  updateCartItem(userId: string, variantId: string, quantity: number): Promise<Cart> {
    return invoke("update_cart_item", { input: { userId, variantId, quantity } });
  }

  async checkout(userId: string, form: CheckoutForm, idempotencyKey: string): Promise<string> {
    const result = await invoke<CheckoutResult>("checkout", {
      input: { userId, ...form, idempotencyKey },
    });
    return result.orderId;
  }

  getOrders(userId: string): Promise<OrderSummary[]> {
    return invoke("get_orders", { userId });
  }

  getOrderDetail(orderId: string): Promise<OrderDetail> {
    return invoke("get_order_detail", { orderId });
  }

  getAdminDashboard(): Promise<AdminDashboard> {
    return invoke("get_admin_dashboard");
  }

  updateOrderStatus(orderId: string, status: string): Promise<void> {
    return invoke("update_order_status", { input: { orderId, status } });
  }
}
