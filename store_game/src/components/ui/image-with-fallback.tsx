'use client'

import { useState, type ReactNode } from 'react'
import Image from 'next/image'
import { Gamepad2, Shield, Swords } from 'lucide-react'

/**
 * Resilient image wrapper that falls back to a rich Gaming Artwork visual
 * when `src` is null or when the remote image fails to load.
 * Never renders a blank frame or a broken browser image icon.
 */
export function ImageWithFallback({
  src,
  alt,
  sizes = '100vw',
  priority = false,
  className = 'object-cover',
  fallback,
}: {
  src: string | null | undefined
  alt: string
  sizes?: string
  priority?: boolean
  className?: string
  fallback: ReactNode
}) {
  const [failedSrc, setFailedSrc] = useState<string | null>(null)

  if (!src || failedSrc === src) {
    return <>{fallback}</>
  }

  return (
    <Image
      src={src}
      alt={alt}
      fill
      sizes={sizes}
      priority={priority}
      className={className}
      onError={() => setFailedSrc(src)}
    />
  )
}

/**
 * Wide Gaming Marketplace Hero Banner fallback artwork.
 * Rendered when the administrator has not uploaded a custom banner or if the
 * banner image fails to load.
 */
export function HeroArtworkFallback() {
  return (
    <picture className="absolute inset-0">
      <source media="(max-width: 640px)" srcSet="/art/banner-sm.webp" />
      <Image src="/art/banner.webp" alt="" fill unoptimized loading="eager" fetchPriority="high" />
    </picture>
  )
}

const covers = new Map([
  ['mobile-legends', 'knight'],
  ['free-fire', 'runner'],
  ['rov', 'mage'],
  ['pubg-mobile', 'soldier'],
])

/**
 * Game Category cover fallback artwork, tailored by slug/name so every game
 * card looks like a rich gaming tile even before an admin uploads a cover.
 */
export function CategoryArtworkFallback({
  slug,
  name,
}: {
  slug?: string | null
  name: string
}) {
  const key = (slug ?? name).toLowerCase()
  const cover = covers.get(key)
  if (cover) {
    return (
      <picture className="absolute inset-0">
        <source media="(max-width: 640px)" srcSet={`/art/${cover}-sm.webp`} />
        <Image src={`/art/${cover}.webp`} alt="" fill unoptimized className="object-cover" />
      </picture>
    )
  }
  const isMoba = key.includes('legend') || key.includes('rov') || key.includes('moba')
  const isShooter = key.includes('fire') || key.includes('pubg') || key.includes('point')

  const accentGradient = isMoba
    ? 'from-primary/35 via-surface-2 to-ink'
    : isShooter
      ? 'from-accent/30 via-surface-2 to-ink'
      : 'from-primary/25 via-surface-3 to-ink'

  const Icon = isMoba ? Swords : isShooter ? Shield : Gamepad2

  return (
    <div
      aria-hidden="true"
      className={`absolute inset-0 flex items-center justify-end bg-gradient-to-br ${accentGradient} pr-14`}
    >
      <div className="absolute -right-6 -top-6 size-24 rounded-full bg-primary/15 blur-xl" />
      <div className="absolute -bottom-6 -left-6 size-24 rounded-full bg-accent/10 blur-xl" />
      <div className="relative grid size-12 place-items-center rounded-xl border border-line-ctl bg-ink/70 text-primary shadow-md">
        <Icon size={24} />
      </div>
    </div>
  )
}

/**
 * Product Card cover fallback artwork when a product has no uploaded image or
 * the image fails to load.
 */
export function ProductArtworkFallback({
  code,
  gameName,
}: {
  code: string
  gameName?: string | null
}) {
  return (
    <div
      aria-hidden="true"
      className="absolute inset-0 flex flex-col items-center justify-center gap-2 bg-[#020a1c] bg-[url('/art/banner-sm.webp')] bg-cover bg-center px-3 text-center text-white"
    >
      <Gamepad2 size={38} className="text-cyan-300" />
      <span className="text-base font-bold">{gameName}</span>
      <span className="font-mono text-xs text-cyan-200">{code}</span>
    </div>
  )
}
