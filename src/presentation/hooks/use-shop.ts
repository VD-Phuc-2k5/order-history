"use client";

import { useCallback, useEffect, useMemo, useState } from "react";
import type { ShopGateway } from "@/application/ports/shop-gateway";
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
import { readableError } from "@/shared/format";

const SESSION_KEY = "phonestore.session";
const emptyCart: Cart = { items: [], totalAmount: "0", currency: "VND" };

export function useShop(gateway: ShopGateway) {
  const [storefront, setStorefront] = useState<Storefront | null>(null);
  const [session, setSession] = useState<AuthSession | null>(null);
  const [cart, setCart] = useState<Cart>(emptyCart);
  const [orders, setOrders] = useState<OrderSummary[]>([]);
  const [admin, setAdmin] = useState<AdminDashboard | null>(null);
  const [productSales, setProductSales] = useState<ProductSalesDay[]>([]);
  const [orderDetail, setOrderDetail] = useState<OrderDetail | null>(null);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");

  useEffect(() => {
    if (!notice) return;
    const timeout = window.setTimeout(() => setNotice(""), 4000);
    return () => window.clearTimeout(timeout);
  }, [notice]);

  useEffect(() => {
    if (!error) return;
    const timeout = window.setTimeout(() => setError(""), 7000);
    return () => window.clearTimeout(timeout);
  }, [error]);

  const loadPrivateData = useCallback(
    async (token: string, user: AuthenticatedUser) => {
      if (user.role === "admin") {
        setAdmin(await gateway.getAdminDashboard(token));
        setCart(emptyCart);
        setOrders([]);
      } else {
        const [nextCart, nextOrders] = await Promise.all([
          gateway.getCart(token),
          gateway.getOrders(token),
        ]);
        setCart(nextCart);
        setOrders(nextOrders);
        setAdmin(null);
      }
    },
    [gateway],
  );

  useEffect(() => {
    let cancelled = false;
    async function initialize() {
      try {
        const nextStorefront = await gateway.bootstrapDemo();
        if (cancelled) return;
        setStorefront(nextStorefront);
        const saved = sessionStorage.getItem(SESSION_KEY);
        if (saved) {
          try {
            const parsed = JSON.parse(saved) as AuthSession;
            const user = await gateway.restoreSession(parsed.token);
            const restored = { token: parsed.token, user };
            setSession(restored);
            await loadPrivateData(restored.token, restored.user);
          } catch {
            sessionStorage.removeItem(SESSION_KEY);
          }
        }
      } catch (initialError) {
        if (!cancelled) setError(readableError(initialError));
      } finally {
        if (!cancelled) setLoading(false);
      }
    }
    void initialize();
    return () => {
      cancelled = true;
    };
  }, [gateway, loadPrivateData]);

  const execute = useCallback(async (action: () => Promise<void>) => {
    setBusy(true);
    setError("");
    setNotice("");
    try {
      await action();
    } catch (actionError) {
      setError(readableError(actionError));
      throw actionError;
    } finally {
      setBusy(false);
    }
  }, []);

  const requireToken = useCallback(() => {
    if (!session) throw new Error("Bạn cần đăng nhập để tiếp tục.");
    return session.token;
  }, [session]);

  const actions = useMemo(
    () => ({
      login: (email: string, password: string) =>
        execute(async () => {
          const next = await gateway.login(email, password);
          sessionStorage.setItem(SESSION_KEY, JSON.stringify(next));
          setSession(next);
          await loadPrivateData(next.token, next.user);
          setNotice(`Xin chào ${next.user.fullName}.`);
        }),
      logout: () =>
        execute(async () => {
          if (session) await gateway.logout(session.token);
          sessionStorage.removeItem(SESSION_KEY);
          setSession(null);
          setCart(emptyCart);
          setOrders([]);
          setAdmin(null);
          setProductSales([]);
          setOrderDetail(null);
        }),
      addToCart: (variantId: string) =>
        execute(async () => {
          setCart(await gateway.addToCart(requireToken(), variantId, 1));
          setNotice("Đã thêm sản phẩm vào giỏ hàng.");
        }),
      updateCartItem: (variantId: string, quantity: number) =>
        execute(async () => {
          setCart(await gateway.updateCartItem(requireToken(), variantId, quantity));
        }),
      checkout: (form: CheckoutForm) =>
        execute(async () => {
          const token = requireToken();
          const key = globalThis.crypto?.randomUUID?.() ?? `${Date.now()}-${session?.user.id}`;
          const orderId = await gateway.checkout(token, form, key);
          const [nextCart, nextOrders] = await Promise.all([
            gateway.getCart(token),
            gateway.getOrders(token),
          ]);
          setCart(nextCart);
          setOrders(nextOrders);
          setStorefront(await gateway.getStorefront());
          setNotice(`Đặt hàng thành công · Mã ${orderId.slice(0, 8).toUpperCase()}`);
        }),
      openOrder: (orderId: string) =>
        execute(async () => setOrderDetail(await gateway.getOrderDetail(requireToken(), orderId))),
      closeOrder: () => setOrderDetail(null),
      updateOrderStatus: (orderId: string, status: string) =>
        execute(async () => {
          const token = requireToken();
          await gateway.updateOrderStatus(token, orderId, status);
          setAdmin(await gateway.getAdminDashboard(token));
          setNotice("Đã cập nhật trạng thái đơn hàng.");
        }),
      loadProductSales: (productId: string) =>
        execute(async () => {
          setProductSales(await gateway.getProductSalesByDay(requireToken(), productId));
        }),
      clearMessage: () => {
        setError("");
        setNotice("");
      },
    }),
    [execute, gateway, loadPrivateData, requireToken, session],
  );

  return {
    storefront,
    session,
    cart,
    orders,
    admin,
    productSales,
    orderDetail,
    loading,
    busy,
    error,
    notice,
    actions,
  };
}
