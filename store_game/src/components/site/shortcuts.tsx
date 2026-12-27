'use client'

import { useEffect, useRef, useState } from 'react'
import Link from 'next/link'
import { BookOpen, Gamepad2, MessageCircle, ShoppingCart, X } from 'lucide-react'
import { getMessages } from '@/lib/i18n'

const HIDE_UNTIL = 'shop-guide-until'

export function Shortcuts() {
  const m = getMessages().shortcuts
  const dialog = useRef<HTMLDialogElement>(null)
  const [page, setPage] = useState(0)
  const [title, detail] = m.steps[page] ?? m.steps[0]

  function openGuide() {
    try {
      sessionStorage.setItem('shop-guide', 'shown')
    } catch {
      // No persistent state required.
    }
    setPage(0)
    dialog.current?.showModal()
  }

  // Keep the first visit unobstructed. Offer help once when the user returns.
  useEffect(() => {
    const timer = setTimeout(() => {
      try {
        const visit = sessionStorage.getItem('shop-guide')
        if (!visit) sessionStorage.setItem('shop-guide', 'visited')
        if (visit === 'visited' && Number(localStorage.getItem(HIDE_UNTIL)) < Date.now()) {
          openGuide()
        }
      } catch {
        // Storage is optional. The guide is always available via the button.
      }
    }, 0)
    return () => clearTimeout(timer)
  }, [])

  function dismiss() {
    try {
      localStorage.setItem(HIDE_UNTIL, String(Date.now() + 86400000))
    } catch {
      // Private browsing may disable storage.
    }
    dialog.current?.close()
  }

  return (
    <>
      <nav className="shortcuts" aria-label={getMessages().nav.menu}>
        <Link href="/games"><Gamepad2 /><span>{m.games}<b>{m.open}</b></span></Link>
        <Link href="/products"><ShoppingCart /><span>{m.products}<b>{m.open}</b></span></Link>
        <button type="button" onClick={openGuide} aria-haspopup="dialog">
          <BookOpen /><span>{m.guide}<b>{m.open}</b></span>
        </button>
        <Link href="/contact"><MessageCircle /><span>{m.contact}<b>{m.open}</b></span></Link>
      </nav>
      <dialog ref={dialog} aria-label={m.guide} className="shop-guide">
        <button type="button" className="guide-close" aria-label={m.close} onClick={() => dialog.current?.close()}><X /></button>
        <div key={page} aria-live="polite">
          <span>{page + 1} / {m.steps.length}</span>
          {page === 0 ? <Gamepad2 /> : <MessageCircle />}
          <h2>{title}</h2>
          <p>{detail}</p>
        </div>
        <button type="button" onClick={() => setPage(page === 0 ? 1 : 0)}>
          {page === 0 ? m.next : m.previous}
        </button>
        <button type="button" onClick={dismiss}>{m.hide}</button>
      </dialog>
    </>
  )
}
