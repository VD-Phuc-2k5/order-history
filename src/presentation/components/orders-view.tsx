import type { OrderSummary } from "@/domain/shop";
import { formatDate, formatMoney, statusLabels } from "@/shared/format";

interface OrdersViewProps {
  orders: OrderSummary[];
  busy: boolean;
  onOpen: (orderId: string) => Promise<void>;
}

export function OrdersView({ orders, busy, onOpen }: OrdersViewProps) {
  return (
    <section>
      <div className="section-heading">
        <div>
          <p className="eyebrow">Theo dõi mua sắm</p>
          <h2>Lịch sử đơn hàng</h2>
        </div>
        <span className="section-heading__count">{orders.length} đơn</span>
      </div>
      {orders.length === 0 ? (
        <div className="empty-state panel">
          <h3>Chưa có đơn hàng</h3>
          <p>Đơn đầu tiên của bạn sẽ xuất hiện tại đây.</p>
        </div>
      ) : (
        <div className="order-list">
          {orders.map((order) => (
            <article className="order-card" key={order.orderId}>
              <div>
                <p className="eyebrow">#{order.orderId.slice(0, 8).toUpperCase()}</p>
                <h3>{formatDate(order.createdAt)}</h3>
              </div>
              <span className={`status status--${order.status}`}>
                {statusLabels[order.status] ?? order.status}
              </span>
              <div className="order-card__payment">
                <small>Thanh toán</small>
                <span>{statusLabels[order.paymentStatus] ?? order.paymentStatus}</span>
              </div>
              <strong>{formatMoney(order.totalAmount, order.currency)}</strong>
              <button
                className="button button--outline"
                disabled={busy}
                onClick={() => void onOpen(order.orderId)}
                type="button"
              >
                Xem chi tiết
              </button>
            </article>
          ))}
        </div>
      )}
    </section>
  );
}
