import type { AdminDashboard } from "@/domain/shop";
import { formatDate, formatMoney, statusLabels } from "@/shared/format";

interface AdminViewProps {
  admin: AdminDashboard | null;
  busy: boolean;
  onStatus: (orderId: string, status: string) => Promise<void>;
}

export function AdminView({ admin, busy, onStatus }: AdminViewProps) {
  if (!admin) return <div className="panel skeleton-block">Đang tải dữ liệu quản trị...</div>;
  const lowStock = admin.inventory.filter((item) => item.availableQuantity <= 10).length;

  return (
    <section>
      <div className="section-heading">
        <div>
          <p className="eyebrow">Vận hành hôm nay · {admin.date}</p>
          <h2>Tổng quan cửa hàng</h2>
        </div>
        <span className="admin-badge">Cassandra live</span>
      </div>
      <div className="metric-grid">
        <article className="metric-card metric-card--accent">
          <span>Doanh thu hôm nay</span>
          <strong>{formatMoney(admin.revenue)}</strong>
          <small>Tổng hợp từ sales_by_day</small>
        </article>
        <article className="metric-card">
          <span>Đơn hàng mới</span>
          <strong>{admin.orderCount}</strong>
          <small>Phân vùng theo ngày</small>
        </article>
        <article className="metric-card">
          <span>Sắp hết hàng</span>
          <strong>{lowStock}</strong>
          <small>Biến thể còn tối đa 10 máy</small>
        </article>
        <article className="metric-card">
          <span>Đang giữ chỗ</span>
          <strong>{admin.inventory.reduce((sum, item) => sum + item.reservedQuantity, 0)}</strong>
          <small>Sản phẩm trong đơn chờ xử lý</small>
        </article>
      </div>
      <div className="admin-grid">
        <div className="panel table-panel">
          <div className="panel__heading">
            <div>
              <p className="eyebrow">Đơn trong ngày</p>
              <h3>Xử lý đơn hàng</h3>
            </div>
          </div>
          <div className="data-table">
            {admin.orders.length === 0 ? (
              <p className="muted padded">Chưa có đơn hàng hôm nay.</p>
            ) : (
              admin.orders.map((order) => (
                <div className="data-row data-row--orders" key={order.orderId}>
                  <div>
                    <strong>#{order.orderId.slice(0, 8).toUpperCase()}</strong>
                    <small>{formatDate(order.createdAt)}</small>
                  </div>
                  <strong>{formatMoney(order.totalAmount, order.currency)}</strong>
                  <select
                    aria-label="Trạng thái đơn"
                    disabled={busy}
                    value={order.status}
                    onChange={(event) => void onStatus(order.orderId, event.target.value)}
                  >
                    <option value="pending">Chờ xác nhận</option>
                    <option value="confirmed">Đã xác nhận</option>
                    <option value="shipping">Đang giao</option>
                    <option value="completed">Hoàn thành</option>
                    <option value="cancelled">Đã hủy</option>
                  </select>
                </div>
              ))
            )}
          </div>
        </div>
        <div className="panel table-panel">
          <div className="panel__heading">
            <div>
              <p className="eyebrow">Kho hàng</p>
              <h3>Tồn kho theo SKU</h3>
            </div>
            <span>{admin.inventory.length} SKU</span>
          </div>
          <div className="data-table">
            {admin.inventory.map((item) => (
              <div className="data-row data-row--inventory" key={item.variantId}>
                <div>
                  <strong>{item.productName}</strong>
                  <small>{item.sku}</small>
                </div>
                <div className="stock-value">
                  <strong>{item.availableQuantity}</strong>
                  <small>khả dụng</small>
                </div>
                <span className={item.availableQuantity <= 10 ? "stock stock--low" : "stock"}>
                  {item.availableQuantity <= 10 ? "Sắp hết" : "Ổn định"}
                </span>
              </div>
            ))}
          </div>
        </div>
      </div>
      <p className="admin-footnote">
        Trạng thái hiển thị:{" "}
        {admin.orders.map((item) => statusLabels[item.status] ?? item.status).join(", ") ||
          "chưa có"}
        .
      </p>
    </section>
  );
}
