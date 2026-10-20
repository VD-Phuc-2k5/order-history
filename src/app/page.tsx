"use client";

import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";

export default function Home() {
  const [message, setMessage] = useState("");

  async function callRust() {
    try {
      const result = await invoke<string>("greet", {
        name: "Order History",
      });

      setMessage(result);
    } catch (error) {
      setMessage(`Error: ${String(error)}`);
    }
  }

  return (
    <main className="flex min-h-screen flex-col items-center justify-center gap-4 p-8">
      <h1 className="text-3xl font-bold">Order History</h1>

      <button onClick={callRust} className="rounded-lg bg-blue-600 px-5 py-3 text-white">
        Test Rust Backend
      </button>

      {message && <p>{message}</p>}
    </main>
  );
}
