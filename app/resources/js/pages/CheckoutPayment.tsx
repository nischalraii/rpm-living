import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import StoreLayout from '../components/StoreLayout';
import { formatNpr } from '../lib/money';
import type { CartView, Delivery, Totals } from '../lib/types';

interface Props {
    cart: CartView;
    delivery: Delivery;
    totals: Totals;
    checkout_error: string | null;
}

const paymentMethods = [
    {
        id: 'cod' as const,
        label: 'Cash on Delivery (COD)',
        description: 'Pay upon physical handover across Kathmandu Valley networks. Cash or dynamic QR.',
    },
    {
        id: 'esewa' as const,
        label: 'eSewa Digital Wallet',
        description: 'Immediate digital debit via registered eSewa portal credentials.',
    },
    {
        id: 'khalti' as const,
        label: 'Khalti Payment Gateway',
        description: 'Direct OTP-authenticated payment through the Khalti wallet.',
    },
];

export default function CheckoutPayment({ cart, delivery, totals, checkout_error }: Props) {
    const form = useForm({ payment_method: 'cod' as 'cod' | 'esewa' | 'khalti' });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post('/checkout/payment');
    };

    return (
        <StoreLayout>
            <Head title="Checkout — Payment — RPM LIVING" />

            <div className="w-full px-5 py-12 md:px-10 lg:px-16">
                <div className="mx-auto grid max-w-7xl grid-cols-1 items-start gap-10 lg:grid-cols-12">
                    <div className="flex flex-col gap-8 lg:col-span-7">
                        <div>
                            <span className="font-space text-[10px] font-semibold tracking-widest text-secondary uppercase">
                                Step 03 of 03
                            </span>
                            <h1 className="font-space mt-1 text-3xl font-medium uppercase">Payment &amp; Review</h1>
                        </div>

                        <ol className="font-space flex gap-4 text-[10px] tracking-widest uppercase">
                            <li className="text-on-surface-variant">01 Address</li>
                            <li className="text-on-surface-variant">02 Delivery</li>
                            <li className="font-semibold text-primary">03 Payment</li>
                        </ol>

                        <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
                            <div className="border border-surface-variant bg-surface-container-lowest p-4 text-sm">
                                <div className="flex items-center justify-between">
                                    <span className="font-space text-[10px] font-semibold tracking-widest text-secondary uppercase">
                                        Delivery Address
                                    </span>
                                    <Link
                                        href="/checkout/delivery"
                                        className="font-space text-[10px] tracking-widest text-secondary uppercase hover:underline"
                                    >
                                        Edit
                                    </Link>
                                </div>
                                <p className="mt-1 font-medium">{delivery.recipient}</p>
                                <p className="text-on-surface-variant">
                                    {delivery.address_line}, {delivery.city}, {delivery.zone}
                                    {delivery.postal_code ? ` ${delivery.postal_code}` : ''}
                                </p>
                                <p className="text-on-surface-variant">{delivery.phone}</p>
                            </div>

                            <div className="border border-surface-variant bg-surface-container-lowest p-4 text-sm">
                                <div className="flex items-center justify-between">
                                    <span className="font-space text-[10px] font-semibold tracking-widest text-secondary uppercase">
                                        Delivery Method
                                    </span>
                                    <Link
                                        href="/checkout/delivery-method"
                                        className="font-space text-[10px] tracking-widest text-secondary uppercase hover:underline"
                                    >
                                        Edit
                                    </Link>
                                </div>
                                <p className="mt-1 font-medium">
                                    {delivery.delivery_method === 'express'
                                        ? 'Kathmandu Valley Express Courier'
                                        : 'Standard Delivery'}
                                </p>
                                <p className="text-on-surface-variant">
                                    {totals.shipping_paisa === 0 ? 'FREE' : formatNpr(totals.shipping_paisa)}
                                </p>
                            </div>
                        </div>

                        {checkout_error && (
                            <p className="border border-error/30 bg-error-container p-3 text-sm text-on-error-container">
                                {checkout_error}
                            </p>
                        )}

                        <form onSubmit={submit} className="space-y-3">
                            {paymentMethods.map((method) => (
                                <label
                                    key={method.id}
                                    className={`block cursor-pointer border p-4 transition-all ${
                                        form.data.payment_method === method.id
                                            ? 'border-2 border-primary bg-surface-bright'
                                            : 'border-surface-variant bg-surface-container-lowest'
                                    }`}
                                >
                                    <div className="flex items-center gap-3">
                                        <input
                                            type="radio"
                                            name="payment_method"
                                            value={method.id}
                                            checked={form.data.payment_method === method.id}
                                            onChange={() => form.setData('payment_method', method.id)}
                                            className="accent-primary"
                                        />
                                        <span className="font-space text-xs font-bold uppercase">{method.label}</span>
                                    </div>
                                    <p className="mt-2 pl-7 text-xs text-on-surface-variant">{method.description}</p>
                                </label>
                            ))}

                            <button
                                type="submit"
                                disabled={form.processing}
                                className="font-space w-full bg-secondary py-4 text-xs tracking-widest text-white uppercase transition-colors hover:bg-on-secondary-container disabled:opacity-50"
                            >
                                Place Order — {formatNpr(totals.total_paisa)}
                            </button>
                        </form>
                    </div>

                    <aside className="space-y-4 border border-surface-variant bg-surface-container-lowest p-6 lg:col-span-5">
                        <h2 className="font-space border-b border-surface-variant pb-2 text-base font-medium uppercase">
                            Order Total
                        </h2>
                        <div className="font-mono space-y-2 text-xs">
                            {cart.lines.map((line) => (
                                <div
                                    key={`${line.product_id}-${line.variant_id ?? 'none'}`}
                                    className="flex justify-between gap-4"
                                >
                                    <span>
                                        {line.name}
                                        {line.size ? ` · ${line.size}` : ''} × {line.quantity}
                                    </span>
                                    <span>{formatNpr(line.line_total_paisa)}</span>
                                </div>
                            ))}
                            <div className="flex justify-between border-t border-surface-variant pt-2">
                                <span>Subtotal</span>
                                <span>{formatNpr(totals.subtotal_paisa)}</span>
                            </div>
                            <div className="flex justify-between text-secondary">
                                <span>Delivery</span>
                                <span>{totals.shipping_paisa === 0 ? 'FREE' : formatNpr(totals.shipping_paisa)}</span>
                            </div>
                        </div>
                        <div className="font-space flex justify-between border-t border-surface-variant pt-4 text-2xl font-bold">
                            <span>Total</span>
                            <span>{formatNpr(totals.total_paisa)}</span>
                        </div>
                        <p className="text-xs text-on-surface-variant">
                            Prices are calculated on our server. Taxes are included; no VAT is added at checkout.
                        </p>
                    </aside>
                </div>
            </div>
        </StoreLayout>
    );
}
