# Scope — what ships, what does not

The single home for scope. Stages link here; they do not restate it.

The storefront is defined by `../frontend/prototype.html` (RPM Living, Kathmandu): its screens are the spec, its palette and type are the brand. Where the prototype is inconsistent, `decisions.md` records what we follow.

## Ships in v1

- **NPR only**, prices stored in paisa, duties-included wording as the prototype shows.
- Catalogue with the prototype's five categories (helmets, gear, parts, accessories, maintenance), category + price-bracket filters, sort, search.
- Product detail with shell sizes for the helmet (S/M/L/XL) and a colourway line; one quantity selector.
- Session cart for guests; a persistent cart for signed-in customers, absorbing the guest session cart at login (stage 10). Guest checkout stays: orders may exist with no user id.
- Access by user type: guests browse/cart/check out; account pages, wishlist, saved addresses/methods/vehicles and order history are signed-in only, enforced at the route and reflected in the header (stage 10, `_shared/access.md`).
- Checkout in the prototype's three steps: delivery address → delivery method → payment & review.
- **Payments: cash on delivery, eSewa ePay v2, Khalti KPG-2.** No card acquiring, no Stripe.
- Order confirmation page, order detail page, order history.
- Accounts: register/login (customer door at `/login`, admin door at `/admin/login` — stage 13, D14), profile, saved delivery addresses, saved payment methods (display only — no card storage), wishlist, saved motorcycles, order history. Admins are staff, not shoppers: they may browse the storefront read-only, but account pages, cart, wishlist and checkout are refused and any stale admin shopping data is removed at admin login (stage 14, D15).
- Admin: products with images and variants, orders with status and payment method, fulfil/cancel, mark COD collected.
- Admin CMS for the homepage: multiple hero slider slides, editable navigation items, and ordered sections (product rows, category rows, text blocks), seeded to reproduce the current homepage (stage 11, `_shared/cms.md`).
- Email: order confirmation, payment received, admin new-order notice.

## Does not ship in v1

Storing real card numbers or CVV (payment methods are labels/links to wallets, never card data), multiple product images per product, CMS for pages other than the homepage, a free-form page builder or HTML editing in text blocks, reviews, discount codes, real courier rate calculation, refunds through a gateway API (do it in the eSewa/Khalti dashboards), PDF invoices, inventory reservations for abandoned carts, i18n/Nepali language, S3 storage, public API, a "saved motorcycle" compatibility engine (saved bikes are a list, not a fitment filter).

## Adding to scope

A new feature enters here first, as a line under "ships", with the stage that owns it. If no stage owns it, it is not in v1.
