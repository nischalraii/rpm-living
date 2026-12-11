import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import StoreLayout from '../components/StoreLayout';
import { formatNpr } from '../lib/money';
import type { CartView, Delivery, ShippingRates } from '../lib/types';

interface Props {
    cart: CartView;
    delivery: Delivery;
    rates: ShippingRates;
    checkout_error: string | null;
}

export default function CheckoutDeliveryMethod({ cart, delivery, rates, checkout_error }: Props) {
    const form = useForm({ delivery_method: delivery.delivery_method });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post('/checkout/delivery-method');
    };

    const standardFree = cart.subtotal_paisa >= rates.free_threshold_paisa;
    const methods = [
        {
            id: 'standard' as const,
            label: 'Standard Delivery',
            description: 'Delivered across Nepal in 2–4 working days.',
            charge: standardFree ? 'FREE' : formatNpr(rates.standard_paisa),
        },
        {
            id: 'express' as const,
            label: 'Kathmandu Valley Express Courier',
            description: 'Delivered today by 17:30 NPT via dedicated dispatch.',
            charge: formatNpr(rates.express_paisa),
        },
    ];

    return (
        <StoreLayout>
            <Head title="Checkout — Delivery Method — RPM LIVING" />

            <div className="w-full px-5 py-12 md:px-10 lg:px-16">
                <div className="mx-auto grid max-w-7xl grid-cols-1 items-start gap-10 lg:grid-cols-12">
                    <div className="flex flex-col gap-8 lg:col-span-7">
                        <div>
                            <span className="font-space text-[10px] font-semibold tracking-widest text-secondary uppercase">
                                Step 02 of 03
                            </span>
                            <h1 className="font-space mt-1 text-3xl font-medium uppercase">Delivery Method</h1>
                        </div>

                        <ol className="font-space flex gap-4 text-[10px] tracking-widest uppercase">
                            <li className="text-on-surface-variant">01 Address</li>
                            <li className="font-semibold text-primary">02 Delivery</li>
                            <li className="text-on-surface-variant">03 Payment</li>
                        </ol>

                        <div className="border border-surface-variant bg-surface-container-lowest p-4 text-sm">
                            <span className="font-space text-[10px] font-semibold tracking-widest text-secondary uppercase">
                                Delivering To
                            </span>
                            <p className="mt-1 font-medium">
                                {delivery.recipient} · {delivery.label}
                            </p>
                            <p className="text-on-surface-variant">
                                {delivery.address_line}, {delivery.city}, {delivery.zone}
                                {delivery.postal_code ? ` ${delivery.postal_code}` : ''}
                            </p>
                            <p className="text-on-surface-variant">{delivery.phone}</p>
                            <Link
                                href="/checkout/delivery"
                                className="font-space mt-2 inline-block text-[10px] tracking-widest text-secondary uppercase hover:underline"
                            >
                                Change Address
                            </Link>
                        </div>

                        {checkout_error && (
                            <p className="border border-error/30 bg-error-container p-3 text-sm text-on-error-container">
                                {checkout_error}
                            </p>
                        )}

                        <form onSubmit={submit} className="space-y-3">
                            {methods.map((method) => (
                                <label
                                    key={method.id}
                                    className={`block cursor-pointer border p-4 transition-all ${
                                        form.data.delivery_method === method.id
                                            ? 'border-2 border-primary bg-surface-bright'
                                            : 'border-surface-variant bg-surface-container-lowest'
                                    }`}
                                >
                                    <div className="flex items-center justify-between gap-4">
                                        <span className="flex items-center gap-3">
                                            <input
                                                type="radio"
                                                name="delivery_method"
                                                value={method.id}
                                                checked={form.data.delivery_method === method.id}
                                                onChange={() => form.setData('delivery_method', method.id)}
                                                className="accent-primary"
                                            />
                                            <span>
                                                <span className="font-space block text-xs font-semibold uppercase">
                                                    {method.label}
                                                </span>
                                                <span className="block text-xs text-on-surface-variant">
                                                    {method.description}
                                                </span>
                                            </span>
                                        </span>
                                        <span className="font-space text-xs font-bold text-secondary">
                                            {method.charge}
                                        </span>
                                    </div>
                                </label>
                            ))}

                            <button
                                type="submit"
                                disabled={form.processing}
                                className="font-space w-full bg-secondary py-4 text-xs tracking-widest text-white uppercase transition-colors hover:bg-on-secondary-container disabled:opacity-50"
                            >
                                Continue to Payment
                            </button>
                        </form>
                    </div>

                    <aside className="space-y-4 border border-surface-variant bg-surface-container-lowest p-6 lg:col-span-5">
                        <h2 className="font-space border-b border-surface-variant pb-2 text-base font-medium uppercase">
                            Order Summary ({cart.item_count} {cart.item_count === 1 ? 'Item' : 'Items'})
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
                            <div className="font-space flex justify-between border-t border-surface-variant pt-3 text-sm font-bold">
                                <span>Subtotal</span>
                                <span>{formatNpr(cart.subtotal_paisa)}</span>
                            </div>
                        </div>
                    </aside>
                </div>
            </div>
        </StoreLayout>
    );
}
