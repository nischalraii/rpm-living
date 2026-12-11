import { Head, Link } from '@inertiajs/react';

import StoreLayout from '../components/StoreLayout';
import { formatNpr } from '../lib/money';
import type { OrderReceipt } from '../lib/types';

interface Props {
    outcome: 'success' | 'failure' | 'mismatch';
    order: OrderReceipt | null;
    message: string | null;
}

const paymentLabels: Record<OrderReceipt['payment_method'], string> = {
    cod: 'Cash on Delivery (COD)',
    esewa: 'eSewa Digital Wallet',
    khalti: 'Khalti Payment Gateway',
};

const headings = {
    success: 'Thank You',
    failure: 'Payment Not Completed',
    mismatch: 'Payment Needs Review',
};

export default function CheckoutReturn({ outcome, order, message }: Props) {
    const success = outcome === 'success';
    const wallet = order ? order.payment_method !== 'cod' : false;

    const explanation =
        message ??
        (success
            ? wallet
                ? 'Your payment was confirmed with the provider and your order is registered with the Kathmandu Valley dispatch team.'
                : 'Your order has been registered with the Kathmandu Valley dispatch team. Pay the courier in cash or by dynamic QR when it is handed over.'
            : 'The payment was cancelled or did not complete. Your cart is still waiting for you, so you can try again or choose another method.');

    return (
        <StoreLayout>
            <Head title={`${headings[outcome]} — RPM LIVING`} />

            <div className="mx-auto w-full max-w-4xl px-5 py-16 md:px-10 lg:px-16">
                <span className="font-space text-[10px] font-semibold tracking-widest text-secondary uppercase">
                    {success && order ? `Order ${order.number} Confirmed` : headings[outcome]}
                </span>
                <h1 className="font-space mt-1 text-4xl font-medium tracking-tight uppercase">{headings[outcome]}</h1>

                <p className="mt-4 max-w-2xl text-sm text-on-surface-variant">{explanation}</p>

                {order && (
                    <div className="mt-8 grid grid-cols-1 gap-4 md:grid-cols-3">
                        <div className="border border-surface-variant bg-surface-container-lowest p-4">
                            <span className="font-space text-[10px] tracking-widest text-on-surface-variant uppercase">
                                Order Number
                            </span>
                            <p className="font-mono mt-1 text-sm">{order.number}</p>
                        </div>
                        <div className="border border-surface-variant bg-surface-container-lowest p-4">
                            <span className="font-space text-[10px] tracking-widest text-on-surface-variant uppercase">
                                Payment
                            </span>
                            <p className="mt-1 text-sm">{paymentLabels[order.payment_method]}</p>
                        </div>
                        <div className="border border-surface-variant bg-surface-container-lowest p-4">
                            <span className="font-space text-[10px] tracking-widest text-on-surface-variant uppercase">
                                Total
                            </span>
                            <p className="font-space mt-1 text-sm font-bold">{formatNpr(order.total_paisa)}</p>
                        </div>
                    </div>
                )}

                {outcome === 'mismatch' && (
                    <div className="mt-8 border border-error/30 bg-error-container p-4 text-sm text-on-error-container">
                        <p className="font-medium">Please do not pay again.</p>
                        <p className="mt-1">
                            Contact us at{' '}
                            <a href="mailto:concierge@rpmliving.com.np" className="underline">
                                concierge@rpmliving.com.np
                            </a>{' '}
                            or +977 1 4410000 with your order number and we will reconcile the payment.
                        </p>
                    </div>
                )}

                <div className="mt-10 flex flex-wrap gap-4">
                    {outcome === 'failure' && (
                        <Link
                            href="/checkout/payment"
                            className="font-space bg-primary px-6 py-3 text-xs tracking-widest text-white uppercase transition-colors hover:bg-secondary"
                        >
                            Try Payment Again
                        </Link>
                    )}
                    {outcome === 'mismatch' && (
                        <a
                            href="mailto:concierge@rpmliving.com.np"
                            className="font-space bg-primary px-6 py-3 text-xs tracking-widest text-white uppercase transition-colors hover:bg-secondary"
                        >
                            Contact Concierge
                        </a>
                    )}
                    <Link
                        href="/shop"
                        className="font-space bg-surface-container px-6 py-3 text-xs tracking-widest text-on-surface uppercase transition-colors hover:bg-surface-container-high"
                    >
                        Continue Shopping
                    </Link>
                    <Link
                        href="/cart"
                        className="font-space bg-surface-container px-6 py-3 text-xs tracking-widest text-on-surface uppercase transition-colors hover:bg-surface-container-high"
                    >
                        View Cart
                    </Link>
                </div>
            </div>
        </StoreLayout>
    );
}
