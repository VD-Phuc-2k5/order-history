import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "PHONESTORE · Điện thoại chính hãng",
  description: "Ứng dụng mua bán và quản lý lịch sử đơn hàng điện thoại.",
};

export default function RootLayout({ children }: LayoutProps<"/">) {
  return (
    <html lang="vi">
      <body>{children}</body>
    </html>
  );
}
