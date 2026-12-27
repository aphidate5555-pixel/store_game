// One-time migration helper for the old Next.js checkout, using public reads only.
import {mkdir,writeFile} from 'node:fs/promises'
import {dirname,join} from 'node:path'
const base = new URL(process.env.NEXT_PUBLIC_SUPABASE_URL)
const apikey = process.env.NEXT_PUBLIC_SUPABASE_ANON_KEY
if (!apikey || !/^https:\/\/[a-z0-9-]+\.supabase\.(co|in)$/.test(base.origin)) throw Error('Check Supabase public configuration')
const folder=process.argv[2] || 'data/export'
async function read(path,rpc=false) {
  const r=await fetch(new URL('/rest/v1/'+path,base),{
    method:rpc?'POST':'GET',redirect:'error',
    headers:{apikey,'Content-Type':'application/json','Prefer':'count=exact'},
    body:rpc?'{}':undefined
  })
  if (!r.ok) throw Error(path+' HTTP '+r.status)
  return r.json()
}
async function rows(table) {
  const all=[]
  for (;;) {
    const page=await read(table+'?select=*&order=id&limit=500&offset='+all.length)
    if (!page.length) return all
    all.push(...page)
  }
}
const {settings,sections:entries}=await read('rpc/get_site_shell',true)
if (!settings || settings.maintenance_mode) throw Error('Store configuration unavailable or in maintenance')
const sections=Object.fromEntries(entries.map(s=>[s.section_key,s.payload]))
const [games,products,photos]=await Promise.all(['games','products','product_images'].map(rows))
await mkdir(dirname(folder),{recursive:true,mode:0o700})
await mkdir(folder,{mode:0o700})
async function copy(bucket,path) {
  if (!path) return
  if (!path.split('/').every(p=>/^[a-zA-Z0-9_-][a-zA-Z0-9_.-]*$/.test(p))) throw Error('Invalid object path')
  const dest=join(folder,bucket,path)
  const res=await fetch(new URL('/storage/v1/object/public/'+bucket+'/'+path,base),{redirect:'error'})
  if (!res.ok) throw Error('Media HTTP '+res.status)
  await mkdir(dirname(dest),{recursive:true,mode:0o700})
  await writeFile(dest,new Uint8Array(await res.arrayBuffer()),{mode:0o600})
}
for(const path of new Set([settings.logo_path,sections.hero?.image_path,...games.map(g=>g.image_path)])) await copy('brand-assets',path)
for(const photo of photos) await copy('product-media',photo.full_path)
await writeFile(join(folder,'shop.json'),JSON.stringify({settings,sections,games,products,photos}),{mode:0o600,flag:'wx'})
console.log('Public export only:',games.length,'games,',products.length,'products,',photos.length,'photos')
