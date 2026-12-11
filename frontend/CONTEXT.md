# frontend — the design source of truth

One job: hold the supplied prototype, its assets and the generated catalogue. Nothing here is served to users; the app serves copies.

## What is here

| File | What it is |
|---|---|
| `prototype.html` | the supplied single-file frontend: React 18 UMD + Babel + react-router in one HTML file, Tailwind CDN, 15 screens, static data |
| `assets/images/img-NN.jpg` | the 27 images from the prototype, downloaded; originally ephemeral `lh3.googleusercontent.com/aida-public/…` URLs |
| `assets/images/manifest.json` | original URL → local file |
| `catalogue.json` | generated: 8 products with slug, category, `price_npr`, `price_paisa`, local image, sizes |

## Regenerating

```
python3 -I _tools/extract_catalogue.py
```

Reads `prototype.html` + `manifest.json`, writes `catalogue.json`. Exits non-zero if the product count is not 8 or an image is missing. Never hand-edit `catalogue.json`.

## Capturing screens

The prototype is a `MemoryRouter` pinned to `/`, so opening the file only ever shows Home. Screenshot any screen with:

```
_tools/shot_prototype.sh /shop frontend/shots/proto-shop.png
_tools/shot.sh http://127.0.0.1:8000/shop frontend/shots/shop.png
```

Both use headless Firefox and also write a downscaled `-small.jpg`. `shot_prototype.sh` works on a temporary copy with a different `initialEntries`; `prototype.html` is never edited. `frontend/shots/` holds reference captures, not app assets.

## Screens the prototype defines

Home (`/`), Shop (`/shop`), Product detail (`/product/apex-carbon`), Cart (`/cart`), Checkout delivery → payment (`/checkout/*`), Order confirmed, Account overview, Addresses, Payment methods, Wishlist, Order history, Order detail.

## Rules for porting

- The prototype's markup is the design spec; its **data arrays are placeholders** — the app reads the database.
- Its Tailwind config becomes Tailwind v4 theme tokens in the app, defined once. No CDN.
- Brand: Inter + Space Grotesk, Material Symbols icons, palette centred on `#a1401c` (secondary) over warm off-whites (`#faf9f5` surface).
- Money displays as `NPR 48,500` — grouped thousands, no decimals; stored values are paisa.
- Do not hotlink images: the app serves local copies.
- The prototype is React-in-browser with Babel; the app is TypeScript compiled by Vite. Port components, do not paste JSX with HTML attributes (`class`, `onclick`) or `ReactDOM` UMD globals.

## Known prototype inconsistencies

- Home's featured list prices a "Brembo Radial Brake Caliper Kit" at NPR 52,000; the shop lists a "Brembo CNC Master Cylinder" at 32,500. The shop is authoritative.
- Order screens show fixed sample orders (2 items, NPR 61,000) unrelated to the cart.
- The promo-code field in the cart does nothing. Discounts are out of scope; render it disabled.
- Checkout delivery methods say express is free in one place and NPR 2,700 elsewhere. `decisions.md` records rates as still-open.
- Some product images carry small overlay labels ("Catalogue Shop", "Detail") that belong to the source factory shots, not the design. Do not reproduce them.
