import { Head, Link } from '@inertiajs/react';

import StoreLayout from '../components/StoreLayout';

interface Props {
    error: {
        status: number;
        message: string;
    };
}

const HEADINGS: Record<number, string> = {
    403: 'Access denied',
    404: 'Page not found',
    419: 'Session expired',
    429: 'Too many requests',
    500: 'Something went wrong',
};

export default function Error({ error }: Props) {
    const heading = HEADINGS[error.status] ?? 'Something went wrong';
    const isServerError = error.status >= 500;
    const detail = isServerError
        ? 'Something went wrong on our end. Please try again in a moment — your cart is saved in this browser.'
        : 'That request could not be completed. Head back to the shop, or get in touch and we will point you to the right gear.';

    return (
        <StoreLayout>
            <Head title={`${heading} — RPM LIVING`} />

            <div className="flex w-full flex-1 flex-col items-center justify-center px-5 py-24 text-center md:px-10">
                <p className="font-space text-8xl font-bold text-secondary">{error.status}</p>
                <h1 className="font-space mt-4 text-3xl font-medium tracking-tight uppercase">{heading}</h1>
                <p className="mt-4 max-w-md text-sm leading-relaxed text-on-surface-variant">
                    {detail}
                    {!isServerError && error.message && error.message !== heading && (
                        <span className="mt-2 block">{error.message}</span>
                    )}
                </p>
                <div className="mt-8 flex flex-wrap justify-center gap-3">
                    <Link
                        href="/shop"
                        className="font-space bg-primary px-6 py-3 text-xs tracking-widest text-white uppercase transition-colors hover:bg-secondary"
                    >
                        Browse the shop
                    </Link>
                    <Link href="/" className="font-space px-3 py-3 text-xs tracking-widest uppercase">
                        Return home
                    </Link>
                </div>
                <p className="mt-12 text-sm text-on-surface-variant">
                    Need a hand?{' '}
                    <a className="underline" href="mailto:concierge@rpmliving.com.np">
                        concierge@rpmliving.com.np
                    </a>{' '}
                    ·{' '}
                    <a className="underline" href="tel:+97714410000">
                        +977 1 4410000
                    </a>
                </p>
            </div>
        </StoreLayout>
    );
}
