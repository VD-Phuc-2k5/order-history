"use client";

import { useMemo, useState } from "react";

import type { Product } from "@/domain/shop";

import { ProductCard } from "./product-card";

interface ProductCatalogViewProps {
  products: Product[];
  busy: boolean;
  onAdd: (variantId: string) => Promise<void>;
  onBack: () => void;
}

type SortOption = "newest" | "price-asc" | "price-desc" | "name";

function normalize(value: string) {
  return value
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .replace(/đ/g, "d")
    .toLowerCase()
    .trim();
}

function editDistance(left: string, right: string) {
  const row = Array.from({ length: right.length + 1 }, (_, index) => index);
  for (let leftIndex = 1; leftIndex <= left.length; leftIndex += 1) {
    let previous = row[0];
    row[0] = leftIndex;
    for (let rightIndex = 1; rightIndex <= right.length; rightIndex += 1) {
      const cached = row[rightIndex];
      row[rightIndex] = Math.min(
        row[rightIndex] + 1,
        row[rightIndex - 1] + 1,
        previous + (left[leftIndex - 1] === right[rightIndex - 1] ? 0 : 1),
      );
      previous = cached;
    }
  }
  return row[right.length];
}

function matchesSimilarName(name: string, query: string) {
  const normalizedName = normalize(name);
  const normalizedQuery = normalize(query);
  if (!normalizedQuery || normalizedName.includes(normalizedQuery)) return true;
  return normalizedName.split(/\s+/).some((word) => {
    const tolerance = normalizedQuery.length >= 6 ? 2 : 1;
    return editDistance(word, normalizedQuery) <= tolerance;
  });
}

function lowestPrice(product: Product) {
  return Math.min(...product.variants.map((variant) => Number(variant.price)));
}

export function ProductCatalogView({ products, busy, onAdd, onBack }: ProductCatalogViewProps) {
  const [query, setQuery] = useState("");
  const [brand, setBrand] = useState("all");
  const [storage, setStorage] = useState("all");
  const [ram, setRam] = useState("all");
  const [sort, setSort] = useState<SortOption>("newest");

  const brands = useMemo(
    () => [...new Set(products.map((product) => product.brandName))].sort(),
    [products],
  );
  const storageOptions = useMemo(
    () =>
      [
        ...new Set(products.flatMap((product) => product.variants.map((item) => item.storageGb))),
      ].sort((a, b) => a - b),
    [products],
  );
  const ramOptions = useMemo(
    () =>
      [...new Set(products.flatMap((product) => product.variants.map((item) => item.ramGb)))].sort(
        (a, b) => a - b,
      ),
    [products],
  );

  const filteredProducts = useMemo(() => {
    const result = products.filter((product) => {
      const matchesBrand = brand === "all" || product.brandName === brand;
      const matchesStorage =
        storage === "all" || product.variants.some((item) => item.storageGb === Number(storage));
      const matchesRam =
        ram === "all" || product.variants.some((item) => item.ramGb === Number(ram));
      return (
        matchesBrand && matchesStorage && matchesRam && matchesSimilarName(product.name, query)
      );
    });
    return result.toSorted((left, right) => {
      if (sort === "price-asc") return lowestPrice(left) - lowestPrice(right);
      if (sort === "price-desc") return lowestPrice(right) - lowestPrice(left);
      if (sort === "name") return left.name.localeCompare(right.name, "vi");
      return Date.parse(right.createdAt) - Date.parse(left.createdAt);
    });
  }, [brand, products, query, ram, sort, storage]);

  function resetFilters() {
    setQuery("");
    setBrand("all");
    setStorage("all");
    setRam("all");
    setSort("newest");
  }

  return (
    <section className="catalog-page">
      <button className="back-link" onClick={onBack} type="button">
        ← Về trang chủ
      </button>
      <div className="catalog-heading">
        <div>
          <p className="eyebrow">Danh mục điện thoại</p>
          <h1>Tìm đúng chiếc máy dành cho bạn</h1>
        </div>
        <p>
          {filteredProducts.length} / {products.length} sản phẩm phù hợp
        </p>
      </div>

      <div className="catalog-layout">
        <aside className="filter-panel" aria-label="Bộ lọc sản phẩm">
          <div className="filter-panel__title">
            <strong>Bộ lọc</strong>
            <button onClick={resetFilters} type="button">
              Đặt lại
            </button>
          </div>
          <label className="search-field">
            Tìm theo tên
            <input
              onChange={(event) => setQuery(event.target.value)}
              placeholder="Ví dụ: iPhone, Galaxi..."
              type="search"
              value={query}
            />
          </label>
          <label>
            Hãng
            <select onChange={(event) => setBrand(event.target.value)} value={brand}>
              <option value="all">Tất cả hãng</option>
              {brands.map((item) => (
                <option key={item} value={item}>
                  {item}
                </option>
              ))}
            </select>
          </label>
          <label>
            Dung lượng
            <select onChange={(event) => setStorage(event.target.value)} value={storage}>
              <option value="all">Tất cả dung lượng</option>
              {storageOptions.map((item) => (
                <option key={item} value={item}>
                  {item} GB
                </option>
              ))}
            </select>
          </label>
          <label>
            RAM
            <select onChange={(event) => setRam(event.target.value)} value={ram}>
              <option value="all">Tất cả cấu hình RAM</option>
              {ramOptions.map((item) => (
                <option key={item} value={item}>
                  {item} GB RAM
                </option>
              ))}
            </select>
          </label>
        </aside>

        <div className="catalog-results">
          <div className="catalog-toolbar">
            <span>Kết quả sản phẩm</span>
            <label>
              Sắp xếp
              <select onChange={(event) => setSort(event.target.value as SortOption)} value={sort}>
                <option value="newest">Mới nhất</option>
                <option value="price-asc">Giá thấp đến cao</option>
                <option value="price-desc">Giá cao đến thấp</option>
                <option value="name">Tên A–Z</option>
              </select>
            </label>
          </div>
          {filteredProducts.length ? (
            <div className="product-grid product-grid--catalog">
              {filteredProducts.map((product) => (
                <ProductCard disabled={busy} key={product.id} onAdd={onAdd} product={product} />
              ))}
            </div>
          ) : (
            <div className="empty-catalog">
              <strong>Chưa tìm thấy sản phẩm phù hợp</strong>
              <p>Hãy thử tên gần đúng khác hoặc bỏ bớt điều kiện lọc.</p>
              <button className="button button--outline" onClick={resetFilters} type="button">
                Xóa bộ lọc
              </button>
            </div>
          )}
        </div>
      </div>
    </section>
  );
}
