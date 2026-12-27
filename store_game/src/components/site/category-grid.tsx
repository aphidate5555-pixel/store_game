import Link from 'next/link'
import { ArrowRight, LayoutGrid } from 'lucide-react'

import { CategoryArtworkFallback, ImageWithFallback } from '@/components/ui/image-with-fallback'
import { getMessages } from '@/lib/i18n'
import { brandMediaUrl } from '@/lib/storage/media-url'
import { sectionPayload } from '@/lib/catalog/site-content'
import { EmptyState } from '@/components/ui/empty-state'
import type { Database } from '@/lib/database.types'
import type { GameCard } from '@/lib/catalog/queries'

type SectionRow = Database['public']['Tables']['site_sections']['Row']

export function CategoryGrid({
  games,
  sections,
}: {
  games: GameCard[]
  sections: readonly SectionRow[]
}) {
  const m = getMessages()
  const payload = sectionPayload(sections, 'categories')
  const limit = typeof payload.limit === 'number' ? payload.limit : 8

  const shown = games.slice(0, Math.min(Math.max(limit, 0), 24))

  if (shown.length === 0) {
    return <EmptyState title={m.empty.catalogTitle} body={m.categories.emptyBody} />
  }

  return (
    <section className="store-shelf mx-auto max-w-6xl px-4 py-6">
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <h2 className="shelf-title"><LayoutGrid aria-hidden="true" />{m.categories.heading}</h2>
        </div>
        <Link
          href="/products"
          className="inline-flex items-center gap-1 text-sm font-medium text-primary underline underline-offset-4 focus-ring rounded"
        >
          {m.action.viewAll}
          <ArrowRight size={14} aria-hidden="true" />
        </Link>
      </div>

      <ul className="mt-3 grid gap-3 sm:grid-cols-2">
        {shown.map((game) => {
          const image = brandMediaUrl(game.image_path)
          return (
            <li key={game.id}>
              <Link
                href={`/products?game=${encodeURIComponent(game.slug)}`}
                className="game-tile focus-ring"
              >
                <ImageWithFallback
                  src={image}
                  alt=""
                  sizes="(min-width: 1152px) 550px, (min-width: 640px) 50vw, 100vw"
                  fallback={<CategoryArtworkFallback slug={game.slug} name={game.name} />}
                />
                <div>
                  <h3>{game.name}</h3>
                  <span>{m.categories.productCount(Number(game.available_count ?? 0))}</span>
                </div>
                <ArrowRight aria-hidden="true" />
              </Link>
            </li>
          )
        })}
      </ul>
    </section>
  )
}
