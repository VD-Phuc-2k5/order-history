"use client";

import { useCallback, useEffect, useMemo, useState } from "react";

import type { ShopGateway } from "@/application/ports/shop-gateway";
import type {
  AdminDashboard,
  Cart,
  CheckoutForm,
  OrderDetail,
  OrderSummary,
  Storefront,
} from "@/domain/shop";
import { readableError } from "@/shared/format";

const emptyCart: Cart = { items: [], totalAmount: "0", currency: "VND" };

export function useShop(gateway: ShopGateway) {
  const [storefront, setStorefront] = useState<Storefront | null>(null);
  const [cart, setCart] = useState<Cart>(emptyCart);
  const [orders, setOrders] = useState<OrderSummary[]>([]);
  const [admin, setAdmin] = useState<AdminDashboard | null>(null);
  const [orderDetail, setOrderDetail] = useState<OrderDetail | null>(null);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [notice, setNotice] = useState("");

  const userId = storefront?.demoUserId ?? "";

  const refreshRelated = useCallback(
    async (activeUserId: string) => {
      const [nextCart, nextOrders, nextAdmin, nextStorefront] = await Promise.all([
        gateway.getCart(activeUserId),
        gateway.getOrders(activeUserId),
        gateway.getAdminDashboard(),
        gateway.getStorefront(),
      ]);
      setCart(nextCart);
      setOrders(nextOrders);
      setAdmin(nextAdmin);
      setStorefront(nextStorefront);
    },
    [gateway],
  );

  useEffect(() => {
    let cancelled = false;
    async function initialize() {
      try {
        let nextStorefront = await gateway.getStorefront();
        if (nextStorefront.products.length === 0) {
          nextStorefront = await gateway.bootstrapDemo();
        }
        if (cancelled) return;
        setStorefront(nextStorefront);
        await refreshRelated(nextStorefront.demoUserId);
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
  }, [gateway, refreshRelated]);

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

  const actions = useMemo(
    () => ({
      addToCart: (variantId: string) =>
        execute(async () => {
          const nextCart = await gateway.addToCart(userId, variantId, 1);
          setCart(nextCart);
          setNotice("Đã thêm sản phẩm vào giỏ hàng.");
        }),
      updateCartItem: (variantId: string, quantity: number) =>
        execute(async () => {
          setCart(await gateway.updateCartItem(userId, variantId, quantity));
        }),
      checkout: (form: CheckoutForm) =>
        execute(async () => {
          const key = globalThis.crypto?.randomUUID?.() ?? `${Date.now()}-${userId}`;
          const orderId = await gateway.checkout(userId, form, key);
          await refreshRelated(userId);
          setNotice(`Đặt hàng thành công · Mã ${orderId.slice(0, 8).toUpperCase()}`);
        }),
      openOrder: (orderId: string) =>
        execute(async () => {
          setOrderDetail(await gateway.getOrderDetail(orderId));
        }),
      closeOrder: () => setOrderDetail(null),
      updateOrderStatus: (orderId: string, status: string) =>
        execute(async () => {
          await gateway.updateOrderStatus(orderId, status);
          await refreshRelated(userId);
          setNotice("Đã cập nhật trạng thái đơn hàng.");
        }),
      clearMessage: () => {
        setError("");
        setNotice("");
      },
    }),
    [execute, gateway, refreshRelated, userId],
  );

  return { storefront, cart, orders, admin, orderDetail, loading, busy, error, notice, actions };
}
