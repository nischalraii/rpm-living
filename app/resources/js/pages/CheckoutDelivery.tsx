import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import StoreLayout from '../components/StoreLayout';
import { formatNpr } from '../lib/money';
import type { AccountPrefill, CartView, Delivery, SavedAddress } from '../lib/types';

interface Props {
    cart: CartView;
    delivery: Delivery | null;
    zones: string[];
    saved_addresses: SavedAddress[];
    account: AccountPrefill | null;
    checkout_error: string | null;
}

export default function CheckoutDelivery({ cart, delivery, zones, saved_addresses, account, checkout_error }: Props) {
    const defaultAddress = saved_addresses.find((address) => address.is_default) ?? saved_addresses[0];
    const prefill = delivery ?? defaultAddress;

    const form = useForm({
        label: prefill?.label ?? 'Home',
        recipient: prefill?.recipient ?? account?.name ?? '',
        email: delivery?.email ?? account?.email ?? '',
        phone: prefill?.phone ?? account?.phone ?? '',
        address_line: prefill?.address_line ?? '',
        city: prefill?.city ?? 'Kathmandu',
        zone: prefill?.zone ?? zones[0] ?? '',
        postal_code: prefill?.postal_code ?? '',
    });

    const applyAddress = (address: SavedAddress) => {
        form.setData({
            ...form.data,
            label: address.label,
            recipient: address.recipient,
            phone: address.phone,
            address_line: address.address_line,
            city: address.city,
            zone: address.zone,
            postal_code: address.postal_code ?? '',
        });
    };

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post('/checkout/delivery');
    };

    const field =
        'mt-1 w-full border border-surface-variant bg-surface-container-lowest px-3 py-2 text-sm focus:border-primary focus:outline-none';
    const labelClass = 'font-space text-[10px] text-on-surface-variant uppercase tracking-widest';

    return (
        <StoreLayout>
            <Head title="Checkout — Delivery — RPM LIVING" />

            <div className="w-full px-5 py-12 md:px-10 lg:px-16">
                <div className="mx-auto grid max-w-7xl grid-cols-1 items-start gap-10 lg:grid-cols-12">
                    <div className="flex flex-col gap-8 lg:col-span-7">
                        <div>
                            <span className="font-space text-[10px] font-semibold tracking-widest text-secondary uppercase">
                                Step 01 of 03
                            </span>
                            <h1 className="font-space mt-1 text-3xl font-medium uppercase">Delivery Address</h1>
                        </div>

                        <ol className="font-space flex gap-4 text-[10px] tracking-widest uppercase">
                            <li className="font-semibold text-primary">01 Address</li>
                            <li className="text-on-surface-variant">02 Delivery</li>
                            <li className="text-on-surface-variant">03 Payment</li>
                        </ol>

                        {checkout_error && (
                            <p className="border border-error/30 bg-error-container p-3 text-sm text-on-error-container">
                                {checkout_error}
                            </p>
                        )}

                        {saved_addresses.length > 0 && (
                            <div className="border border-surface-variant bg-surface-container-lowest p-6">
                                <h2 className="font-space border-b border-surface-variant pb-2 text-base font-medium uppercase">
                                    Your Saved Addresses
                                </h2>
                                <div className="mt-4 space-y-3">
                                    {saved_addresses.map((address) => (
                                        <button
                                            key={address.id}
                                            type="button"
                                            onClick={() => applyAddress(address)}
                                            className="block w-full border border-surface-variant bg-surface-container-lowest p-4 text-left transition-colors hover:border-primary"
                                        >
                                            <span className="font-space text-xs font-semibold tracking-widest text-secondary uppercase">
                                                {address.label}
                                                {address.is_default ? ' · Default' : ''}
                                            </span>
                                            <span className="mt-1 block text-sm text-on-surface">
                                                {address.recipient} · {address.phone}
                                            </span>
                                            <span className="block text-sm text-on-surface-variant">
                                                {address.address_line}, {address.city} ({address.zone})
                                                {address.postal_code ? ` ${address.postal_code}` : ''}
                                            </span>
                                        </button>
                                    ))}
                                </div>
                                <p className="mt-3 text-xs text-on-surface-variant">
                                    Choosing an address fills the form below. You can edit any field.
                                </p>
                            </div>
                        )}

                        <form
                            onSubmit={submit}
                            className="space-y-4 border border-surface-variant bg-surface-container-lowest p-6"
                        >
                            <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
                                <div>
                                    <label htmlFor="label" className={labelClass}>
                                        Address Label
                                    </label>
                                    <input
                                        id="label"
                                        value={form.data.label}
                                        onChange={(event) => form.setData('label', event.target.value)}
                                        placeholder="Home / Workshop"
                                        className={field}
                                    />
                                    {form.errors.label && (
                                        <p className="mt-1 text-xs text-error">{form.errors.label}</p>
                                    )}
                                </div>

                                <div>
                                    <label htmlFor="recipient" className={labelClass}>
                                        Recipient
                                    </label>
                                    <input
                                        id="recipient"
                                        value={form.data.recipient}
                                        onChange={(event) => form.setData('recipient', event.target.value)}
                                        className={field}
                                    />
                                    {form.errors.recipient && (
                                        <p className="mt-1 text-xs text-error">{form.errors.recipient}</p>
                                    )}
                                </div>

                                <div>
                                    <label htmlFor="email" className={labelClass}>
                                        Email
                                    </label>
                                    <input
                                        id="email"
                                        type="email"
                                        value={form.data.email}
                                        onChange={(event) => form.setData('email', event.target.value)}
                                        className={field}
                                    />
                                    {form.errors.email && (
                                        <p className="mt-1 text-xs text-error">{form.errors.email}</p>
                                    )}
                                </div>

                                <div>
                                    <label htmlFor="phone" className={labelClass}>
                                        Phone
                                    </label>
                                    <input
                                        id="phone"
                                        type="tel"
                                        value={form.data.phone}
                                        onChange={(event) => form.setData('phone', event.target.value)}
                                        placeholder="+977 98…"
                                        className={field}
                                    />
                                    {form.errors.phone && (
                                        <p className="mt-1 text-xs text-error">{form.errors.phone}</p>
                                    )}
                                </div>
                            </div>

                            <div>
                                <label htmlFor="address_line" className={labelClass}>
                                    Street Address
                                </label>
                                <input
                                    id="address_line"
                                    value={form.data.address_line}
                                    onChange={(event) => form.setData('address_line', event.target.value)}
                                    className={field}
                                />
                                {form.errors.address_line && (
                                    <p className="mt-1 text-xs text-error">{form.errors.address_line}</p>
                                )}
                            </div>

                            <div className="grid grid-cols-1 gap-4 md:grid-cols-3">
                                <div>
                                    <label htmlFor="city" className={labelClass}>
                                        City
                                    </label>
                                    <input
                                        id="city"
                                        value={form.data.city}
                                        onChange={(event) => form.setData('city', event.target.value)}
                                        className={field}
                                    />
                                    {form.errors.city && <p className="mt-1 text-xs text-error">{form.errors.city}</p>}
                                </div>

                                <div>
                                    <label htmlFor="zone" className={labelClass}>
                                        Zone
                                    </label>
                                    <select
                                        id="zone"
                                        value={form.data.zone}
                                        onChange={(event) => form.setData('zone', event.target.value)}
                                        className={field}
                                    >
                                        {zones.map((zone) => (
                                            <option key={zone} value={zone}>
                                                {zone}
                                            </option>
                                        ))}
                                    </select>
                                    {form.errors.zone && <p className="mt-1 text-xs text-error">{form.errors.zone}</p>}
                                </div>

                                <div>
                                    <label htmlFor="postal_code" className={labelClass}>
                                        Postal Code
                                    </label>
                                    <input
                                        id="postal_code"
                                        value={form.data.postal_code}
                                        onChange={(event) => form.setData('postal_code', event.target.value)}
                                        placeholder="44600"
                                        className={field}
                                    />
                                </div>
                            </div>

                            <div className="flex items-center gap-4 pt-2">
                                <button
                                    type="submit"
                                    disabled={form.processing}
                                    className="font-space bg-secondary px-8 py-4 text-xs tracking-widest text-white uppercase transition-colors hover:bg-on-secondary-container disabled:opacity-50"
                                >
                                    Continue to Delivery
                                </button>
                                <Link
                                    href="/cart"
                                    className="font-space text-xs tracking-widest text-on-surface-variant uppercase hover:text-on-surface"
                                >
                                    Back to Cart
                                </Link>
                            </div>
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
                        <p className="text-xs text-on-surface-variant">
                            Delivery is chosen in the next step and added to the total there.
                        </p>
                    </aside>
                </div>
            </div>
        </StoreLayout>
    );
}
