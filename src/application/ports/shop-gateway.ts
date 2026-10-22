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

export interface ShopGateway {
  login(email: string, password: string): Promise<AuthSession>;
  restoreSession(token: string): Promise<AuthenticatedUser>;
  logout(token: string): Promise<void>;
  bootstrapDemo(): Promise<Storefront>;
  getStorefront(): Promise<Storefront>;
  getCart(token: string): Promise<Cart>;
  addToCart(token: string, variantId: string, quantity: number): Promise<Cart>;
  updateCartItem(token: string, variantId: string, quantity: number): Promise<Cart>;
  checkout(token: string, form: CheckoutForm, idempotencyKey: string): Promise<string>;
  getOrders(token: string): Promise<OrderSummary[]>;
  getOrderDetail(token: string, orderId: string): Promise<OrderDetail>;
  getAdminDashboard(token: string): Promise<AdminDashboard>;
  getProductSalesByDay(token: string, productId: string): Promise<ProductSalesDay[]>;
  updateOrderStatus(token: string, orderId: string, status: string): Promise<void>;
}
