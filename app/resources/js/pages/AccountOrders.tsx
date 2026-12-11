import { Head, Link, router } from '@inertiajs/react';

import AccountLayout from '../components/AccountLayout';
import { formatNpr } from '../lib/money';

interface OrderSummary {
    id: number;
    number: string;
    created_at: string;
    status: string;
    payment_method: string;
    total_paisa: number;
    summary: string;
}

const FILTERS: Record<string, string> = {
    '': 'All orders',
    pending: 'Pending',
    awaiting_payment: 'Awaiting payment',
    paid: 'Paid',
    fulfilled: 'Fulfilled',
    cancelled: 'Cancelled',
};

export default function AccountOrders({ orders, filter }: { orders: OrderSummary[]; filter: string | null }) {
    const active = filter ?? '';

    return (
        <AccountLayout active="orders">
            <Head title="Order History — RPM LIVING" />

            <div className="flex flex-wrap items-end justify-between gap-4 border-b border-surface-variant pb-4">
                <div>
                    <span className="font-space text-[10px] font-semibold tracking-widest text-secondary uppercase">
                        Account History
                    </span>
                    <h1 className="font-space text-3xl font-medium tracking-tight uppercase">Order History</h1>
                    <p className="mt-1 text-sm text-on-surface-variant">
                        Track current shipments and review past receipts.
                    </p>
                </div>
                <select
                    value={active}
                    onChange={(event) =>
                        router.get('/account/orders', event.target.value ? { status: event.target.value } : {}, {
                            preserveState: true,
                        })
                    }
                    className="border border-surface-variant bg-surface-container-lowest px-3 py-2 text-xs"
                >
                    {Object.entries(FILTERS).map(([value, label]) => (
                        <option key={value} value={value}>
                            {label}
                        </option>
                    ))}
                </select>
            </div>

            <div className="mt-6 space-y-4">
                {orders.map((order) => (
                    <article key={order.id} className="border border-surface-variant bg-surface-container-lowest p-5">
                        <div className="flex justify-between gap-4 border-b border-surface-variant pb-3">
                            <div>
                                <p className="font-mono text-xs text-on-surface-variant">
                                    Order #{order.number} · {order.created_at}
                                </p>
                                <h2 className="font-space mt-1 text-base font-medium uppercase">{order.summary}</h2>
                            </div>
                            <span className="font-space text-base font-bold">{formatNpr(order.total_paisa)}</span>
                        </div>
                        <div className="mt-3 flex items-center justify-between text-xs">
                            <span className="font-space text-secondary uppercase">
                                {order.status.replace('_', ' ')}
                            </span>
                            <Link href={`/order/${order.number}`} className="font-space uppercase underline">
                                View Details →
                            </Link>
                        </div>
                    </article>
                ))}

                {orders.length === 0 && (
                    <div className="border border-surface-variant bg-surface-container-lowest p-12 text-center">
                        <span className="material-symbols-outlined text-4xl text-outline">inventory_2</span>
                        <h2 className="font-space mt-3 text-lg font-medium uppercase">No Orders Match Your Criteria</h2>
                        <p className="mt-1 text-sm text-on-surface-variant">Nothing in your history for this filter.</p>
                        <Link
                            href="/shop"
                            className="font-space mt-4 inline-block bg-primary px-6 py-2.5 text-xs tracking-widest text-white uppercase"
                        >
                            Browse the Shop
                        </Link>
                    </div>
                )}
            </div>
        </AccountLayout>
    );
}
