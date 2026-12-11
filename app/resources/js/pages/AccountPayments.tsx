import { Head, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import AccountLayout from '../components/AccountLayout';

interface PaymentMethod {
    id: number;
    kind: string;
    kind_label: string;
    label: string;
    masked_ref: string | null;
    is_default: boolean;
}

interface Props {
    methods: PaymentMethod[];
    kinds: string[];
}

const field =
    'mt-1 w-full border border-surface-variant bg-surface-container-lowest px-3 py-2 text-sm focus:border-primary focus:outline-none';
const label = 'font-space text-[10px] tracking-widest text-on-surface-variant uppercase';

const KIND_LABELS: Record<string, string> = {
    esewa: 'eSewa Wallet',
    khalti: 'Khalti Wallet',
    card: 'Bank Card',
};

export default function AccountPayments({ methods, kinds }: Props) {
    const form = useForm({
        kind: kinds[0] ?? 'esewa',
        label: '',
        masked_ref: '',
        is_default: methods.length === 0 ? '1' : '0',
    });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post('/account/payments', {
            preserveScroll: true,
            onSuccess: () => form.reset('label', 'masked_ref'),
        });
    };

    return (
        <AccountLayout active="payments">
            <Head title="Payment Methods — RPM LIVING" />

            <div className="border-b border-surface-variant pb-4">
                <span className="font-space text-[10px] font-semibold tracking-widest text-secondary uppercase">
                    Account
                </span>
                <h1 className="font-space text-3xl font-medium tracking-tight uppercase">Payment Methods</h1>
            </div>

            <div className="mt-5 border border-surface-variant bg-surface-container-low p-4 text-sm text-on-surface-variant">
                These are labels only. RPM LIVING stores no card numbers. Card payment is not offered at checkout in v1
                — orders are paid with eSewa, Khalti or cash on delivery.
            </div>

            <div className="mt-6 space-y-3">
                {methods.map((method) => (
                    <article
                        key={method.id}
                        className={`flex items-center justify-between gap-4 border bg-surface-container-lowest p-5 ${method.is_default ? 'border-primary' : 'border-surface-variant'}`}
                    >
                        <div>
                            <div className="flex items-center gap-2">
                                <h2 className="font-space text-sm font-medium uppercase">{method.label}</h2>
                                {method.is_default && (
                                    <span className="font-mono bg-primary px-2 py-0.5 text-[10px] text-white uppercase">
                                        Default
                                    </span>
                                )}
                            </div>
                            <p className="mt-1 font-mono text-xs text-on-surface-variant">
                                {method.kind_label}
                                {method.masked_ref ? ` · ${method.masked_ref}` : ''}
                            </p>
                        </div>
                        <div className="flex shrink-0 flex-col items-end gap-2 text-[10px]">
                            {!method.is_default && (
                                <button
                                    type="button"
                                    onClick={() =>
                                        router.post(
                                            `/account/payments/${method.id}/default`,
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
                                onClick={() =>
                                    router.post(`/account/payments/${method.id}/delete`, {}, { preserveScroll: true })
                                }
                                className="font-space text-error uppercase hover:underline"
                            >
                                Remove
                            </button>
                        </div>
                    </article>
                ))}

                {methods.length === 0 && (
                    <p className="border border-surface-variant bg-surface-container-lowest p-5 text-sm text-on-surface-variant">
                        No saved payment labels yet.
                    </p>
                )}
            </div>

            <form
                onSubmit={submit}
                className="mt-8 grid grid-cols-1 gap-4 border border-surface-variant bg-surface-container-lowest p-5 md:grid-cols-2"
            >
                <h2 className="font-space text-sm font-medium uppercase md:col-span-2">Add Payment Label</h2>
                <div>
                    <label htmlFor="kind" className={label}>
                        Kind
                    </label>
                    <select
                        id="kind"
                        value={form.data.kind}
                        onChange={(event) => form.setData('kind', event.target.value)}
                        className={field}
                    >
                        {kinds.map((kind) => (
                            <option key={kind} value={kind}>
                                {KIND_LABELS[kind] ?? kind}
                            </option>
                        ))}
                    </select>
                    {form.errors.kind && <p className="mt-1 text-xs text-error">{form.errors.kind}</p>}
                </div>
                <div>
                    <label htmlFor="label" className={label}>
                        Label
                    </label>
                    <input
                        id="label"
                        value={form.data.label}
                        onChange={(event) => form.setData('label', event.target.value)}
                        placeholder="My eSewa"
                        className={field}
                    />
                    {form.errors.label && <p className="mt-1 text-xs text-error">{form.errors.label}</p>}
                </div>
                <div className="md:col-span-2">
                    <label htmlFor="masked_ref" className={label}>
                        {form.data.kind === 'card' ? 'Card Last Four Digits' : 'Wallet ID (optional)'}
                    </label>
                    <input
                        id="masked_ref"
                        value={form.data.masked_ref}
                        onChange={(event) => form.setData('masked_ref', event.target.value)}
                        placeholder={form.data.kind === 'card' ? '4242' : '98XXXXXXXX'}
                        maxLength={form.data.kind === 'card' ? 4 : 80}
                        className={field}
                    />
                </div>
                <label className="flex items-center gap-2 text-xs md:col-span-2">
                    <input
                        type="checkbox"
                        checked={form.data.is_default === '1'}
                        onChange={(event) => form.setData('is_default', event.target.checked ? '1' : '0')}
                    />
                    Make this my default method
                </label>
                <div className="md:col-span-2">
                    <button
                        type="submit"
                        disabled={form.processing}
                        className="font-space bg-primary px-6 py-3 text-[10px] tracking-widest text-white uppercase hover:bg-secondary disabled:opacity-50"
                    >
                        Save Payment Label
                    </button>
                </div>
            </form>
        </AccountLayout>
    );
}
