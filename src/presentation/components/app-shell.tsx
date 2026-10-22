"use client";

import type { ReactNode } from "react";

import type { AppView, AuthenticatedUser } from "@/domain/shop";

interface AppShellProps {
  view: AppView;
  cartCount: number;
  children: ReactNode;
  user: AuthenticatedUser;
  onNavigate: (view: AppView) => void;
  onLogout: () => void;
}

const navigation: Array<{ id: AppView; label: string }> = [
  { id: "products", label: "Sản phẩm" },
  { id: "store", label: "Cửa hàng" },
  { id: "orders", label: "Đơn hàng" },
  { id: "admin", label: "Quản trị" },
];

export function AppShell({ view, cartCount, children, user, onNavigate, onLogout }: AppShellProps) {
  const visibleNavigation = navigation.filter((item) =>
    user.role === "admin"
      ? item.id === "store" || item.id === "products" || item.id === "admin"
      : item.id !== "admin",
  );
  return (
    <div className="app-shell">
      <header className="site-header">
        <button className="brand" onClick={() => onNavigate("store")} type="button">
          <span className="brand__mark">P</span>
          <span>
            PHONE<span>STORE</span>
          </span>
        </button>
        <nav aria-label="Điều hướng chính">
          {visibleNavigation.map((item) => (
            <button
              className={view === item.id ? "nav-link nav-link--active" : "nav-link"}
              key={item.id}
              onClick={() => onNavigate(item.id)}
              type="button"
            >
              {item.label}
            </button>
          ))}
        </nav>
        {user.role === "customer" && (
          <button
            className={view === "cart" ? "cart-button cart-button--active" : "cart-button"}
            onClick={() => onNavigate("cart")}
            type="button"
          >
            <span>Giỏ hàng</span>
            <strong>{cartCount}</strong>
          </button>
        )}
        <div className="user-menu">
          <span>
            <strong>{user.fullName}</strong>
            <small>{user.role === "admin" ? "Quản trị viên" : "Khách hàng"}</small>
          </span>
          <button onClick={onLogout} type="button">
            Đăng xuất
          </button>
        </div>
      </header>
      <main className="site-main">{children}</main>
      <footer>
        <span>PHONESTORE · Tauri + Rust + Cassandra</span>
        <span>Dữ liệu demo phục vụ phát triển</span>
      </footer>
    </div>
  );
}
