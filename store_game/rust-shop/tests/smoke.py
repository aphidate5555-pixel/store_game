"""Integration checks with a throwaway SQLite database, no network services."""
import http.client
import json
import os
from pathlib import Path
import secrets
import socket
import sqlite3
import subprocess
import tempfile
import time
import unittest
from urllib.parse import urlencode

ROOT = Path(__file__).resolve().parents[1]
BIN = ROOT / "target/debug/jetez"
IMAGE = (ROOT.parent / "public/art/jetez.webp").read_bytes()


class Shop(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.data = Path(self.temp.name)
        self.env = {k: v for k, v in os.environ.items() if not k.startswith(("JETEZ_", "R2_"))}
        self.env["JETEZ_DATA"] = self.temp.name

    def start(self):
        password = secrets.token_urlsafe(24)
        hashed = subprocess.check_output([BIN, "hash-password"], input=password.encode()).decode().strip()
        with socket.socket() as sock:
            sock.bind(("127.0.0.1", 0))
            self.port = sock.getsockname()[1]
        host = f"127.0.0.1:{self.port}"
        self.origin = "http://" + host
        self.cookie = ""
        self.env.update(JETEZ_ADMIN_HASH=hashed, JETEZ_BIND=host)
        proc = subprocess.Popen([BIN, "serve"], env=self.env)
        self.addCleanup(proc.wait, 10)
        self.addCleanup(proc.terminate)
        for _ in range(100):
            try:
                self.request("/health")
                break
            except ConnectionRefusedError:
                time.sleep(.05)
        self.request("/admin", 303)
        self.request("/admin/login", 403, {"password": password}, origin="https://example.invalid")
        self.request("/admin/login", 401, {"password": "incorrect"})
        self.request("/admin/login", 303, {"password": password})
        self.assertIn("จัดการร้าน", self.request("/admin"))

    def request(self, path, status=200, form=None, origin=None):
        client = http.client.HTTPConnection("127.0.0.1", self.port, timeout=10)
        headers = {"Origin": origin or self.origin, "Cookie": self.cookie}
        if isinstance(form, bytes):
            headers["Content-Type"] = "multipart/form-data; boundary=shop-test"
        elif form is not None:
            headers["Content-Type"] = "application/x-www-form-urlencoded"
            form = urlencode(form)
        client.request("GET" if form is None else "POST", path, body=form, headers=headers)
        r = client.getresponse()
        data = r.read()
        client.close()
        self.assertEqual(r.status, status, (path, data[:140]))
        cookie = r.getheader("Set-Cookie")
        if cookie:
            self.assertIn("HttpOnly", cookie)
            self.assertIn("SameSite=Strict", cookie)
            self.cookie = cookie.split(";")[0]
        if r.getheader("Content-Type") == "image/webp":
            return data
        return data.decode()

    def test_store(self):
        self.start()
        self.request("/admin/games", 303, dict(slug="rov", name="ROV", enabled="on"))
        item = dict(code="TEST-1", game="rov", name="ไอดี <test>", description="รายละเอียด",
                    status="available", rank="A", thb=350, lak="", heroes=2, skins=3, visible="on",
                    editing="false")
        self.request("/admin/products", 303, item)
        self.request("/admin/products", 400, item)
        self.assertIn("TEST-1", self.request("/admin/products/TEST-1"))
        self.assertIn("ไอดี &lt;test&gt;", self.request("/products?q=TEST"))
        self.assertNotIn("TEST-1", self.request("/products?min=351"))
        self.assertIn("350 THB", self.request("/products/TEST-1"))
        def upload(image):
            return (b'--shop-test\r\nContent-Disposition: form-data; name="image"; filename="test.webp"\r\n'
                    b'Content-Type: image/webp\r\n\r\n' + image + b'\r\n--shop-test--\r\n')
        self.request("/admin/photos/TEST-1", 422, upload(b"bad"))
        self.request("/admin/photos/TEST-1", 303, upload(IMAGE))
        with sqlite3.connect(self.data / "shop.sqlite") as db:
            full, thumb = db.execute("select image, thumbnail from photos").fetchone()
        self.assertNotEqual(full, thumb)
        self.assertEqual(self.request("/media/" + full)[8:12], b"WEBP")
        self.assertEqual(self.request("/media/" + thumb)[8:12], b"WEBP")
        item.update(editing="true", status="sold", thb=500)
        self.request("/admin/products", 303, item)
        self.assertIn("ขายแล้ว", self.request("/products/TEST-1"))
        self.assertIn("500 THB", self.request("/products/TEST-1"))
        item.pop("visible")
        self.request("/admin/products", 303, item)
        self.request("/products/TEST-1", 404)
        self.request("/media/" + full, 404)
        self.assertNotIn("TEST-1", self.request("/products"))
        self.request("/admin/remove/TEST-1/0", 303, {})
        self.request("/admin/settings", 303, dict(name="Test", maintenance="on", phone="",
                     facebook="", hours="", description="", message="กลับมาพรุ่งนี้"))
        self.assertIn("กลับมาพรุ่งนี้", self.request("/", 503))
        self.request("/products", 503)
        self.request("/admin/logout", 303, {})
        self.request("/admin", 303)

    def test_import(self):
        data = dict(settings=dict(maintenance_mode=False), sections={},
                    games=[dict(id="g", slug="rov", name="ROV", is_enabled=True)],
                    products=[dict(id="p", product_code="AA-1", name="Item", game_id="g",
                                   price_amount=50, currency="LAK", status="available", is_visible=True,
                                   created_at="2026-01-01")],
                    photos=[dict(product_id="p", position=0, full_path="test.webp")])
        (self.data / "shop.json").write_text(json.dumps([{"shop": data}]))
        cmd = [BIN, "import", self.temp.name]
        self.assertNotEqual(subprocess.run(cmd, env=self.env, capture_output=True).returncode, 0)
        (self.data / "product-media").mkdir()
        (self.data / "product-media/test.webp").write_bytes(IMAGE)
        subprocess.run(cmd, env=self.env, check=True)
        self.assertNotEqual(subprocess.run(cmd, env=self.env, capture_output=True).returncode, 0)
        with sqlite3.connect(self.data / "shop.sqlite") as db:
            self.assertEqual(db.execute("select code,thb,lak from catalog").fetchall(), [("AA-1", None, 50)])
            self.assertEqual(db.execute("select count(*) from photos").fetchone(), (1,))


if __name__ == "__main__":
    unittest.main()
