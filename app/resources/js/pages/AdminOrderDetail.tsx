import { Head, Link, router } from '@inertiajs/react';

import AdminLayout from '../components/AdminLayout';
import { formatNpr } from '../lib/money';

interface OrderItem {
    name: string;
    variant: string | null;
    quantity: number;
    unit_price_paisa: number;
}

interface OrderDetail {
    id: number;
    number: string;
    name: string;
    email: string;
    phone: string;
    address: string;
    delivery_method: string;
    payment_method: 'cod' | 'esewa' | 'khalti';
    status: 'pending' | 'awaiting_payment' | 'paid' | 'fulfilled' | 'cancelled';
    subtotal_paisa: number;
    shipping_paisa: number;
    total_paisa: number;
    gateway_ref: string | null;
    paid_at: string | null;
    created_at: string;
    items: OrderItem[];
}

const statusStyles: Record<string, string> = {
    pending: 'bg-surface-container text-on-surface',
    awaiting_payment: 'bg-surface-container text-on-surface',
    paid: 'bg-secondary text-white',
    fulfilled: 'bg-primary text-white',
    cancelled: 'bg-error-container text-on-error-container',
};

export default function AdminOrderDetail({ order }: { order: OrderDetail }) {
    const act = (action: 'collect' | 'fulfill' | 'cancel') => {
        router.post(`/admin/orders/${order.id}/${action}`, {}, { preserveScroll: true });
    };

    const canCollect =
        order.payment_method === 'cod' &&
        order.status !== 'paid' &&
        order.status !== 'fulfilled' &&
        order.status !== 'cancelled';
    const canFulfill = order.status === 'paid';
    const canCancel = order.status === 'pending' || order.status === 'awaiting_payment';

    return (
        <AdminLayout active="orders">
            <Head title={`Order ${order.number} — RPM LIVING`} />

            <div className="flex flex-wrap items-end justify-between gap-4">
                <div>
                    <Link
                        href="/admin/orders"
                        className="font-space text-[10px] tracking-widest text-secondary uppercase hover:underline"
                    >
                        ← Orders
                    </Link>
                    <h1 className="font-space mt-1 text-3xl font-medium tracking-tight uppercase">{order.number}</h1>
                    <p className="mt-1 text-xs text-on-surface-variant">Placed {order.created_at}</p>
                </div>
                <span
                    className={`font-space px-3 py-2 text-[10px] tracking-widest uppercase ${statusStyles[order.status] ?? ''}`}
                >
                    {order.status.replace('_', ' ')}
                </span>
            </div>

            <div className="mt-8 grid grid-cols-1 gap-6 lg:grid-cols-12">
                <div className="space-y-6 lg:col-span-8">
                    <div className="border border-surface-variant bg-surface-container-lowest p-5">
                        <h2 className="font-space text-sm font-medium uppercase">Items</h2>
                        <table className="mt-3 w-full border-collapse text-sm">
                            <tbody>
                                {order.items.map((item, index) => (
                                    <tr
                                        key={`${item.name}-${index}`}
                                        className="border-b border-surface-variant last:border-0"
                                    >
                                        <td className="py-2">
                                            <p className="font-medium">{item.name}</p>
                                            {item.variant && (
                                                <p className="text-xs text-on-surface-variant">{item.variant}</p>
                                            )}
                                        </td>
                                        <td className="py-2 text-xs text-on-surface-variant">× {item.quantity}</td>
                                        <td className="font-space py-2 text-right font-bold">
                                            {formatNpr(item.unit_price_paisa * item.quantity)}
                                        </td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>

                        <div className="font-mono mt-4 space-y-1 border-t border-surface-variant pt-3 text-xs">
                            <div className="flex justify-between">
                                <span>Subtotal</span>
                                <span>{formatNpr(order.subtotal_paisa)}</span>
                            </div>
                            <div className="flex justify-between">
                                <span>Delivery</span>
                                <span>{order.shipping_paisa === 0 ? 'FREE' : formatNpr(order.shipping_paisa)}</span>
                            </div>
                            <div className="font-space flex justify-between pt-2 text-base font-bold">
                                <span>Total</span>
                                <span>{formatNpr(order.total_paisa)}</span>
                            </div>
                        </div>
                    </div>

                    <div className="border border-surface-variant bg-surface-container-lowest p-5">
                        <h2 className="font-space text-sm font-medium uppercase">Actions</h2>
                        <div className="mt-3 flex flex-wrap gap-3">
                            <button
                                type="button"
                                onClick={() => act('collect')}
                                disabled={!canCollect}
                                className="font-space bg-primary px-5 py-3 text-[10px] tracking-widest text-white uppercase hover:bg-secondary disabled:cursor-not-allowed disabled:opacity-40"
                            >
                                Mark COD Cash Collected
                            </button>
                            <button
                                type="button"
                                onClick={() => act('fulfill')}
                                disabled={!canFulfill}
                                className="font-space bg-secondary px-5 py-3 text-[10px] tracking-widest text-white uppercase hover:bg-on-secondary-container disabled:cursor-not-allowed disabled:opacity-40"
                            >
                                Mark Fulfilled
                            </button>
                            <button
                                type="button"
                                onClick={() => act('cancel')}
                                disabled={!canCancel}
                                className="font-space border border-error px-5 py-3 text-[10px] tracking-widest text-error uppercase hover:bg-error-container disabled:cursor-not-allowed disabled:opacity-40"
                            >
                                Cancel Order
                            </button>
                        </div>
                        <p className="mt-3 text-xs text-on-surface-variant">
                            Cash collection uses the same paid transition as the storefront: it sets paid, records the
                            time and decrements stock once. Cancelling does not restock in v1 — adjust stock on the
                            product page.
                        </p>
                    </div>
                </div>

                <aside className="space-y-4 lg:col-span-4">
                    <div className="border border-surface-variant bg-surface-container-lowest p-5 text-sm">
                        <h2 className="font-space text-sm font-medium uppercase">Customer</h2>
                        <p className="mt-3 font-medium">{order.name}</p>
                        <p className="text-on-surface-variant">{order.email}</p>
                        <p className="text-on-surface-variant">{order.phone}</p>
                        <p className="mt-3 text-on-surface-variant">{order.address}</p>
                    </div>

                    <div className="border border-surface-variant bg-surface-container-lowest p-5 text-sm">
                        <h2 className="font-space text-sm font-medium uppercase">Payment</h2>
                        <dl className="mt-3 space-y-2">
                            <div className="flex justify-between gap-3">
                                <dt className="text-on-surface-variant">Method</dt>
                                <dd className="uppercase">{order.payment_method}</dd>
                            </div>
                            <div className="flex justify-between gap-3">
                                <dt className="text-on-surface-variant">Delivery</dt>
                                <dd className="uppercase">{order.delivery_method}</dd>
                            </div>
                            <div className="flex justify-between gap-3">
                                <dt className="text-on-surface-variant">Gateway ref</dt>
                                <dd className="font-mono text-xs">{order.gateway_ref ?? '—'}</dd>
                            </div>
                            <div className="flex justify-between gap-3">
                                <dt className="text-on-surface-variant">Paid at</dt>
                                <dd className="text-xs">{order.paid_at ?? 'Not paid'}</dd>
                            </div>
                        </dl>
                    </div>
                </aside>
            </div>
        </AdminLayout>
    );
}
