CREATE TABLE settings (
 id INTEGER PRIMARY KEY CHECK (id=1),
 name TEXT NOT NULL CHECK(length(name) BETWEEN 1 AND 80),
 description TEXT NOT NULL DEFAULT '',
 phone TEXT NOT NULL DEFAULT '' CHECK(phone='' OR (length(phone) BETWEEN 8 AND 15 AND phone NOT GLOB '*[^0-9]*')),
 facebook TEXT NOT NULL DEFAULT '',
 hours TEXT NOT NULL DEFAULT '',
 maintenance BOOLEAN NOT NULL DEFAULT 0,
 message TEXT NOT NULL DEFAULT '',
 logo TEXT, banner TEXT,
 sections TEXT NOT NULL DEFAULT '{}'
);
INSERT INTO settings(id,name,description,facebook) VALUES
 (1,'JetEz ShopVtwo','เลือกไอดีเกมที่ชอบ แล้วส่งรหัสสินค้าให้ร้านทาง WhatsApp','https://www.facebook.com/profile.php?id=61596093682188');

CREATE TABLE games (
 slug TEXT PRIMARY KEY NOT NULL CHECK(length(slug) BETWEEN 1 AND 80 AND slug NOT GLOB '*[^a-z0-9-]*'),
 name TEXT NOT NULL CHECK(length(name) BETWEEN 1 AND 80),
 enabled BOOLEAN NOT NULL, position INTEGER NOT NULL DEFAULT 0, image TEXT
);
CREATE TABLE products (
 code TEXT PRIMARY KEY NOT NULL COLLATE NOCASE CHECK(length(code) BETWEEN 2 AND 32 AND code NOT GLOB '*[^a-zA-Z0-9-]*'),
 game TEXT NOT NULL REFERENCES games(slug),
 name TEXT NOT NULL CHECK(length(name) BETWEEN 1 AND 120),
 description TEXT NOT NULL DEFAULT '' CHECK(length(description)<=2000),
 thb INTEGER CHECK(thb>=0), lak INTEGER CHECK(lak>=0),
 status TEXT NOT NULL CHECK(status IN ('available','reserved','sold')),
 visible BOOLEAN NOT NULL, featured BOOLEAN NOT NULL,
 rank TEXT NOT NULL DEFAULT '', heroes INTEGER NOT NULL DEFAULT 0 CHECK(heroes>=0),
 skins INTEGER NOT NULL DEFAULT 0 CHECK(skins>=0), binding TEXT NOT NULL DEFAULT '',
 created TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
 CHECK(thb IS NOT NULL OR lak IS NOT NULL)
);
CREATE INDEX products_game ON products(game, visible, status);
CREATE INDEX products_latest ON products(visible, created DESC);
CREATE TABLE photos (
 code TEXT NOT NULL COLLATE NOCASE REFERENCES products(code) ON DELETE CASCADE,
 position INTEGER NOT NULL CHECK(position>=0),
 image TEXT NOT NULL UNIQUE, thumbnail TEXT NOT NULL UNIQUE,
 PRIMARY KEY(code,position)
);
CREATE VIEW catalog AS SELECT p.*,g.name AS game_name,
 (SELECT thumbnail FROM photos WHERE code=p.code ORDER BY position LIMIT 1) AS cover
 FROM products p JOIN games g ON g.slug=p.game WHERE p.visible AND g.enabled;
