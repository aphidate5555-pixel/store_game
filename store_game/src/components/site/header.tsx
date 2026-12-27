import Image from 'next/image'
import Link from 'next/link'
import { Boxes, Gamepad2, Home, MessageCircle, Search, Store } from 'lucide-react'

import { getMessages } from '@/lib/i18n'
import { storeName } from '@/lib/catalog/seo'
import { safeStoreWhatsAppUrl } from '@/lib/catalog/whatsapp'
import { buildNavItems, navPayload, storeLogoUrl, type NavItem } from './navigation'
import { MobileNavMenu } from './mobile-nav-menu'
import type { Database } from '@/lib/database.types'

type SettingsRow = Database['public']['Tables']['store_settings']['Row']
type SectionRow = Database['public']['Tables']['site_sections']['Row']

export function SiteHeader({
  settings,
  sections,
}: {
  settings: SettingsRow
  sections: readonly SectionRow[]
}) {
  const m = getMessages()
  const icons: Record<string, typeof Home> = {
    '/': Home, '/products': Boxes, '/games': Gamepad2, '/contact': MessageCircle,
  }
  const items = buildNavItems(sections)
  const flags = navPayload(sections)
  const logo = storeLogoUrl(settings)
  const name = storeName(settings)
  const whatsappHref = flags.showWhatsapp ? safeStoreWhatsAppUrl(settings) : null

  return (
    <header className="store-header sticky top-0 z-30">
      <div className="mx-auto flex h-16 max-w-7xl items-center gap-3 px-4">
        <Link
          href="/"
          className="flex shrink-0 items-center gap-2.5 rounded-lg focus-ring"
          aria-label={name}
        >
          {logo ? (
            <Image
              src={logo}
              alt=""
              width={36}
              height={36}
              className="size-9 rounded-lg object-cover ring-1 ring-line-ctl"
            />
          ) : (
            <span
              aria-hidden="true"
              className="grid size-10 place-items-center rounded-full ring-2 ring-white"
            >
              <Image alt="" src="/art/jetez.webp" width={40} height={40} unoptimized className="rounded-full" />
            </span>
          )}
          <span className="max-w-[11rem] truncate text-sm font-bold tracking-tight text-text sm:max-w-none sm:text-base">
            {name}
          </span>
        </Link>

        <nav aria-label="เมนูหลัก" className="ml-auto hidden lg:block">
          <ul className="flex items-center gap-1">
            {items.map((item: NavItem) => {
              const Icon = icons[item.href] ?? Store
              return (
                <li key={item.href}>
                  <Link
                    href={item.href}
                    className="inline-flex min-h-11 items-center rounded-lg px-3.5 text-sm font-medium text-text-2 transition-colors duration-micro hover:bg-surface-2 hover:text-text focus-ring"
                  >
                    <Icon size={16} aria-hidden="true" className="mr-1.5" />
                    {item.label}
                  </Link>
                </li>
              )
            })}
          </ul>
        </nav>

        <div className="ml-auto flex items-center gap-1.5 lg:ml-2">
          {flags.showSearch ? (
            <Link
              href="/products"
              aria-label={m.search.label}
              className="flex h-11 min-w-11 items-center justify-center gap-1 rounded-full bg-surface px-3 text-text-2 transition-colors duration-micro hover:bg-surface-2 hover:text-text focus-ring"
            >
              <Search size={16} aria-hidden="true" />
              <span className="hidden text-sm sm:inline">{m.hero.searchCta}</span>
            </Link>
          ) : null}

          {whatsappHref ? (
            <a
              href={whatsappHref}
              target="_blank"
              rel="noopener noreferrer"
              className="hidden min-h-10 items-center gap-1.5 rounded-lg border border-primary/40 bg-primary/15 px-3.5 text-xs font-semibold text-primary transition-colors duration-micro hover:bg-primary hover:text-on-primary sm:inline-flex focus-ring"
            >
              <MessageCircle size={15} aria-hidden="true" />
              {m.whatsapp.floating}
            </a>
          ) : null}

          <MobileNavMenu
            items={items}
            showSearch={flags.showSearch}
            whatsappHref={whatsappHref}
          />
        </div>
      </div>
    </header>
  )
}
