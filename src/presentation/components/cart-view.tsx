"use client";

import type { Cart } from "@/domain/shop";
import { formatMoney } from "@/shared/format";

import { PhoneArt } from "./phone-art";

interface CartViewProps {
  cart: Cart;
  busy: boolean;
  onCheckout: () => void;
  onContinue: () => void;
  onQuantity: (variantId: string, quantity: number) => Promise<void>;
}

export function CartView({ cart, busy, onCheckout, onContinue, onQuantity }: CartViewProps) {
  if (cart.items.length === 0) {
    return (
      <section className="empty-state panel">
        <span className="empty-state__icon">0</span>
        <p className="eyebrow">Giỏ hàng</p>
        <h2>Chưa có sản phẩm nào</h2>
        <p>Khám phá các mẫu điện thoại và chọn phiên bản phù hợp với bạn.</p>
        <button className="button button--accent" onClick={onContinue} type="button">
          Xem sản phẩm
        </button>
      </section>
    );
  }

  return (
    <section className="section-grid section-grid--cart">
      <div>
        <div className="section-heading">
          <div>
            <p className="eyebrow">Đơn hàng của bạn</p>
            <h2>Giỏ hàng ({cart.items.length})</h2>
          </div>
          <button className="text-button" onClick={onContinue} type="button">
            Tiếp tục mua sắm
          </button>
        </div>
        <div className="cart-list">
          {cart.items.map((item, index) => (
            <article className="cart-item" key={item.variantId}>
              <PhoneArt accent={["#ff5c35", "#1967d2", "#1f8a70"][index % 3]} compact />
              <div className="cart-item__info">
                <h3>{item.productName}</h3>
                <p>
                  {item.colorName} · {item.storageGb} GB
                </p>
                <small>{item.sku}</small>
              </div>
              <div className="quantity-control" aria-label={`Số lượng ${item.productName}`}>
                <button
                  aria-label="Giảm số lượng"
                  disabled={busy}
                  onClick={() => void onQuantity(item.variantId, item.quantity - 1)}
                  type="button"
                >
                  −
                </button>
                <span>{item.quantity}</span>
                <button
                  aria-label="Tăng số lượng"
                  disabled={busy || item.quantity >= 10}
                  onClick={() => void onQuantity(item.variantId, item.quantity + 1)}
                  type="button"
                >
                  +
                </button>
              </div>
              <strong>
                {formatMoney(String(Number(item.unitPrice) * item.quantity), item.currency)}
              </strong>
              <button
                className="remove-button"
                disabled={busy}
                onClick={() => void onQuantity(item.variantId, 0)}
                type="button"
              >
                Xóa
              </button>
            </article>
          ))}
        </div>
      </div>
      <aside className="order-summary panel">
        <p className="eyebrow">Tạm tính</p>
        <div className="summary-row">
          <span>Sản phẩm</span>
          <span>{formatMoney(cart.totalAmount, cart.currency)}</span>
        </div>
        <div className="summary-row">
          <span>Phí giao hàng</span>
          <span>{Number(cart.totalAmount) >= 20_000_000 ? "Miễn phí" : "30.000 ₫"}</span>
        </div>
        <div className="summary-row summary-row--total">
          <span>Tổng dự kiến</span>
          <strong>
            {formatMoney(
              String(
                Number(cart.totalAmount) + (Number(cart.totalAmount) >= 20_000_000 ? 0 : 30_000),
              ),
              cart.currency,
            )}
          </strong>
        </div>
        <button
          className="button button--accent button--full"
          disabled={busy}
          onClick={onCheckout}
          type="button"
        >
          Tiến hành đặt hàng
        </button>
        <p className="summary-note">Thanh toán COD · Kiểm tra hàng khi nhận</p>
      </aside>
    </section>
  );
}
