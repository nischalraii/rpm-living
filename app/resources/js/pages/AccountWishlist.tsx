import { Head, Link, router } from '@inertiajs/react';

import AccountLayout from '../components/AccountLayout';
import { formatNpr } from '../lib/money';

interface WishlistItem {
    product_id: number;
    name: string;
    slug: string;
    image_url: string;
    price_paisa: number;
    available: boolean;
}

export default function AccountWishlist({ items }: { items: WishlistItem[] }) {
    const move = (productId: number) => {
        router.post(`/account/wishlist/${productId}/move`);
    };

    const remove = (productId: number) => {
        router.post(`/account/wishlist/${productId}/remove`, {}, { preserveScroll: true });
    };

    return (
        <AccountLayout active="wishlist">
            <Head title="Wishlist — RPM LIVING" />

            <div className="flex flex-wrap items-end justify-between gap-4 border-b border-surface-variant pb-4">
                <div>
                    <span className="font-space text-[10px] font-semibold tracking-widest text-secondary uppercase">
                        Account
                    </span>
                    <h1 className="font-space text-3xl font-medium tracking-tight uppercase">Wishlist</h1>
                </div>
                <span className="font-mono text-xs text-on-surface-variant">{items.length} saved</span>
            </div>

            <div className="mt-6 space-y-4">
                {items.map((item) => (
                    <article
                        key={item.product_id}
                        className="flex flex-col gap-4 border border-surface-variant bg-surface-container-lowest p-4 sm:flex-row sm:items-center"
                    >
                        <img
                            src={item.image_url}
                            alt={item.name}
                            className="h-24 w-24 shrink-0 bg-surface-container object-cover"
                        />
                        <div className="min-w-0 flex-1">
                            <Link
                                href={`/product/${item.slug}`}
                                className="font-space text-sm font-medium uppercase hover:underline"
                            >
                                {item.name}
                            </Link>
                            <p className="font-space mt-1 text-sm font-bold">{formatNpr(item.price_paisa)}</p>
                            <p
                                className={`font-mono mt-1 text-xs ${item.available ? 'text-emerald-700' : 'text-on-surface-variant'}`}
                            >
                                {item.available ? '● In stock' : '● Out of stock'}
                            </p>
                        </div>
                        <div className="flex shrink-0 items-center gap-4 text-[10px]">
                            <button
                                type="button"
                                onClick={() => move(item.product_id)}
                                disabled={!item.available}
                                className="font-space bg-primary px-4 py-2.5 tracking-widest text-white uppercase hover:bg-secondary disabled:cursor-not-allowed disabled:opacity-40"
                            >
                                Move to Cart
                            </button>
                            <button
                                type="button"
                                onClick={() => remove(item.product_id)}
                                className="font-space tracking-widest text-error uppercase hover:underline"
                            >
                                Remove
                            </button>
                        </div>
                    </article>
                ))}

                {items.length === 0 && (
                    <div className="border border-surface-variant bg-surface-container-lowest p-12 text-center">
                        <span className="material-symbols-outlined text-4xl text-outline">favorite</span>
                        <h2 className="font-space mt-3 text-lg font-medium uppercase">Your wishlist is empty</h2>
                        <p className="mt-1 text-sm text-on-surface-variant">
                            Tap the heart on any product to save it here.
                        </p>
                        <Link
                            href="/shop"
                            className="font-space mt-4 inline-block bg-primary px-6 py-2.5 text-xs tracking-widest text-white uppercase"
                        >
                            Browse the Shop
                        </Link>
                    </div>
                )}
            </div>
        </AccountLayout>
    );
}
