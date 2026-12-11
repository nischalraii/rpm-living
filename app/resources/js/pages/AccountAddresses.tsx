import { Head, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import AccountLayout from '../components/AccountLayout';

interface Address {
    id: number;
    label: string;
    recipient: string;
    phone: string;
    address_line: string;
    city: string;
    zone: string;
    postal_code: string | null;
    is_default: boolean;
}

interface Props {
    addresses: Address[];
    zones: string[];
}

const field =
    'mt-1 w-full border border-surface-variant bg-surface-container-lowest px-3 py-2 text-sm focus:border-primary focus:outline-none';
const label = 'font-space text-[10px] tracking-widest text-on-surface-variant uppercase';

export default function AccountAddresses({ addresses, zones }: Props) {
    const form = useForm({
        label: '',
        recipient: '',
        phone: '',
        address_line: '',
        city: '',
        zone: zones[0] ?? 'Bagmati',
        postal_code: '',
        is_default: addresses.length === 0 ? '1' : '0',
    });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post('/account/addresses', {
            preserveScroll: true,
            onSuccess: () => form.reset('label', 'recipient', 'phone', 'address_line', 'city', 'postal_code'),
        });
    };

    return (
        <AccountLayout active="addresses">
            <Head title="Saved Addresses — RPM LIVING" />

            <div className="border-b border-surface-variant pb-4">
                <span className="font-space text-[10px] font-semibold tracking-widest text-secondary uppercase">
                    Account
                </span>
                <h1 className="font-space text-3xl font-medium tracking-tight uppercase">Saved Addresses</h1>
                <p className="mt-1 text-sm text-on-surface-variant">
                    One address is marked default; checkout can still use any of them.
                </p>
            </div>

            <div className="mt-6 space-y-4">
                {addresses.map((address) => (
                    <article
                        key={address.id}
                        className={`border bg-surface-container-lowest p-5 ${address.is_default ? 'border-primary' : 'border-surface-variant'}`}
                    >
                        <div className="flex items-start justify-between gap-4">
                            <div>
                                <div className="flex items-center gap-2">
                                    <h2 className="font-space text-sm font-medium uppercase">{address.label}</h2>
                                    {address.is_default && (
                                        <span className="font-mono bg-primary px-2 py-0.5 text-[10px] text-white uppercase">
                                            Default
                                        </span>
                                    )}
                                </div>
                                <p className="mt-1 text-sm">
                                    {address.recipient} · {address.phone}
                                </p>
                                <p className="text-sm text-on-surface-variant">
                                    {address.address_line}, {address.city}, {address.zone}
                                    {address.postal_code ? ` ${address.postal_code}` : ''}
                                </p>
                            </div>
                            <div className="flex shrink-0 flex-col items-end gap-2 text-[10px]">
                                {!address.is_default && (
                                    <button
                                        type="button"
                                        onClick={() =>
                                            router.post(
                                                `/account/addresses/${address.id}/default`,
                                                {},
                                                { preserveScroll: true },
                                            )
                                        }
                                        className="font-space text-secondary uppercase hover:underline"
                                    >
                                        Make Default
                                    </button>
                                )}
                                <button
                                    type="button"
                                    onClick={() => {
                                        if (window.confirm('Remove this address?')) {
                                            router.post(
                                                `/account/addresses/${address.id}/delete`,
                                                {},
                                                { preserveScroll: true },
                                            );
                                        }
                                    }}
                                    className="font-space text-error uppercase hover:underline"
                                >
                                    Remove
                                </button>
                            </div>
                        </div>

                        <details className="mt-3">
                            <summary className="cursor-pointer text-xs text-secondary">Edit address</summary>
                            <AddressEdit address={address} zones={zones} />
                        </details>
                    </article>
                ))}

                {addresses.length === 0 && (
                    <p className="border border-surface-variant bg-surface-container-lowest p-5 text-sm text-on-surface-variant">
                        No addresses saved yet. Add one below.
                    </p>
                )}
            </div>

            <form
                onSubmit={submit}
                className="mt-8 grid grid-cols-1 gap-4 border border-surface-variant bg-surface-container-lowest p-5 md:grid-cols-2"
            >
                <h2 className="font-space text-sm font-medium uppercase md:col-span-2">Add Address</h2>
                <div>
                    <label htmlFor="label" className={label}>
                        Label
                    </label>
                    <input
                        id="label"
                        value={form.data.label}
                        onChange={(event) => form.setData('label', event.target.value)}
                        placeholder="Home / Residence"
                        className={field}
                    />
                    {form.errors.label && <p className="mt-1 text-xs text-error">{form.errors.label}</p>}
                </div>
                <div>
                    <label htmlFor="recipient" className={label}>
                        Recipient
                    </label>
                    <input
                        id="recipient"
                        value={form.data.recipient}
                        onChange={(event) => form.setData('recipient', event.target.value)}
                        className={field}
                    />
                    {form.errors.recipient && <p className="mt-1 text-xs text-error">{form.errors.recipient}</p>}
                </div>
                <div>
                    <label htmlFor="phone" className={label}>
                        Phone
                    </label>
                    <input
                        id="phone"
                        value={form.data.phone}
                        onChange={(event) => form.setData('phone', event.target.value)}
                        placeholder="+977 9801234567"
                        className={field}
                    />
                    {form.errors.phone && <p className="mt-1 text-xs text-error">{form.errors.phone}</p>}
                </div>
                <div>
                    <label htmlFor="city" className={label}>
                        City
                    </label>
                    <input
                        id="city"
                        value={form.data.city}
                        onChange={(event) => form.setData('city', event.target.value)}
                        placeholder="Kathmandu"
                        className={field}
                    />
                    {form.errors.city && <p className="mt-1 text-xs text-error">{form.errors.city}</p>}
                </div>
                <div className="md:col-span-2">
                    <label htmlFor="address_line" className={label}>
                        Street Address
                    </label>
                    <input
                        id="address_line"
                        value={form.data.address_line}
                        onChange={(event) => form.setData('address_line', event.target.value)}
                        placeholder="House #42, Lazimpat Road, Ward 2"
                        className={field}
                    />
                    {form.errors.address_line && <p className="mt-1 text-xs text-error">{form.errors.address_line}</p>}
                </div>
                <div>
                    <label htmlFor="zone" className={label}>
                        Province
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
                </div>
                <div>
                    <label htmlFor="postal_code" className={label}>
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
                <label className="flex items-center gap-2 text-xs md:col-span-2">
                    <input
                        type="checkbox"
                        checked={form.data.is_default === '1'}
                        onChange={(event) => form.setData('is_default', event.target.checked ? '1' : '0')}
                    />
                    Make this my default address
                </label>
                <div className="md:col-span-2">
                    <button
                        type="submit"
                        disabled={form.processing}
                        className="font-space bg-primary px-6 py-3 text-[10px] tracking-widest text-white uppercase hover:bg-secondary disabled:opacity-50"
                    >
                        Save Address
                    </button>
                </div>
            </form>
        </AccountLayout>
    );
}

function AddressEdit({ address, zones }: { address: Address; zones: string[] }) {
    const form = useForm({
        label: address.label,
        recipient: address.recipient,
        phone: address.phone,
        address_line: address.address_line,
        city: address.city,
        zone: address.zone,
        postal_code: address.postal_code ?? '',
        is_default: address.is_default ? '1' : '0',
    });

    return (
        <form
            onSubmit={(event) => {
                event.preventDefault();
                form.post(`/account/addresses/${address.id}`, { preserveScroll: true });
            }}
            className="mt-3 grid grid-cols-1 gap-3 md:grid-cols-2"
        >
            <input
                value={form.data.label}
                onChange={(event) => form.setData('label', event.target.value)}
                placeholder="Label"
                className={field}
            />
            <input
                value={form.data.recipient}
                onChange={(event) => form.setData('recipient', event.target.value)}
                placeholder="Recipient"
                className={field}
            />
            <input
                value={form.data.phone}
                onChange={(event) => form.setData('phone', event.target.value)}
                placeholder="Phone"
                className={field}
            />
            <input
                value={form.data.city}
                onChange={(event) => form.setData('city', event.target.value)}
                placeholder="City"
                className={field}
            />
            <input
                value={form.data.address_line}
                onChange={(event) => form.setData('address_line', event.target.value)}
                placeholder="Street"
                className={`${field} md:col-span-2`}
            />
            <select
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
            <input
                value={form.data.postal_code}
                onChange={(event) => form.setData('postal_code', event.target.value)}
                placeholder="Postal code"
                className={field}
            />
            <label className="flex items-center gap-2 text-xs md:col-span-2">
                <input
                    type="checkbox"
                    checked={form.data.is_default === '1'}
                    onChange={(event) => form.setData('is_default', event.target.checked ? '1' : '0')}
                />
                Default address
            </label>
            <button
                type="submit"
                className="font-space bg-surface-container px-4 py-2 text-[10px] tracking-widest uppercase hover:bg-surface-container-high md:col-span-2"
            >
                Save Changes
            </button>
        </form>
    );
}
