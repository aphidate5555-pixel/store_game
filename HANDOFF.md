# JetEz ShopVtwo — ส่งต่องาน

สาขา `feat/jetez-rust` เก็บเว็บ Next.js เดิมใน store_game และระบบใหม่ใน [store_game/rust-shop](store_game/rust-shop/README.md)
ยังไม่ merge เข้า main และยังไม่สลับโดเมนหรือปิด Supabase

## รันต่อ

จาก store_game/rust-shop ใช้ Rust 1.88+ และ C toolchain
เครื่อง Cloud เดิมติดตั้งชั่วคราวใน /tmp ถ้า /tmp/cargo/bin/cargo ยังมีอยู่ ให้ใช้คำสั่งนี้ก่อน

```bash
export CARGO_HOME=/tmp/cargo RUSTUP_HOME=/tmp/rustup PATH="/tmp/cargo/bin:$PATH"
```

- `cargo run --locked -- demo` เปิดข้อมูลตัวอย่างแยกใน data/demo
- `cargo run --locked -- serve` เปิด SQLite ของร้าน พอร์ต 3080 ค่าเริ่มต้น ใช้ JETEZ_BIND=0.0.0.0:3080 ถ้าใช้กับ Cloud preview
- ถ้า checkout ใหม่จะไม่มี data/shop.sqlite หรือ data/export/ ต้องนำเข้าหรือกู้จาก backup เอง อย่าใช้ฐานเปล่าแทนข้อมูลจริง
- `cargo build --locked && cargo test --locked && python3 tests/smoke.py` ตรวจการเก็บรูป การย้ายข้อมูล และการทำงานผ่าน HTTP ด้วยฐานชั่วคราว

## ยืนยันแล้ว

- Rust, Axum, Leptos SSR, SQLx + SQLite, อัปโหลดรูปเป็น WebP, หน้าแอดมินแบบบัญชีเดียว รูปในเครื่องเป็นค่าเริ่มต้น
- อ่าน Supabase ผ่าน public API แล้วนำเข้าสำเนาใน Cloud เทียบรหัส ชื่อ หมวด สองสกุลราคา และสถานะ 14 รายการจาก 4 เกม พร้อมขาย 11 ขายแล้ว 3 ไม่มีแถว product_images ในสิทธิ์นี้ สำเนาเป็นข้อมูลครั้งเดียว ไม่ได้เขียนกลับต้นทาง
- ทดสอบ Chromium ที่ 320, 390, 1024, 1440 px ทั้งข้อมูลจำลองและสำเนาสาธารณะ รวมถึงตัวกรองและหน้าสินค้า
- ทดสอบผู้ดูแลด้วยฐานชั่วคราว ล็อกอิน บันทึกราคา หมวด สถานะ ซ่อนรายการ ปิดปรับปรุง อัปโหลดและนำรูปออก ออกจากระบบ ป้องกัน POST ข้าม origin และปฏิเสธการนำเข้าซ้ำ
- ทดสอบการ sync รูปกับ object store ในหน่วยความจำ ยังไม่ทดสอบ bucket จริง

## งานต่อไปตามลำดับ

1. เจ้าของร้านตรวจรายการเทียบ Table Editor รวมทั้งรายการซ่อนและเกมปิดขาย ถ้าต้องการทั้งหมด ให้ใช้ export.sql แล้ว import ลง JETEZ_DATA ใหม่ ตรวจรูปและข้อมูลก่อนสลับ ห้ามลบฐานเดิม ระวังข้อมูลทดสอบที่อาจมีอยู่ใน Supabase
2. ตั้ง JETEZ_ADMIN_HASH และ JETEZ_ORIGIN ในระบบปลายทาง ตั้งเบอร์ WhatsApp ใน /admin และตรวจ URL Facebook ก่อนเปิดขาย ปัจจุบันยังไม่มีเบอร์ในข้อมูลสาธารณะและปิดล็อกอินไว้เมื่อไม่มี hash
3. ถ้าจะใช้ R2 ตั้ง bucket ส่วนตัวและคีย์ใน secret manager ตามคู่มือ ทดสอบอัปโหลดจริงและสิทธิ์การอ่าน ห้าม commit คีย์หรือไฟล์ข้อมูล
4. ตรวจความครบถ้วนของระบบเดิมที่ยังไม่ได้ย้าย เช่น เครื่องมือแก้ธีมทุกตัว สิทธิ์แอดมินหลายบัญชี และ sitemap จากนั้นทดสอบ release build, HTTPS, backup/restore บนเครื่องที่จะใช้จริงก่อนสลับ traffic
