export interface ProductCard {
    id: number;
    slug: string;
    name: string;
    category: string;
    price_paisa: number;
    image_url: string;
    image_srcset: string | null;
    image_webp_srcset: string | null;
    image_portrait_url: string | null;
    image_portrait_srcset: string | null;
    image_portrait_webp_srcset: string | null;
}

export interface CategoryTile {
    name: string;
    href: string;
    image_url: string;
    image_srcset: string | null;
    image_webp_srcset: string | null;
    category: string | null;
}

export interface NavItem {
    label: string;
    url: string;
}

export interface HeroSlide {
    id: number;
    eyebrow: string | null;
    title: string;
    subtitle: string | null;
    cta_label: string | null;
    cta_url: string | null;
    image_url: string;
    image_srcset: string | null;
    image_webp_srcset: string | null;
}

export type HomeSectionKind = 'product_row' | 'category_row' | 'text_block';

export interface HomeSection {
    kind: HomeSectionKind;
    title: string | null;
    eyebrow: string | null;
    cta_label: string | null;
    cta_url: string | null;
    text: string | null;
    products: ProductCard[];
    category_tiles: CategoryTile[];
}

export interface VariantView {
    id: number;
    size: string;
    stock: number;
}

export interface ShopFilters {
    category: string | null;
    price: string | null;
    sort: string;
    q: string | null;
}

export interface CartLineView {
    index: number;
    product_id: number;
    variant_id: number | null;
    name: string;
    slug: string;
    size: string | null;
    image_url: string;
    unit_price_paisa: number;
    quantity: number;
    stock: number;
    line_total_paisa: number;
}

export interface CartView {
    lines: CartLineView[];
    item_count: number;
    subtotal_paisa: number;
    shipping_paisa: number;
    total_paisa: number;
    notices: string[];
}

export type DeliveryMethod = 'standard' | 'express';

export interface Delivery {
    label: string;
    recipient: string;
    email: string;
    phone: string;
    address_line: string;
    city: string;
    zone: string;
    postal_code: string | null;
    delivery_method: DeliveryMethod;
}

export interface SavedAddress {
    id: number;
    label: string;
    recipient: string;
    phone: string;
    address_line: string;
    city: string;
    zone: string;
    postal_code: string | null;
    is_default: boolean;
}

export interface AccountPrefill {
    name: string;
    email: string;
    phone: string | null;
}

export interface Totals {
    subtotal_paisa: number;
    shipping_paisa: number;
    total_paisa: number;
}

export interface ShippingRates {
    standard_paisa: number;
    express_paisa: number;
    free_threshold_paisa: number;
}

export interface OrderReceipt {
    number: string;
    total_paisa: number;
    payment_method: 'cod' | 'esewa' | 'khalti';
    status: string;
}
