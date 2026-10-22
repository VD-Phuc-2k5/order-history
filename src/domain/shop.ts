export interface Category {
  id: string;
  name: string;
}

export interface ProductVariant {
  id: string;
  sku: string;
  colorName: string;
  storageGb: number;
  ramGb: number;
  price: string;
  originalPrice: string;
  currency: string;
  imageUrl: string;
  availableQuantity: number;
}

export interface Product {
  id: string;
  brandId: string;
  categoryId: string;
  brandName: string;
  categoryName: string;
  name: string;
  description: string;
  thumbnailUrl: string;
  createdAt: string;
  variants: ProductVariant[];
}

export interface Storefront {
  categories: Category[];
  products: Product[];
}

export type UserRole = "customer" | "admin";

export interface AuthenticatedUser {
  id: string;
  fullName: string;
  email: string;
  role: UserRole;
}

export interface AuthSession {
  token: string;
  user: AuthenticatedUser;
}

export interface CartItem {
  variantId: string;
  productId: string;
  productName: string;
  sku: string;
  colorName: string;
  storageGb: number;
  unitPrice: string;
  currency: string;
  quantity: number;
  imageUrl: string;
}

export interface Cart {
  items: CartItem[];
  totalAmount: string;
  currency: string;
}

export interface OrderSummary {
  orderId: string;
  createdAt: string;
  totalAmount: string;
  currency: string;
  status: string;
  paymentStatus: string;
}

export interface OrderItem {
  productName: string;
  sku: string;
  colorName: string;
  storageGb: number;
  ramGb: number;
  unitPrice: string;
  currency: string;
  quantity: number;
  lineTotal: string;
}

export interface OrderDetail {
  order: OrderSummary;
  shippingName: string;
  shippingPhone: string;
  shippingEmail: string;
  shippingAddress: string;
  shippingNote: string;
  items: OrderItem[];
}

export interface InventorySummary {
  variantId: string;
  sku: string;
  productName: string;
  availableQuantity: number;
  reservedQuantity: number;
}

export interface AdminDashboard {
  date: string;
  revenue: string;
  orderCount: number;
  orders: OrderSummary[];
  inventory: InventorySummary[];
}

export interface ProductSalesDay {
  date: string;
  productName: string;
  quantitySold: number;
}

export interface CheckoutForm {
  shippingName: string;
  shippingPhone: string;
  shippingEmail: string;
  shippingAddress: string;
  shippingNote: string;
}

export type AppView = "store" | "products" | "cart" | "orders" | "admin";
