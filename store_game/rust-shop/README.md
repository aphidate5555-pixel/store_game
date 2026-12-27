# JetEz ShopVtwo รุ่น Rust

รันคำสั่งทั้งหมดจาก `store_game/rust-shop` ใช้ Rust 1.88 ขึ้นไป, Cargo และ C toolchain สำหรับ SQLite กับ libwebp
Axum รับคำขอ ส่วน Leptos สร้าง HTML บนเซิร์ฟเวอร์ แบบฟอร์มทำงานได้โดยไม่ต้องโหลด JavaScript หรือ WebAssembly
ไฟล์ WebP, CSS และฟอนต์รวมอยู่ในไบนารีตอน build จากโฟลเดอร์ข้างเคียง จึงต้อง checkout ทั้ง repo
เว็บรุ่นนี้ไม่ต้องรัน Next.js, Node หรือ Supabase ในเวลาที่ให้บริการ

## ทดลอง

```bash
cargo build --locked
cargo test --locked
python3 tests/smoke.py
cargo run --locked -- demo
```

เปิด http://127.0.0.1:3080 ในเครื่องพัฒนาเอง โหมด demo ใช้ข้อมูลจำลองใน data/demo และปิดลิงก์สั่งซื้อ WhatsApp
การทดสอบ Python ใช้ไลบรารีมาตรฐานและฐานข้อมูลชั่วคราว ไม่แตะข้อมูลร้าน
คำสั่ง `cargo run --locked -- serve` ใช้ data/shop.sqlite และ data/media จริง ถ้าไม่มีไฟล์จะเริ่มร้านเปล่า
กำหนด JETEZ_DATA เป็นโฟลเดอร์ถาวรนอก Git ได้ ห้ามเปิดให้เว็บเซิร์ฟเวอร์อื่นเสิร์ฟโฟลเดอร์นี้โดยตรง

## ย้ายจาก Supabase

สำรองฐานข้อมูลและ Storage เดิมก่อน และหยุดแก้รายการชั่วคราวตอนนำเข้าครั้งสุดท้าย
ข้อมูลใน Git ไม่มีสินค้าและรูปของร้านจริง คำสั่ง import ใช้กับโฟลเดอร์ใหม่และโหมด local เท่านั้น
เลือกแหล่งข้อมูลอย่างใดอย่างหนึ่ง

1. เฉพาะข้อมูลสาธารณะ ใช้ Node 22 ขึ้นไปกับค่า NEXT_PUBLIC_SUPABASE_URL และ NEXT_PUBLIC_SUPABASE_ANON_KEY ที่มีในเว็บเก่า รัน `node --env-file=../.env.local export-public.mjs data/export` เครื่องมือจะสร้างโฟลเดอร์ใหม่และไม่เขียนทับชุดเดิม ไม่เห็นข้อมูลที่ RLS ซ่อน
2. สำหรับเจ้าของร้านที่ต้องการสินค้าที่ซ่อนอยู่ด้วย เปิด Supabase SQL Editor รัน `export.sql` แบบอ่านอย่างเดียว บันทึกผลลัพธ์ JSON ที่มีหนึ่งแถวลง data/export/shop.json และคัดลอกไฟล์ Storage ที่อ้างอิงใน product-media กับ brand-assets ลง data/export/ ตามชื่อ bucket และพาธเดิมครบทุกชั้น ห้ามเก็บใน Git

```bash
export JETEZ_DATA="$PWD/data/staging"
cargo run --locked -- import data/export
cargo run --locked -- serve
```

ตรวจเทียบจำนวน รหัส ราคา THB/LAK สถานะ การซ่อน รูป และช่องทางติดต่อก่อนใช้งานจริง
ระบบสร้างภาพย่อจาก full_path รองรับ JPEG, PNG, WebP ไม่เกิน 4 MiB และ 16 ล้านพิกเซลต่อรูป
หากไฟล์ไม่ครบหรือข้อมูลผิด การนำเข้า SQLite จะย้อนกลับ ไฟล์รูปที่สร้างไว้ก่อนเกิดข้อผิดพลาดอาจยังค้างในพื้นที่ทดลอง ให้ใช้โฟลเดอร์ใหม่เมื่อลองซ้ำ
การย้ายเป็นสำเนาครั้งเดียว ไม่มีการ sync กลับ Supabase และไม่ย้ายบัญชีหรือรหัสผ่าน
ตรวจข้อความและสีแบรนด์ด้วยตนเอง รุ่นนี้รองรับการตั้งค่าหลัก แต่ยังไม่รองรับตัวแก้ไขหน้าตาทุกส่วนของระบบเดิม

## ตั้งผู้ดูแลคนเดียว

ระบบปิดการล็อกอินจนกว่าจะได้รับ JETEZ_ADMIN_HASH สร้างค่า Argon2id โดยอ่านรหัสผ่านจาก stdin
ตัวอย่าง Bash ด้านล่างไม่แสดงรหัสผ่านและไม่บันทึกลงประวัติคำสั่ง เลือกรหัสผ่านยาวอย่างน้อย 12 ตัวอักษร

```bash
read -rs -p "Admin password: " password
JETEZ_ADMIN_HASH=$(printf '%s' "$password" | target/debug/jetez hash-password)
unset password
export JETEZ_ADMIN_HASH
target/debug/jetez serve
```

เปิด /admin/login ผ่าน origin ที่ตั้งไว้ เข้าสู่ระบบแล้วใช้ /admin จัดการหมวด เพิ่มและแก้ไขสินค้า ซ่อนสินค้า อัปโหลดภาพไม่เกิน 5 รูป ตั้ง WhatsApp และเปิดปิดปรับปรุง
เอารูปออกจะตัดการแสดงผล เก็บไฟล์ต้นฉบับใน storage ไว้สำหรับกู้คืน
เซสชันหมดอายุใน 8 ชั่วโมงหรือเมื่อรีสตาร์ต มีการตรวจ Origin สำหรับ POST
ใช้ HTTPS สำหรับเว็บไซต์สาธารณะ และตั้ง JETEZ_ORIGIN เป็น origin ที่ผู้ดูแลเปิดจริง เช่น https://shop.example.org โดยไม่มี slash ท้าย
ตัวอย่างค่าเริ่มต้นในเครื่องคือ http://127.0.0.1:3080 และ JETEZ_BIND คือ 127.0.0.1:3080

## Cloudflare R2 และการใช้งานจริง

ค่าเริ่มต้นใช้ local ไม่มีค่า R2 บังคับ ระบบใช้ bucket ส่วนตัว อ่านรูปผ่าน /media หลังตรวจการมองเห็น
ถ้าจะเปลี่ยนไปใช้ R2 ให้สร้าง bucket เฉพาะร้านและออก S3 credentials ที่อ่านและเขียน object ได้เฉพาะ bucket นั้น
ตั้ง R2_ACCOUNT_ID, R2_BUCKET, R2_ACCESS_KEY_ID, R2_SECRET_ACCESS_KEY ในตัวจัดการความลับฝั่งเซิร์ฟเวอร์ที่ส่งค่าจริงให้ process ได้
อย่าใช้ตัวแปร NEXT_PUBLIC หรือส่งคีย์ในแชต การเซ็นคำขอต้องใช้ค่าจริง ไม่รองรับ placeholder ที่ proxy แทนค่าภายหลัง

1. หยุดอัปโหลดรูปชั่วคราว ใช้ JETEZ_DATA เดียวกับร้าน และรัน `target/debug/jetez sync-r2` เพื่อคัดลอกรูปที่ยังถูกอ้างอิง มีการตรวจเทียบไบต์ ไม่ลบไฟล์ local ถ้าจำนวนเป็นศูนย์ยังไม่ยืนยันการเข้าถึง R2
2. ตั้ง JETEZ_STORAGE=r2 แล้วทดสอบอัปโหลดและเปิดภาพผ่านระบบทดลองก่อนเปิดจริง ถ้าใช้ local ต่อไม่ต้องตั้งค่าชุดนี้
3. Build สำหรับปลายทางด้วย `cargo build --release --locked` แล้วรัน `target/release/jetez serve` หลัง HTTPS reverse proxy ที่ส่ง Host และ Origin ถูกต้อง วาง SQLite บน persistent disk เครื่องเดียว ไม่ใช้หลาย replica หรือ network filesystem
4. ตรวจ /health และเปิดหน้าร้านกับหน้าแอดมิน สำรอง SQLite ด้วยคำสั่ง .backup ของ sqlite3 พร้อมสำรองไฟล์ภาพแยกต่างหาก ทดสอบการกู้คืนก่อนสลับโดเมน เก็บระบบเดิมไว้สำหรับย้อนกลับ
