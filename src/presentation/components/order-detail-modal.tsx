import type { OrderDetail } from "@/domain/shop";
import { formatDate, formatMoney, statusLabels } from "@/shared/format";

interface OrderDetailModalProps {
  detail: OrderDetail;
  onClose: () => void;
}

export function OrderDetailModal({ detail, onClose }: OrderDetailModalProps) {
  return (
    <div
      className="modal-backdrop"
      role="presentation"
      onMouseDown={(event) => event.target === event.currentTarget && onClose()}
    >
      <section
        aria-labelledby="order-detail-title"
        aria-modal="true"
        className="modal modal--wide"
        role="dialog"
      >
        <div className="modal__header">
          <div>
            <p className="eyebrow">#{detail.order.orderId.slice(0, 8).toUpperCase()}</p>
            <h2 id="order-detail-title">Chi tiết đơn hàng</h2>
          </div>
          <button aria-label="Đóng" className="modal__close" onClick={onClose} type="button">
            ×
          </button>
        </div>
        <div className="detail-meta">
          <div>
            <small>Ngày đặt</small>
            <strong>{formatDate(detail.order.createdAt)}</strong>
          </div>
          <div>
            <small>Trạng thái</small>
            <strong>{statusLabels[detail.order.status] ?? detail.order.status}</strong>
          </div>
          <div>
            <small>Người nhận</small>
            <strong>{detail.shippingName}</strong>
          </div>
          <div>
            <small>Liên hệ</small>
            <strong>{detail.shippingPhone}</strong>
          </div>
        </div>
        <div className="detail-address">
          <small>Giao đến</small>
          <p>{detail.shippingAddress}</p>
          {detail.shippingNote && <p className="muted">Ghi chú: {detail.shippingNote}</p>}
        </div>
        <div className="detail-items">
          {detail.items.map((item) => (
            <div className="detail-item" key={item.sku}>
              <div>
                <strong>{item.productName}</strong>
                <span>
                  {item.colorName} · {item.storageGb} GB · {item.ramGb} GB RAM
                </span>
              </div>
              <span>× {item.quantity}</span>
              <strong>{formatMoney(item.lineTotal, item.currency)}</strong>
            </div>
          ))}
        </div>
        <div className="detail-total">
          <span>Tổng thanh toán</span>
          <strong>{formatMoney(detail.order.totalAmount, detail.order.currency)}</strong>
        </div>
      </section>
    </div>
  );
}
