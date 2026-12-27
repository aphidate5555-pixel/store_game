-- Read only. Export this result as JSON to shop.json in a private folder.
-- No accounts, credentials, orders or customer data.
SELECT jsonb_build_object(
 'settings', (SELECT to_jsonb(s) FROM public.store_settings s WHERE id),
 'sections', (SELECT jsonb_object_agg(section_key,payload) FROM public.site_sections),
 'games', (SELECT coalesce(jsonb_agg(to_jsonb(g) ORDER BY position),'[]') FROM public.games g),
 'products', (SELECT coalesce(jsonb_agg(to_jsonb(p) - 'search_text'),'[]') FROM public.products p),
 'photos', (SELECT coalesce(jsonb_agg(to_jsonb(i) ORDER BY position),'[]') FROM public.product_images i)
) AS shop;
