"use client";

import { useMemo, useState } from "react";

import type { AppView } from "@/domain/shop";
import { TauriShopGateway } from "@/infrastructure/tauri/tauri-shop-gateway";

import { AdminView } from "./components/admin-view";
import { AppShell } from "./components/app-shell";
import { CartView } from "./components/cart-view";
import { CheckoutModal } from "./components/checkout-modal";
import { OrderDetailModal } from "./components/order-detail-modal";
import { LoginView } from "./components/login-view";
import { OrdersView } from "./components/orders-view";
import { ProductCard } from "./components/product-card";
import { ProductCatalogView } from "./components/product-catalog-view";
import { useShop } from "./hooks/use-shop";

export function ShopApplication() {
  const gateway = useMemo(() => new TauriShopGateway(), []);
  const shop = useShop(gateway);
  const [view, setView] = useState<AppView>("store");
  const [checkoutOpen, setCheckoutOpen] = useState(false);
  const [selectedSalesProduct, setSelectedSalesProduct] = useState("");

  const cartCount = shop.cart.items.reduce((sum, item) => sum + item.quantity, 0);
  const newestProducts = [...(shop.storefront?.products ?? [])]
    .sort((left, right) => Date.parse(right.createdAt) - Date.parse(left.createdAt))
    .slice(0, 3);

  if (shop.loading) {
    return (
      <div className="loading-screen">
        <span className="brand__mark">P</span>
        <div>
          <strong>PHONESTORE</strong>
          <p>Đang kết nối Cassandra...</p>
        </div>
      </div>
    );
  }

  if (!shop.session) {
    return <LoginView busy={shop.busy} error={shop.error} onLogin={shop.actions.login} />;
  }

  return (
    <AppShell
      view={view}
      cartCount={cartCount}
      user={shop.session.user}
      onNavigate={setView}
      onLogout={() => {
        void shop.actions.logout();
        setView("store");
      }}
    >
      {shop.error && (
        <div aria-live="assertive" className="alert alert--error" role="alert">
          <span>{shop.error}</span>
          <button onClick={shop.actions.clearMessage} type="button">
            ×
          </button>
        </div>
      )}
      {shop.notice && (
        <div aria-live="polite" className="alert alert--success" role="status">
          <span>{shop.notice}</span>
          <button onClick={shop.actions.clearMessage} type="button">
            ×
          </button>
        </div>
      )}

      {view === "store" && (
        <>
          <section className="hero">
            <div className="hero__copy">
              <p className="eyebrow">Công nghệ trong tầm tay</p>
              <h1>
                Chọn đúng điện thoại.
                <br />
                <em>Mua thật dễ dàng.</em>
              </h1>
              <p>Danh mục được đọc trực tiếp từ Cassandra qua backend Rust an toàn và nhanh gọn.</p>
              <button
                className="button button--accent"
                onClick={() =>
                  document.getElementById("products")?.scrollIntoView({ behavior: "smooth" })
                }
                type="button"
              >
                Khám phá ngay
              </button>
            </div>
            <div className="hero__visual" aria-hidden="true">
              <div className="hero-phone hero-phone--back" />
              <div className="hero-phone hero-phone--front">
                <span>16</span>
                <small>PRO</small>
              </div>
              <div className="hero-orbit">NEW</div>
            </div>
          </section>
          <section className="benefit-strip">
            <div>
              <strong>Giao nhanh</strong>
              <span>Nội thành trong ngày</span>
            </div>
            <div>
              <strong>Chính hãng</strong>
              <span>Thông tin SKU rõ ràng</span>
            </div>
            <div>
              <strong>Bảo mật</strong>
              <span>Xử lý bởi Rust backend</span>
            </div>
            <div>
              <strong>Dễ theo dõi</strong>
              <span>Lịch sử đơn tức thời</span>
            </div>
          </section>
          <section id="products" className="products-section">
            <div className="section-heading">
              <div>
                <p className="eyebrow">Sản phẩm nổi bật</p>
                <h2>Điện thoại dành cho bạn</h2>
              </div>
              <span className="section-heading__count">
                {shop.storefront?.products.length ?? 0} mẫu
              </span>
            </div>
            <div className="product-grid">
              {newestProducts.map((product) => (
                <ProductCard
                  disabled={shop.busy}
                  key={product.id}
                  product={product}
                  onAdd={shop.actions.addToCart}
                />
              ))}
            </div>
            <div className="products-section__more">
              <button
                className="button button--outline"
                onClick={() => setView("products")}
                type="button"
              >
                Xem tất cả sản phẩm →
              </button>
            </div>
          </section>
        </>
      )}
      {view === "products" && (
        <ProductCatalogView
          busy={shop.busy}
          onAdd={shop.actions.addToCart}
          onBack={() => setView("store")}
          products={shop.storefront?.products ?? []}
        />
      )}
      {view === "cart" && (
        <CartView
          busy={shop.busy}
          cart={shop.cart}
          onCheckout={() => setCheckoutOpen(true)}
          onContinue={() => setView("store")}
          onQuantity={shop.actions.updateCartItem}
        />
      )}
      {view === "orders" && (
        <OrdersView busy={shop.busy} orders={shop.orders} onOpen={shop.actions.openOrder} />
      )}
      {view === "admin" && (
        <AdminView
          admin={shop.admin}
          busy={shop.busy}
          onProduct={async (productId) => {
            setSelectedSalesProduct(productId);
            if (productId) await shop.actions.loadProductSales(productId);
          }}
          onStatus={shop.actions.updateOrderStatus}
          productSales={shop.productSales}
          products={shop.storefront?.products ?? []}
          selectedProductId={selectedSalesProduct}
        />
      )}

      {checkoutOpen && (
        <CheckoutModal
          busy={shop.busy}
          onClose={() => setCheckoutOpen(false)}
          onSubmit={async (form) => {
            await shop.actions.checkout(form);
            setCheckoutOpen(false);
            setView("orders");
          }}
        />
      )}
      {shop.orderDetail && (
        <OrderDetailModal detail={shop.orderDetail} onClose={shop.actions.closeOrder} />
      )}
    </AppShell>
  );
}
