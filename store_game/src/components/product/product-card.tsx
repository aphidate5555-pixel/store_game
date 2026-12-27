import Link from 'next/link'
import { ShoppingCart } from 'lucide-react'

import { StatusBadge } from '@/components/ui/badge'
import { ImageWithFallback, ProductArtworkFallback } from '@/components/ui/image-with-fallback'
import { productMediaUrl } from '@/lib/storage/media-url'
import { formatCodePrice, formatPrice, getProductPrices } from '@/lib/format/money'
import { safeWhatsAppUrl, type WhatsAppStore } from '@/lib/catalog/whatsapp'
import { getMessages } from '@/lib/i18n'
import type { EnrichedProduct, ProductImageRow } from '@/lib/catalog/product-utils'

/**
 * Every prop crossing the server/client boundary is a primitive or plain object.
 * Dual prices (`LAK` and `THB`) are resolved and formatted without automatic
 * currency conversion.
 */
export interface ProductCardProps {
  readonly product: EnrichedProduct
  readonly cover?: ProductImageRow | null
  readonly imageCount?: number
  readonly store?: WhatsAppStore | null
}

export function ProductCard({
  product,
  cover,
  imageCount,
  store,
}: ProductCardProps) {
  const m = getMessages()
  const href = `/products/${product.product_code}`

  const resolvedCover = cover !== undefined ? cover : (product.cover ?? null)
  const resolvedCount = imageCount !== undefined ? imageCount : (product.image_count ?? 0)
  const gameName = product.game_name ?? null

  const imageUrl = resolvedCover ? productMediaUrl(resolvedCover.storage_path) : null
  const prices = getProductPrices(product)
  const primaryFormatted = formatPrice(product.price_amount, product.currency)

  const isSold = product.status === 'sold'
  const waHref = !isSold && store ? safeWhatsAppUrl(store, product.product_code, product.name) : null

  return (
    <article className="product-tile group flex h-full min-w-0 flex-col rounded-xl border border-line bg-surface focus-within:border-primary/60">
      <Link
        href={href}
        aria-label={`${product.name} รหัส ${product.product_code}`}
        className="focus-ring block"
      >
        <div className="relative aspect-square rounded-xl overflow-hidden bg-surface-2">
          <ImageWithFallback
            src={imageUrl}
            alt={product.name}
            sizes="(min-width: 1024px) min(25vw, 270px), (min-width: 768px) 33vw, 50vw"
            className="object-cover transition-transform duration-300 group-hover:scale-105"
            fallback={<ProductArtworkFallback code={product.product_code} gameName={gameName} />}
          />

          <div
            aria-hidden="true"
            className="pointer-events-none absolute inset-0 bg-gradient-to-t from-black/40 via-transparent to-transparent"
          />

          <div className="absolute right-2 top-2 grid rounded-md bg-surface">
            <StatusBadge status={product.status} size="sm" />
          </div>

          {resolvedCount > 1 ? (
            <span
              aria-hidden="true"
              className="absolute left-2 top-2 rounded-md border border-line bg-ink/85 px-1.5 py-0.5 text-[11px] font-medium text-text-2 backdrop-blur-xs"
            >
              {resolvedCount}
            </span>
          ) : null}

          {gameName && imageUrl ? (
            <span className="absolute bottom-2 left-2.5 max-w-[85%] truncate rounded-md border border-line/80 bg-ink/85 px-2 py-0.5 text-[11px] font-semibold text-accent backdrop-blur-xs">
              {gameName}
            </span>
          ) : null}
        </div>
      </Link>

      <div className="flex flex-1 flex-col gap-1 px-1 pt-3">
        <h3 className="line-clamp-2 text-sm font-bold leading-relaxed">
          <Link href={href} className="focus-ring hover:text-primary">{product.name}</Link>
        </h3>
        <div className="flex flex-wrap items-baseline gap-x-2 text-sm font-bold text-accent">
          {prices.thb !== null && <span>{formatCodePrice(prices.thb, 'THB')}</span>}
          {prices.lak !== null && <span>{formatCodePrice(prices.lak, 'LAK')}</span>}
          {prices.thb === null && prices.lak === null && primaryFormatted}
        </div>
        <div className="mb-2 flex flex-wrap gap-x-2 text-xs text-text-3">
          <p>{product.product_code}</p>
          {product.rank && <span>{product.rank}</span>}
        </div>
        {waHref ? (
          <a
            href={waHref}
            target="_blank"
            rel="noopener noreferrer"
            aria-label={`${m.product.whatsappOrder} ${product.product_code}`}
            className="order-link focus-ring mt-auto flex min-h-11 items-center justify-center gap-2 rounded-lg text-sm"
          >
            <ShoppingCart size={16} aria-hidden="true" />{m.action.orderNow}
          </a>
        ) : (
          <Link href={href} className="order-link focus-ring mt-auto grid min-h-11 place-items-center rounded-lg text-sm">
            {m.action.viewDetails}
          </Link>
        )}
      </div>
    </article>
  )
}

/** The cover is position 0 (F-05). */
export function coverOf(images: readonly ProductImageRow[]): ProductImageRow | null {
  for (const image of images) {
    if (image.position === 0) return image
  }
  return null
}
