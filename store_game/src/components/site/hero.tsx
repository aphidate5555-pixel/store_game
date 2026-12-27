import Link from 'next/link'
import { ArrowRight } from 'lucide-react'

import { HeroArtworkFallback, ImageWithFallback } from '@/components/ui/image-with-fallback'
import { storeName } from '@/lib/catalog/seo'
import { getMessages } from '@/lib/i18n'
import { SITE_DEFAULTS } from '@/lib/i18n/th/defaults'
import { resolveRouteKey, type RouteKey } from '@/lib/validation/route-keys'
import { brandMediaUrl } from '@/lib/storage/media-url'
import type { Database } from '@/lib/database.types'
import type { Variant } from '@/lib/home/variants'
import { sectionPayload } from '@/lib/catalog/site-content'

type SectionRow = Database['public']['Tables']['site_sections']['Row']
type SettingsRow = Database['public']['Tables']['store_settings']['Row']

/**
 * Wide Gaming Marketplace Hero Banner.
 *
 * Renders the administrator-uploaded banner artwork (`hero.image_path`) with a
 * readable dark gradient overlay and falls back to `HeroArtworkFallback` when
 * no banner is configured or if image loading fails.
 */
export function Hero({
  sections,
  variant,
  settings,
}: {
  sections: readonly SectionRow[]
  variant: Variant
  settings?: SettingsRow
}) {
  const m = getMessages()
  const payload = sectionPayload(sections, 'hero')

  const shopIntro = settings?.store_description ?? null

  const title =
    typeof payload.title === 'string' && payload.title.trim()
      ? payload.title
      : SITE_DEFAULTS.hero.title
  const subtitle =
    typeof payload.subtitle === 'string' && payload.subtitle.trim()
      ? payload.subtitle
      : shopIntro || SITE_DEFAULTS.hero.subtitle
  const ctaText =
    typeof payload.cta_text === 'string' && payload.cta_text.trim()
      ? payload.cta_text
      : SITE_DEFAULTS.hero.cta_text

  // F-13: the destination is a route key from the registry, never a typed URL.
  const ctaHref =
    resolveRouteKey(
      (typeof payload.cta_route === 'string' ? payload.cta_route : 'products') as RouteKey,
    ) ?? '/products'

  const image =
    typeof payload.image_path === 'string' && payload.image_path
      ? brandMediaUrl(payload.image_path)
      : null

  return (
    <section className="store-hero" data-variant={variant} aria-label={title}>
      <Link href={ctaHref} className="focus-ring-inset">
        <ImageWithFallback
          src={image}
          alt={m.hero.fallbackAlt}
          priority
          sizes="(min-width: 1152px) 1120px, 100vw"
          className="object-cover brightness-50"
          fallback={<HeroArtworkFallback />}
        />
        <div className="hero-copy">
          <h1>{settings ? storeName(settings) : title}</h1>
          {settings ? <strong>{title}</strong> : null}
          <p>{subtitle}</p>
          <span>{ctaText} <ArrowRight size={16} aria-hidden="true" /></span>
        </div>
      </Link>
    </section>
  )
}
