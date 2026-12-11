import { Link, router, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import type { NavItem } from '../lib/types';

interface AuthUser {
    id: number;
    name: string;
    email: string;
    is_admin: boolean;
}

export default function Header() {
    const { url, props } = usePage<{
        cart_count: number;
        wishlist_count: number;
        auth_user: AuthUser | null;
        nav_items: NavItem[];
    }>();
    const cartCount = props.cart_count ?? 0;
    const wishlistCount = props.wishlist_count ?? 0;
    const authUser = props.auth_user ?? null;
    // Stage 14 (D15): admins are staff, not shoppers — the header offers
    // the dashboard instead of the customer buying chrome.
    const isAdmin = Boolean(authUser?.is_admin);
    const navItems = props.nav_items ?? [];
    const path = url.split('?')[0] ?? '/';

    const navLink = (active: boolean) =>
        `transition-colors hover:text-on-surface ${
            active ? 'text-on-surface font-semibold underline underline-offset-4' : 'text-on-surface-variant'
        }`;

    const logout = () => {
        router.post('/logout');
    };

    // The account menu opens on hover (desktop) and on click/tap, so
    // Log out is reachable on touch too — not hover-only (stage 13).
    const [accountOpen, setAccountOpen] = useState(false);
    useEffect(() => {
        setAccountOpen(false);
    }, [path]);

    return (
        <header className="fixed top-0 right-0 left-0 z-50 w-full border-b border-[#E5E3DD] bg-[#F7F6F2]">
            <div className="flex h-16 w-full items-center justify-between px-5 md:px-10 lg:px-16">
                <div className="flex items-center gap-3">
                    <Link
                        href="/"
                        className="font-space text-lg font-medium tracking-tight text-on-surface uppercase transition-colors hover:text-secondary"
                    >
                        RPM LIVING
                    </Link>
                </div>

                <nav className="font-space hidden items-center gap-8 text-[11px] tracking-widest uppercase md:flex">
                    {navItems.map((item) => (
                        <Link key={item.label + item.url} href={item.url} className={navLink(item.url === path)}>
                            {item.label}
                        </Link>
                    ))}
                </nav>

                <div className="font-space flex items-center gap-6 text-[11px] tracking-widest uppercase">
                    <Link
                        href="/shop?focus=search"
                        className="hidden text-on-surface-variant transition-colors hover:text-on-surface sm:inline"
                    >
                        Search
                    </Link>

                    {isAdmin ? (
                        <Link href="/admin" className={navLink(path.startsWith('/admin'))}>
                            Admin
                        </Link>
                    ) : authUser ? (
                        <div className="group relative">
                            <button
                                type="button"
                                aria-haspopup="menu"
                                aria-expanded={accountOpen}
                                onClick={() => setAccountOpen((open) => !open)}
                                className={navLink(path.startsWith('/account'))}
                            >
                                Account
                            </button>
                            <div
                                className={`absolute top-full right-0 z-50 mt-2 w-48 flex-col border border-[#E5E3DD] bg-[#F7F6F2] py-2 shadow-md group-hover:flex ${
                                    accountOpen ? 'flex' : 'hidden'
                                }`}
                            >
                                <Link
                                    href="/account"
                                    className="px-4 py-2 text-xs text-on-surface transition-colors hover:bg-surface-container"
                                >
                                    Overview
                                </Link>
                                <Link
                                    href="/account/addresses"
                                    className="px-4 py-2 text-xs text-on-surface transition-colors hover:bg-surface-container"
                                >
                                    Saved Addresses
                                </Link>
                                <Link
                                    href="/account/orders"
                                    className="px-4 py-2 text-xs text-on-surface transition-colors hover:bg-surface-container"
                                >
                                    Order History
                                </Link>
                                <Link
                                    href="/account/payments"
                                    className="px-4 py-2 text-xs text-on-surface transition-colors hover:bg-surface-container"
                                >
                                    Payment Methods
                                </Link>
                                <Link
                                    href="/account/wishlist"
                                    className="px-4 py-2 text-xs text-on-surface transition-colors hover:bg-surface-container"
                                >
                                    Wishlist ({wishlistCount})
                                </Link>
                                <button
                                    type="button"
                                    onClick={logout}
                                    className="px-4 py-2 text-left text-xs text-on-surface uppercase transition-colors hover:bg-surface-container"
                                >
                                    Log out
                                </button>
                            </div>
                        </div>
                    ) : (
                        <>
                            <Link href="/login" className={navLink(path === '/login')}>
                                Sign in
                            </Link>
                            <Link href="/register" className={navLink(path === '/register')}>
                                Register
                            </Link>
                        </>
                    )}

                    {!isAdmin && (
                        <Link href="/cart" className={navLink(path.startsWith('/cart'))}>
                            Cart ({cartCount})
                        </Link>
                    )}

                    <Link
                        href={isAdmin ? '/admin' : authUser ? '/account' : '/login'}
                        className="flex h-8 w-8 shrink-0 items-center justify-center rounded-full bg-primary"
                    >
                        <span className="material-symbols-outlined text-[18px] text-white">person</span>
                    </Link>
                </div>
            </div>
        </header>
    );
}
