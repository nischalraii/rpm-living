import { Head, Link } from '@inertiajs/react';

import AdminLayout from '../components/AdminLayout';
import { formatNpr } from '../lib/money';

interface OrderRow {
    id: number;
    number: string;
    name: string;
    email: string;
    total_paisa: number;
    status: string;
    payment_method: string;
    created_at: string;
}

interface Filters {
    status: string | null;
    payment: string | null;
    q: string | null;
}

interface Props {
    orders: OrderRow[];
    filters: Filters;
}

const statusStyles: Record<string, string> = {
    pending: 'bg-surface-container text-on-surface',
    awaiting_payment: 'bg-surface-container text-on-surface',
    paid: 'bg-secondary text-white',
    fulfilled: 'bg-primary text-white',
    cancelled: 'bg-error-container text-on-error-container',
};

const statuses = ['pending', 'awaiting_payment', 'paid', 'fulfilled', 'cancelled'];
const payments = ['cod', 'esewa', 'khalti'];

export default function AdminOrders({ orders, filters }: Props) {
    return (
        <AdminLayout active="orders">
            <Head title="Admin Orders — RPM LIVING" />

            <div>
                <span className="font-space text-[10px] font-semibold tracking-widest text-secondary uppercase">
                    Fulfilment
                </span>
                <h1 className="font-space text-3xl font-medium tracking-tight uppercase">Orders</h1>
            </div>

            <form
                method="get"
                action="/admin/orders"
                className="mt-6 flex flex-wrap items-end gap-3 border border-surface-variant bg-surface-container-lowest p-4"
            >
                <div className="min-w-48 flex-1">
                    <label
                        htmlFor="q"
                        className="font-space text-[10px] tracking-widest text-on-surface-variant uppercase"
                    >
                        Search
                    </label>
                    <input
                        id="q"
                        name="q"
                        defaultValue={filters.q ?? ''}
                        placeholder="Number, name or phone"
                        className="mt-1 w-full border border-surface-variant px-3 py-2 text-sm"
                    />
                </div>
                <div>
                    <label
                        htmlFor="status"
                        className="font-space text-[10px] tracking-widest text-on-surface-variant uppercase"
                    >
                        Status
                    </label>
                    <select
                        id="status"
                        name="status"
                        defaultValue={filters.status ?? ''}
                        className="mt-1 border border-surface-variant px-3 py-2 text-sm"
                    >
                        <option value="">All</option>
                        {statuses.map((status) => (
                            <option key={status} value={status}>
                                {status.replace('_', ' ')}
                            </option>
                        ))}
                    </select>
                </div>
                <div>
                    <label
                        htmlFor="payment"
                        className="font-space text-[10px] tracking-widest text-on-surface-variant uppercase"
                    >
                        Payment
                    </label>
                    <select
                        id="payment"
                        name="payment"
                        defaultValue={filters.payment ?? ''}
                        className="mt-1 border border-surface-variant px-3 py-2 text-sm"
                    >
                        <option value="">All</option>
                        {payments.map((payment) => (
                            <option key={payment} value={payment}>
                                {payment}
                            </option>
                        ))}
                    </select>
                </div>
                <button
                    type="submit"
                    className="font-space bg-secondary px-5 py-2 text-[10px] tracking-widest text-white uppercase hover:bg-on-secondary-container"
                >
                    Filter
                </button>
            </form>

            <div className="mt-6 overflow-x-auto">
                <table className="w-full border-collapse text-sm">
                    <thead>
                        <tr className="border-b border-surface-variant text-left">
                            <th className="font-space py-2 text-[10px] tracking-widest text-on-surface-variant uppercase">
                                Order
                            </th>
                            <th className="font-space py-2 text-[10px] tracking-widest text-on-surface-variant uppercase">
                                Customer
                            </th>
                            <th className="font-space py-2 text-[10px] tracking-widest text-on-surface-variant uppercase">
                                Placed
                            </th>
                            <th className="font-space py-2 text-[10px] tracking-widest text-on-surface-variant uppercase">
                                Payment
                            </th>
                            <th className="font-space py-2 text-[10px] tracking-widest text-on-surface-variant uppercase">
                                Status
                            </th>
                            <th className="font-space py-2 text-right text-[10px] tracking-widest text-on-surface-variant uppercase">
                                Total
                            </th>
                        </tr>
                    </thead>
                    <tbody>
                        {orders.map((order) => (
                            <tr key={order.id} className="border-b border-surface-variant">
                                <td className="py-3">
                                    <Link
                                        href={`/admin/orders/${order.id}`}
                                        className="font-mono text-xs hover:text-secondary"
                                    >
                                        {order.number}
                                    </Link>
                                </td>
                                <td className="py-3">
                                    <p>{order.name}</p>
                                    <p className="text-xs text-on-surface-variant">{order.email}</p>
                                </td>
                                <td className="py-3 text-xs text-on-surface-variant">{order.created_at}</td>
                                <td className="py-3 text-xs uppercase">{order.payment_method}</td>
                                <td className="py-3">
                                    <span
                                        className={`font-space px-2 py-1 text-[9px] tracking-widest uppercase ${statusStyles[order.status] ?? ''}`}
                                    >
                                        {order.status.replace('_', ' ')}
                                    </span>
                                </td>
                                <td className="font-space py-3 text-right font-bold">{formatNpr(order.total_paisa)}</td>
                            </tr>
                        ))}
                    </tbody>
                </table>

                {orders.length === 0 && (
                    <p className="mt-4 border border-surface-variant bg-surface-container-lowest p-6 text-sm text-on-surface-variant">
                        No orders match these filters.
                    </p>
                )}
            </div>
        </AdminLayout>
    );
}
