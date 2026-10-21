"use client";

import { useState } from "react";

import type { CheckoutForm } from "@/domain/shop";

interface CheckoutModalProps {
  busy: boolean;
  onClose: () => void;
  onSubmit: (form: CheckoutForm) => Promise<void>;
}

const initialForm: CheckoutForm = {
  shippingName: "Khách hàng Demo",
  shippingPhone: "0901234567",
  shippingEmail: "demo@phonestore.local",
  shippingAddress: "123 Nguyễn Huệ, Quận 1, TP. Hồ Chí Minh",
  shippingNote: "",
};

export function CheckoutModal({ busy, onClose, onSubmit }: CheckoutModalProps) {
  const [form, setForm] = useState(initialForm);

  function update(field: keyof CheckoutForm, value: string) {
    setForm((current) => ({ ...current, [field]: value }));
  }

  return (
    <div
      className="modal-backdrop"
      role="presentation"
      onMouseDown={(event) => event.target === event.currentTarget && onClose()}
    >
      <section aria-labelledby="checkout-title" aria-modal="true" className="modal" role="dialog">
        <div className="modal__header">
          <div>
            <p className="eyebrow">Bước cuối cùng</p>
            <h2 id="checkout-title">Thông tin nhận hàng</h2>
          </div>
          <button aria-label="Đóng" className="modal__close" onClick={onClose} type="button">
            ×
          </button>
        </div>
        <form
          className="checkout-form"
          onSubmit={(event) => {
            event.preventDefault();
            void onSubmit(form);
          }}
        >
          <label>
            Họ và tên
            <input
              required
              minLength={2}
              value={form.shippingName}
              onChange={(event) => update("shippingName", event.target.value)}
            />
          </label>
          <div className="form-row">
            <label>
              Số điện thoại
              <input
                required
                minLength={9}
                value={form.shippingPhone}
                onChange={(event) => update("shippingPhone", event.target.value)}
              />
            </label>
            <label>
              Email
              <input
                required
                type="email"
                value={form.shippingEmail}
                onChange={(event) => update("shippingEmail", event.target.value)}
              />
            </label>
          </div>
          <label>
            Địa chỉ nhận hàng
            <textarea
              required
              minLength={8}
              rows={3}
              value={form.shippingAddress}
              onChange={(event) => update("shippingAddress", event.target.value)}
            />
          </label>
          <label>
            Ghi chú (không bắt buộc)
            <textarea
              rows={2}
              value={form.shippingNote}
              onChange={(event) => update("shippingNote", event.target.value)}
            />
          </label>
          <div className="payment-method">
            <span className="payment-method__dot" />
            <div>
              <strong>Thanh toán khi nhận hàng</strong>
              <p>Đơn sẽ được ghi nhận với trạng thái COD chờ thanh toán.</p>
            </div>
          </div>
          <button className="button button--accent button--full" disabled={busy} type="submit">
            {busy ? "Đang tạo đơn..." : "Xác nhận đặt hàng"}
          </button>
        </form>
      </section>
    </div>
  );
}
