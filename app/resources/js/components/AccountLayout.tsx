import { Link, router, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import StoreLayout from './StoreLayout';

interface SharedProps {
    [key: string]: unknown;
    auth_user: { id: number; name: string; email: string; is_admin: boolean } | null;
    account_status: string | null;
    account_error: string | null;
}

const navigation = [
    { href: '/account', label: 'Profile & Vehicles', key: 'profile' },
    { href: '/account/orders', label: 'Order History', key: 'orders' },
    { href: '/account/addresses', label: 'Saved Addresses', key: 'addresses' },
    { href: '/account/payments', label: 'Payment Methods', key: 'payments' },
    { href: '/account/wishlist', label: 'Wishlist', key: 'wishlist' },
];

export default function AccountLayout({ children, active }: { children: ReactNode; active: string }) {
    const { props } = usePage<SharedProps>();
    const user = props.auth_user;

    return (
        <StoreLayout>
            <div className="w-full px-5 py-12 md:px-10 lg:px-16">
                {props.account_error && (
                    <div className="mb-6 border border-error/30 bg-error-container p-3 text-sm text-on-error-container">
                        {props.account_error}
                    </div>
                )}
                {props.account_status && (
                    <div className="mb-6 border border-secondary/30 bg-surface-container-low p-3 text-sm">
                        {props.account_status}
                    </div>
                )}

                <div className="grid grid-cols-1 gap-10 lg:grid-cols-12">
                    <aside className="flex flex-col gap-6 lg:col-span-4 xl:col-span-3">
                        <div className="relative border border-surface-variant bg-surface-container-lowest p-6">
                            <div className="absolute top-0 left-0 h-full w-1 bg-primary" />
                            <span className="font-space text-[10px] tracking-widest text-on-surface-variant uppercase">
                                Customer Record
                            </span>
                            <h2 className="font-space mt-1 text-lg font-medium uppercase">{user?.name ?? 'Account'}</h2>
                            <p className="mt-2 truncate font-mono text-xs text-on-surface-variant">{user?.email}</p>
                        </div>

                        <nav className="flex flex-col border border-surface-variant bg-surface-container-lowest">
                            {navigation.map((item, index) => (
                                <Link
                                    key={item.key}
                                    href={item.href}
                                    className={`flex items-center justify-between border-b border-surface-variant p-4 last:border-0 ${
                                        active === item.key
                                            ? 'bg-primary text-white'
                                            : 'text-on-surface hover:bg-surface-container-low'
                                    }`}
                                >
                                    <span className="font-space text-[11px] tracking-widest uppercase">
                                        {String(index + 1).padStart(2, '0')} {item.label}
                                    </span>
                                    <span className="material-symbols-outlined text-[16px]">
                                        {active === item.key ? 'arrow_forward' : 'chevron_right'}
                                    </span>
                                </Link>
                            ))}
                            <Link
                                href="/shop"
                                className="font-space p-4 text-[10px] tracking-widest text-secondary uppercase hover:underline"
                            >
                                ← Continue Shopping
                            </Link>
                            <button
                                type="button"
                                onClick={() => router.post('/logout')}
                                className="font-space flex items-center justify-between border-t border-surface-variant p-4 text-[11px] tracking-widest text-error uppercase transition-colors hover:bg-surface-container-low"
                            >
                                <span>Log out</span>
                                <span className="material-symbols-outlined text-[16px]">logout</span>
                            </button>
                        </nav>
                    </aside>

                    <div className="min-w-0 lg:col-span-8 xl:col-span-9">{children}</div>
                </div>
            </div>
        </StoreLayout>
    );
}
