import { Link, router, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface AdminAuthUser {
    id: number;
    name: string;
    email: string;
    is_admin: boolean;
}

interface AdminSharedProps {
    [key: string]: unknown;
    auth_user: AdminAuthUser | null;
    admin_status: string | null;
    admin_error: string | null;
}

export default function AdminLayout({ children, active }: { children: ReactNode; active: string }) {
    const { props } = usePage<AdminSharedProps>();
    const user = props.auth_user;

    const nav = [
        { href: '/admin', label: 'Dashboard', key: 'dashboard' },
        { href: '/admin/products', label: 'Products', key: 'products' },
        { href: '/admin/orders', label: 'Orders', key: 'orders' },
        { href: '/admin/content', label: 'Content', key: 'content' },
    ];

    return (
        <div className="flex min-h-screen flex-col bg-surface text-on-surface antialiased">
            <header className="border-b border-surface-variant bg-[#F7F6F2]">
                <div className="flex h-16 items-center justify-between px-5 md:px-10">
                    <div className="flex items-center gap-4">
                        <Link href="/admin" className="font-space text-lg font-medium tracking-tight uppercase">
                            RPM LIVING <span className="text-secondary">Admin</span>
                        </Link>
                    </div>
                    <div className="flex items-center gap-4">
                        <Link
                            href="/"
                            className="font-space text-[10px] tracking-widest uppercase hover:text-secondary"
                        >
                            View Store
                        </Link>
                        <span className="hidden text-xs text-on-surface-variant md:inline">{user?.email}</span>
                        <button
                            type="button"
                            onClick={() => router.post('/logout')}
                            className="font-space border border-surface-variant px-4 py-2 text-[10px] tracking-widest uppercase hover:bg-surface-container"
                        >
                            Log Out
                        </button>
                    </div>
                </div>
            </header>

            <div className="flex flex-1 flex-col lg:flex-row">
                <aside className="w-full border-b border-surface-variant bg-surface-container-lowest px-5 py-4 lg:w-56 lg:border-r lg:border-b-0 lg:py-8">
                    <nav className="font-space flex gap-2 overflow-x-auto text-[11px] tracking-widest uppercase lg:flex-col">
                        {nav.map((item) => (
                            <Link
                                key={item.key}
                                href={item.href}
                                className={`px-3 py-2 whitespace-nowrap ${
                                    active === item.key
                                        ? 'bg-primary text-white'
                                        : 'text-on-surface-variant hover:bg-surface-container'
                                }`}
                            >
                                {item.label}
                            </Link>
                        ))}
                    </nav>
                </aside>

                <main className="min-w-0 flex-1 px-5 py-8 md:px-10">
                    {props.admin_error && (
                        <div className="mb-6 border border-error/30 bg-error-container p-3 text-sm text-on-error-container">
                            {props.admin_error}
                        </div>
                    )}
                    {props.admin_status && (
                        <div className="mb-6 border border-secondary/30 bg-surface-container-low p-3 text-sm">
                            {props.admin_status}
                        </div>
                    )}
                    {children}
                </main>
            </div>
        </div>
    );
}
