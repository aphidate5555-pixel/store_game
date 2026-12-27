import { ImageResponse } from 'next/og'

import { fetchSiteConfig } from '@/lib/settings/query'
import { storeName } from '@/lib/catalog/seo'
import { brandMediaUrl } from '@/lib/storage/media-url'

/** Dynamic PNG icon for clients that require a rasterized letter fallback. */
export const size = { width: 32, height: 32 }
export const contentType = 'image/png'

export async function GET(): Promise<Response> {
  let iconUrl: string | null = null
  let name = 'JetEz ShopVtwo'

  try {
    const config = await fetchSiteConfig()
    iconUrl = brandMediaUrl(config.settings.favicon_path)
    name = storeName(config.settings)
  } catch {
    // No config — the fallback below renders instead of the request failing.
  }

  if (iconUrl) {
    // Redirect to the CDN rather than proxying the bytes: the asset is
    // already public and cached there, and proxying it would spend this
    // function's bandwidth on every favicon request.
    return Response.redirect(iconUrl, 302)
  }

  // The default mark: a rounded square in the brand blue with the store's
  // first letter. Generated rather than shipped, so there is one less binary
  // in the repository and it always matches the fallback palette.
  return new ImageResponse(
    (
      <div
        style={{
          width: '100%',
          height: '100%',
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'center',
          background: '#1357C6',
          borderRadius: 8,
          color: '#FFFFFF',
          fontSize: 20,
          fontWeight: 700,
        }}
      >
        {name.slice(0, 1)}
      </div>
    ),
    { ...size },
  )
}
