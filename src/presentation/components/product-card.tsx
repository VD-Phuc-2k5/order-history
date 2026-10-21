"use client";

import { useMemo, useState } from "react";

import type { Product } from "@/domain/shop";
import { formatMoney } from "@/shared/format";

import { PhoneArt } from "./phone-art";

interface ProductCardProps {
  product: Product;
  disabled: boolean;
  onAdd: (variantId: string) => Promise<void>;
}

const accents = ["#ff5c35", "#1967d2", "#1f8a70", "#8b5cf6"];

export function ProductCard({ product, disabled, onAdd }: ProductCardProps) {
  const [variantId, setVariantId] = useState(product.variants[0]?.id ?? "");
  const variant = useMemo(
    () => product.variants.find((item) => item.id === variantId) ?? product.variants[0],
    [product.variants, variantId],
  );
  const accent = accents[product.name.length % accents.length];

  if (!variant) return null;

  return (
    <article className="product-card">
      <div className="product-card__visual">
        <span className="product-card__tag">{product.brandName}</span>
        <PhoneArt accent={accent} />
        {Number(variant.originalPrice) > Number(variant.price) && (
          <span className="product-card__discount">
            -{Math.round((1 - Number(variant.price) / Number(variant.originalPrice)) * 100)}%
          </span>
        )}
      </div>
      <div className="product-card__body">
        <p className="eyebrow">{product.categoryName}</p>
        <h3>{product.name}</h3>
        <p className="product-card__description">{product.description}</p>
        <div className="variant-list" aria-label={`Phiên bản ${product.name}`}>
          {product.variants.map((item) => (
            <button
              className={
                item.id === variant.id ? "variant-chip variant-chip--active" : "variant-chip"
              }
              key={item.id}
              onClick={() => setVariantId(item.id)}
              type="button"
            >
              {item.storageGb} GB
            </button>
          ))}
        </div>
        <div className="product-card__meta">
          <span>{variant.colorName}</span>
          <span>{variant.ramGb} GB RAM</span>
          <span>{variant.availableQuantity} máy sẵn</span>
        </div>
        <div className="product-card__footer">
          <div>
            <strong>{formatMoney(variant.price, variant.currency)}</strong>
            <del>{formatMoney(variant.originalPrice, variant.currency)}</del>
          </div>
          <button
            className="button button--dark"
            disabled={disabled || variant.availableQuantity < 1}
            onClick={() => void onAdd(variant.id)}
            type="button"
          >
            {variant.availableQuantity > 0 ? "Thêm vào giỏ" : "Tạm hết hàng"}
          </button>
        </div>
      </div>
    </article>
  );
}
