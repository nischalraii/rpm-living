#!/usr/bin/env python3
"""Regenerate frontend/catalogue.json from frontend/prototype.html.

Prices in the prototype are whole rupees. This writes both `price_npr` (what
the prototype shows) and `price_paisa` (NPR * 100), which is what the database
stores. Run from the workspace root:

    python3 -I _tools/extract_catalogue.py
"""

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PROTOTYPE = ROOT / "frontend" / "prototype.html"
MANIFEST = ROOT / "frontend" / "assets" / "images" / "manifest.json"
OUT = ROOT / "frontend" / "catalogue.json"

SLUG = {
    "Apex Carbon Helmet": "apex-carbon",
    "Heritage Waxed Riding Jacket": "heritage-waxed-riding-jacket",
    "Akrapovič Slip-On Exhaust — KTM 390": "akrapovic-slip-on-exhaust-ktm-390",
    "Brembo CNC Master Cylinder": "brembo-cnc-master-cylinder",
    "Kevlar Moto Riding Gloves": "kevlar-moto-riding-gloves",
    "Öhlins Rear Monoshock — RE 650": "ohlins-rear-monoshock-re-650",
    "Biltwell Moto 2.0 Goggles": "biltwell-moto-2-0-goggles",
    "Motul 300V Factory Line 15W50 (4L)": "motul-300v-factory-line-15w50-4l",
}

# Only the helmet advertises shell sizes and colourways in the prototype.
VARIANTS = {
    "Apex Carbon Helmet": {
        "sizes": ["S", "M", "L", "XL"],
        "colors": ["Matte Carbon / Tan Leather"],
    },
}


def main() -> None:
    html = PROTOTYPE.read_text(encoding="utf-8")
    images = json.loads(MANIFEST.read_text(encoding="utf-8"))

    row = re.compile(
        r'\{\s*id:\s*(\d+),\s*title:\s*"([^"]+)",\s*price:\s*(\d+),'
        r'\s*category:\s*"([^"]+)",\s*img:\s*"([^"]+)"\s*\}'
    )
    products = []
    for pid, title, price, category, img in row.findall(html):
        products.append(
            {
                "id": int(pid),
                "slug": SLUG.get(title, re.sub(r"[^a-z0-9]+", "-", title.lower()).strip("-")),
                "name": title,
                "category": category,
                "price_npr": int(price),
                "price_paisa": int(price) * 100,
                "image": images.get(img, ""),
                "variants": VARIANTS.get(title, {"sizes": [], "colors": []}),
            }
        )

    if len(products) != 8:
        raise SystemExit(f"expected 8 products, parsed {len(products)}")

    missing = [p["name"] for p in products if not p["image"]]
    if missing:
        raise SystemExit(f"no local image for: {missing}")

    CATEGORIES = ["helmets", "gear", "parts", "accessories", "maintenance"]
    OUT.write_text(
        json.dumps(
            {"currency": "NPR", "price_minor_unit": "paisa", "categories": CATEGORIES, "products": products},
            indent=2,
            ensure_ascii=False,
        )
        + "\n",
        encoding="utf-8",
    )
    print(f"wrote {OUT.relative_to(ROOT)} with {len(products)} products")


if __name__ == "__main__":
    main()
