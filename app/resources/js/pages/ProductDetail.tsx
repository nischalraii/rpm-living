import { Head, Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import ResponsiveImage from '../components/ResponsiveImage';
import StoreLayout from '../components/StoreLayout';
import { formatNpr } from '../lib/money';
import type { ProductCard, VariantView } from '../lib/types';

interface Props {
    product: ProductCard;
    description: string;
    stock: number;
    variants: VariantView[];
    is_wishlisted: boolean;
}

const CATEGORY_LABELS: Record<string, string> = {
    helmets: 'Helmets',
    gear: 'Riding Gear',
    parts: 'Parts',
    accessories: 'Accessories',
    maintenance: 'Maintenance',
};

export default function ProductDetail({ product, description, stock, variants, is_wishlisted }: Props) {
    const { props } = usePage<{ auth_user: { id: number; is_admin: boolean } | null }>();
    // Stage 14 (D15): admins browse read-only — no wishlist heart, no
    // Add to Cart (the server refuses those writes anyway).
    const isAdmin = Boolean(props.auth_user?.is_admin);
    const signedIn = Boolean(props.auth_user) && !isAdmin;
    const [wishlisted, setWishlisted] = useState(is_wishlisted);
    const [quantity, setQuantity] = useState(1);
    const [selectedSize, setSelectedSize] = useState(
        variants.find((variant) => variant.size === 'M')?.size ?? variants[0]?.size,
    );
    const [added, setAdded] = useState(false);

    const selectedVariant = variants.find((variant) => variant.size === selectedSize);
    const available = selectedVariant ? selectedVariant.stock : stock;
    const canAdd = available > 0;

    const addToCart = () => {
        router.post(
            '/cart/items',
            {
                product_id: product.id,
                variant_id: selectedVariant?.id ?? null,
                quantity,
            },
            {
                preserveScroll: true,
                onSuccess: () => {
                    setAdded(true);
                    setTimeout(() => setAdded(false), 2000);
                },
            },
        );
    };
    const toggleWishlist = () => {
        router.post(
            `/account/wishlist/${product.id}`,
            {},
            {
                preserveScroll: true,
                onSuccess: () => setWishlisted((current) => !current),
            },
        );
    };
    const categoryLabel = CATEGORY_LABELS[product.category] ?? product.category;

    return (
        <StoreLayout>
            <Head title={`${product.name} — RPM LIVING`} />

            <div className="w-full px-5 py-4 md:px-10 lg:px-16">
                <nav className="font-space flex items-center gap-2 text-xs text-on-surface-variant uppercase">
                    <Link href="/shop" className="hover:text-on-surface">
                        Shop
                    </Link>
                    <span>/</span>
                    <Link href={`/shop?category=${product.category}`} className="hover:text-on-surface">
                        {categoryLabel}
                    </Link>
                    <span>/</span>
                    <span className="font-semibold text-on-surface">{product.name}</span>
                </nav>
            </div>

            <div className="w-full px-5 pb-20 md:px-10 lg:px-16">
                <div className="flex flex-col items-start gap-12 lg:flex-row">
                    <div className="flex w-full flex-col gap-4 lg:w-[58%]">
                        <div className="relative aspect-[4/3] w-full overflow-hidden bg-surface-container-low">
                            <ResponsiveImage
                                src={product.image_url}
                                srcSet={product.image_srcset}
                                webpSrcSet={product.image_webp_srcset}
                                sizes="(max-width: 1023px) 100vw, 58vw"
                                alt={product.name}
                                className="h-full w-full object-cover"
                                loading="eager"
                                fetchPriority="high"
                            />
                            <div className="font-mono absolute top-4 left-4 bg-surface/80 px-3 py-1 text-xs uppercase backdrop-blur-sm">
                                Kathmandu Studio / {categoryLabel}
                            </div>
                        </div>
                    </div>

                    <div className="flex w-full flex-col gap-6 lg:sticky lg:top-24 lg:w-[42%]">
                        <div className="flex flex-col gap-2 border border-surface-variant bg-surface-container-lowest p-6">
                            <span className="font-space text-[10px] font-semibold tracking-widest text-secondary uppercase">
                                Edition 01 / Heritage Performance
                            </span>
                            <h1 className="font-space text-3xl font-medium tracking-tight uppercase">{product.name}</h1>
                            <span className="font-space mt-1 text-2xl font-bold">{formatNpr(product.price_paisa)}</span>
                            <p className="mt-2 text-sm leading-relaxed text-on-surface-variant">{description}</p>
                        </div>

                        <div className="flex flex-col gap-6 border border-surface-variant bg-surface-container-lowest p-6">
                            {variants.length > 0 && (
                                <div>
                                    <span className="font-space mb-2 block text-[10px] text-on-surface-variant uppercase">
                                        Shell Size
                                    </span>
                                    <div className="grid grid-cols-4 gap-2">
                                        {variants.map((variant) => (
                                            <button
                                                key={variant.id}
                                                type="button"
                                                onClick={() => setSelectedSize(variant.size)}
                                                disabled={variant.stock === 0}
                                                className={`font-space py-3 text-xs uppercase ${
                                                    selectedSize === variant.size
                                                        ? 'bg-primary font-bold text-white'
                                                        : 'bg-surface-container-low text-on-surface hover:bg-surface-variant'
                                                } disabled:cursor-not-allowed disabled:opacity-40`}
                                            >
                                                {variant.size}
                                            </button>
                                        ))}
                                    </div>
                                </div>
                            )}

                            <div className="flex items-center gap-3">
                                {!isAdmin && (
                                    <>
                                        <div className="flex items-center bg-surface-container-low px-2 py-1">
                                            <button
                                                type="button"
                                                onClick={() => setQuantity(Math.max(1, quantity - 1))}
                                                className="p-2"
                                            >
                                                <span className="material-symbols-outlined text-sm">remove</span>
                                            </button>
                                            <span className="font-mono px-4 text-sm font-bold">{quantity}</span>
                                            <button
                                                type="button"
                                                onClick={() => setQuantity(quantity + 1)}
                                                className="p-2"
                                            >
                                                <span className="material-symbols-outlined text-sm">add</span>
                                            </button>
                                        </div>

                                        <button
                                            type="button"
                                            onClick={addToCart}
                                            disabled={!canAdd}
                                            className={`font-space flex-1 py-4 text-xs tracking-widest text-white uppercase transition-colors disabled:cursor-not-allowed ${
                                                added ? 'bg-emerald-600' : 'bg-primary hover:bg-secondary'
                                            }`}
                                        >
                                            {added
                                                ? 'Added to Cart'
                                                : `Add to Cart — ${formatNpr(product.price_paisa * quantity)}`}
                                        </button>
                                    </>
                                )}
                            </div>

                            <div className="flex items-center justify-between pt-2 text-xs">
                                {isAdmin ? (
                                    <span className="font-space uppercase text-on-surface-variant">
                                        Admin view — read-only
                                    </span>
                                ) : signedIn ? (
                                    <button
                                        type="button"
                                        onClick={toggleWishlist}
                                        className={`font-space flex items-center gap-1.5 uppercase transition-colors ${
                                            wishlisted
                                                ? 'text-secondary'
                                                : 'text-on-surface-variant hover:text-on-surface'
                                        }`}
                                    >
                                        <span
                                            className="material-symbols-outlined text-base"
                                            style={wishlisted ? { fontVariationSettings: "'FILL' 1" } : undefined}
                                        >
                                            favorite
                                        </span>
                                        <span>{wishlisted ? 'Saved to Wishlist' : 'Save to Wishlist'}</span>
                                    </button>
                                ) : (
                                    <Link
                                        href="/login"
                                        className="font-space flex items-center gap-1.5 text-on-surface-variant uppercase hover:text-on-surface"
                                    >
                                        <span className="material-symbols-outlined text-base">favorite</span>
                                        <span>Sign in to Save</span>
                                    </Link>
                                )}
                                {canAdd ? (
                                    <span className="font-mono text-emerald-700">● In Stock • Dispatch 24h</span>
                                ) : (
                                    <span className="font-mono text-on-surface-variant">● Out of Stock</span>
                                )}
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </StoreLayout>
    );
}
