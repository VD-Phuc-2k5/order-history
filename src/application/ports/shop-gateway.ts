import type {
  AdminDashboard,
  Cart,
  CheckoutForm,
  OrderDetail,
  OrderSummary,
  Storefront,
} from "@/domain/shop";

export interface ShopGateway {
  bootstrapDemo(): Promise<Storefront>;
  getStorefront(): Promise<Storefront>;
  getCart(userId: string): Promise<Cart>;
  addToCart(userId: string, variantId: string, quantity: number): Promise<Cart>;
  updateCartItem(userId: string, variantId: string, quantity: number): Promise<Cart>;
  checkout(userId: string, form: CheckoutForm, idempotencyKey: string): Promise<string>;
  getOrders(userId: string): Promise<OrderSummary[]>;
  getOrderDetail(orderId: string): Promise<OrderDetail>;
  getAdminDashboard(): Promise<AdminDashboard>;
  updateOrderStatus(orderId: string, status: string): Promise<void>;
}
