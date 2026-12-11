import { Head, Link, router, usePage } from '@inertiajs/react';

import StoreLayout from '../components/StoreLayout';
import { formatNpr } from '../lib/money';
import type { CartView } from '../lib/types';

export default function Cart({ cart }: { cart: CartView }) {
    const { props } = usePage<{ auth_user: { is_admin: boolean } | null }>();
    // Stage 14 (D15): admins never see this page (the route guard
    // redirects them), but the wishlist link stays customer-only too.
    const isAdmin = Boolean(props.auth_user?.is_admin);
    const changeQuantity = (index: number, quantity: number) => {
        router.patch(`/cart/items/${index}`, { quantity }, { preserveScroll: true });
    };

    const remove = (index: number) => {
        router.delete(`/cart/items/${index}`, { preserveScroll: true });
    };

    if (cart.lines.length === 0) {
        return (
            <StoreLayout>
                <Head title="Cart — RPM LIVING" />

                <div className="flex w-full flex-col items-center justify-center px-5 py-16 text-center md:px-10 lg:px-16">
                    <div className="mb-6 flex h-24 w-24 items-center justify-center rounded-full bg-surface-container">
                        <span className="material-symbols-outlined text-4xl text-outline">shopping_bag</span>
                    </div>
                    <h1 className="font-space mb-2 text-3xl font-medium tracking-tight uppercase">
                        Your Cart Is Currently Empty
                    </h1>
                    <p className="mb-8 max-w-md text-sm text-on-surface-variant">
                        You have not selected any protective equipment or components yet.
                    </p>
                    <div className="flex gap-4">
                        <Link
                            href="/shop"
                            className="font-space bg-primary px-8 py-3 text-xs tracking-widest text-white uppercase transition-colors hover:bg-secondary"
                        >
                            Explore Catalogue
                        </Link>
                        {!isAdmin && (
                            <Link
                                href="/account/wishlist"
                                title="Wishlist arrives in stage 08"
                                className="font-space bg-surface-container px-8 py-3 text-xs tracking-widest text-on-surface uppercase transition-colors hover:bg-surface-container-high"
                            >
                                View Saved Wishlist
                            </Link>
                        )}
                    </div>
                </div>
            </StoreLayout>
        );
    }

    return (
        <StoreLayout>
            <Head title="Cart — RPM LIVING" />

            <div className="w-full px-5 py-12 md:px-10 lg:px-16">
                <div className="mb-8 flex flex-col justify-between border-b border-surface-variant pb-4 md:flex-row md:items-baseline">
                    <h1 className="font-space text-3xl font-medium tracking-tight uppercase">
                        Shopping Cart ({cart.lines.length} Items)
                    </h1>
                    <span className="font-mono text-xs text-on-surface-variant">Kathmandu / Secure Checkout</span>
                </div>

                {cart.notices.length > 0 && (
                    <ul className="mb-6 space-y-1 border border-surface-variant bg-surface-container-low p-4 text-sm text-on-surface-variant">
                        {cart.notices.map((notice) => (
                            <li key={notice}>{notice}</li>
                        ))}
                    </ul>
                )}

                <div className="grid grid-cols-1 items-start gap-10 lg:grid-cols-12">
                    <div className="flex flex-col gap-6 lg:col-span-7">
                        {cart.lines.map((line) => (
                            <div
                                key={`${line.product_id}-${line.variant_id ?? 'none'}`}
                                className="flex items-center justify-between gap-4 border border-surface-variant bg-surface-container-lowest p-4"
                            >
                                <div className="flex items-center gap-4">
                                    <img
                                        src={line.image_url}
                                        alt={line.name}
                                        className="h-20 w-20 bg-surface-container object-cover"
                                    />
                                    <div>
                                        <Link
                                            href={`/product/${line.slug}`}
                                            className="font-space text-base font-medium uppercase hover:text-secondary"
                                        >
                                            {line.name}
                                        </Link>
                                        <p className="mt-0.5 text-xs text-on-surface-variant">
                                            {line.size ? `Size ${line.size}` : 'Standard fit'}
                                        </p>
                                        <span className="font-space mt-1 block text-xs font-bold text-on-surface">
                                            {formatNpr(line.unit_price_paisa)}
                                        </span>
                                    </div>
                                </div>

                                <div className="flex items-center gap-4">
                                    <div className="flex items-center bg-surface-container-low px-2 py-1">
                                        <button
                                            type="button"
                                            onClick={() => changeQuantity(line.index, line.quantity - 1)}
                                            disabled={line.quantity <= 1}
                                            className="p-1 disabled:cursor-not-allowed disabled:opacity-40"
                                        >
                                            <span className="material-symbols-outlined text-xs">remove</span>
                                        </button>
                                        <span className="font-mono px-2 text-xs">{line.quantity}</span>
                                        <button
                                            type="button"
                                            onClick={() => changeQuantity(line.index, line.quantity + 1)}
                                            disabled={line.quantity >= line.stock}
                                            title={
                                                line.quantity >= line.stock
                                                    ? `Only ${line.stock} left in stock`
                                                    : undefined
                                            }
                                            className="p-1 disabled:cursor-not-allowed disabled:opacity-40"
                                        >
                                            <span className="material-symbols-outlined text-xs">add</span>
                                        </button>
                                    </div>
                                    <button
                                        type="button"
                                        onClick={() => remove(line.index)}
                                        className="font-space text-xs text-on-surface-variant uppercase hover:text-error"
                                    >
                                        Remove
                                    </button>
                                </div>
                            </div>
                        ))}
                    </div>

                    <aside className="space-y-6 border border-surface-variant bg-surface-container-lowest p-6 lg:col-span-5">
                        <h2 className="font-space border-b border-surface-variant pb-2 text-lg font-medium uppercase">
                            Order Summary
                        </h2>

                        <div className="font-mono space-y-2 text-sm">
                            <div className="flex justify-between">
                                <span>Subtotal</span>
                                <span>{formatNpr(cart.subtotal_paisa)}</span>
                            </div>
                            <div className="flex justify-between text-secondary">
                                <span>Valley Dispatch</span>
                                <span>{cart.shipping_paisa === 0 ? 'FREE' : formatNpr(cart.shipping_paisa)}</span>
                            </div>
                            <div className="font-space flex justify-between border-t border-surface-variant pt-4 text-lg font-bold">
                                <span>Total</span>
                                <span>{formatNpr(cart.total_paisa)}</span>
                            </div>
                        </div>

                        <div>
                            <label htmlFor="promo" className="font-space text-[10px] text-on-surface-variant uppercase">
                                Promo Code
                            </label>
                            <input
                                id="promo"
                                type="text"
                                disabled
                                placeholder="Not enabled in v1"
                                className="mt-1 w-full border border-surface-variant bg-surface-container-low px-3 py-2 text-sm disabled:cursor-not-allowed"
                            />
                            <p className="mt-1 text-xs text-on-surface-variant">
                                Discount codes are not part of this release.
                            </p>
                        </div>

                        <Link
                            href="/checkout/delivery"
                            className="font-space block w-full bg-primary py-4 text-center text-xs tracking-widest text-white uppercase transition-colors hover:bg-secondary"
                        >
                            Proceed to Checkout
                        </Link>
                    </aside>
                </div>
            </div>
        </StoreLayout>
    );
}
