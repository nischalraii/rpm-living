import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import Footer from './Footer';
import Header from './Header';

export default function StoreLayout({ children }: { children: ReactNode }) {
    const { props } = usePage<{ cart_error: string | null; cart_status: string | null }>();

    return (
        <div className="flex min-h-screen flex-col bg-surface text-on-surface antialiased">
            <Header />
            <main className="flex w-full flex-1 flex-col pt-16">
                {props.cart_status && (
                    <div className="border-b border-surface-variant bg-surface-container px-5 py-3 text-sm text-on-surface md:px-10 lg:px-16">
                        {props.cart_status}
                    </div>
                )}
                {props.cart_error && (
                    <div className="border-b border-error/30 bg-error-container px-5 py-3 text-sm text-on-error-container md:px-10 lg:px-16">
                        {props.cart_error}
                    </div>
                )}
                {children}
            </main>
            <Footer />
        </div>
    );
}
