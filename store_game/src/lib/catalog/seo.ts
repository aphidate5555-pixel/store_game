import type { Metadata } from 'next'

import type { Database } from '@/lib/database.types'
import type { Messages } from '@/lib/i18n'

export const SITE_URL = (process.env.NEXT_PUBLIC_SITE_URL ?? 'http://localhost:3000').replace(
  /\/$/,
  '',
)

/** Used only when the administrator has not set a store name yet. */
export const FALLBACK_STORE_NAME = 'JetEz ShopVtwo'

type Settings = Database['public']['Tables']['store_settings']['Row']

/** The store name always comes from the database, never from a hardcoded
 *  literal, so renaming the store in the admin updates every title at once. */
export const storeName = (settings: Settings): string => {
  const name = settings.store_name?.trim()
  // Existing demo installations still carry the old seed name.
  return name && name !== 'ร้านไอดีพร้อมเล่น' ? name : FALLBACK_STORE_NAME
}

export function absolute(path?: string | null): string | undefined {
  if (!path) return undefined
  if (/^https?:\/\//i.test(path)) return path
  return new URL(path, SITE_URL).toString()
}

/**
 * The root layout adds the icon using the same settings read.
 */
export function buildRootMetadata(settings: Settings, messages: Messages): Metadata {
  const name = storeName(settings)
  const seoTitle = settings.seo_title?.trim().replace(/^ร้านไอดีพร้อมเล่น(?= — )/, name)
  const ogImage = absolute(settings.default_og_image_path)

  return {
    metadataBase: new URL(SITE_URL),
    title: {
      default: seoTitle || name,
      template: messages.meta.titleTemplate(name),
    },
    description: settings.seo_description?.trim() || messages.meta.defaultDescription,
    applicationName: name,
    alternates: {
      canonical: '/',
      languages: { 'th-TH': '/', 'x-default': '/' },
    },
    openGraph: {
      type: 'website',
      siteName: name,
      locale: 'th_TH',
      title: seoTitle || name,
      url: '/',
      ...(ogImage
        ? { images: [{ url: ogImage, width: 1200, height: 630, alt: name }] }
        : {}),
    },
    twitter: {
      card: 'summary_large_image',
      title: seoTitle || name,
      ...(ogImage ? { images: [ogImage] } : {}),
    },
    robots: {
      index: true,
      follow: true,
      googleBot: { index: true, follow: true, 'max-image-preview': 'large' },
    },
    formatDetection: { telephone: false },
  }
}
