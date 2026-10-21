"use client";

import { FormEvent, useState } from "react";

interface LoginViewProps {
  busy: boolean;
  error: string;
  onLogin: (email: string, password: string) => Promise<void>;
}

export function LoginView({ busy, error, onLogin }: LoginViewProps) {
  const [email, setEmail] = useState("customer@phonestore.local");
  const [password, setPassword] = useState("Customer@123");

  function choose(role: "customer" | "admin") {
    setEmail(role === "admin" ? "admin@phonestore.local" : "customer@phonestore.local");
    setPassword(role === "admin" ? "Admin@123" : "Customer@123");
  }

  async function submit(event: FormEvent) {
    event.preventDefault();
    await onLogin(email, password).catch(() => undefined);
  }

  return (
    <main className="login-page">
      <section className="login-card">
        <div className="login-brand">
          <span className="brand__mark">P</span>
          <strong>PHONESTORE</strong>
        </div>
        <p className="eyebrow">Tài khoản cửa hàng</p>
        <h1>Đăng nhập để tiếp tục</h1>
        <p className="login-lead">
          Khách hàng quản lý giỏ và đơn của mình. Quản trị viên theo dõi doanh thu, tồn kho và trạng
          thái đơn.
        </p>
        {error && <div className="alert alert--error">{error}</div>}
        <form className="login-form" onSubmit={submit}>
          <label>
            Email
            <input
              autoComplete="username"
              onChange={(e) => setEmail(e.target.value)}
              required
              type="email"
              value={email}
            />
          </label>
          <label>
            Mật khẩu
            <input
              autoComplete="current-password"
              onChange={(e) => setPassword(e.target.value)}
              required
              type="password"
              value={password}
            />
          </label>
          <button className="button button--accent" disabled={busy} type="submit">
            {busy ? "Đang đăng nhập..." : "Đăng nhập"}
          </button>
        </form>
        <div className="demo-accounts">
          <span>Tài khoản demo</span>
          <button onClick={() => choose("customer")} type="button">
            Khách hàng
          </button>
          <button onClick={() => choose("admin")} type="button">
            Quản trị
          </button>
        </div>
      </section>
    </main>
  );
}
