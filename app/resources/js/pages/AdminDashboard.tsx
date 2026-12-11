import { Head, Link } from '@inertiajs/react';

import AdminLayout from '../components/AdminLayout';
import { formatNpr } from '../lib/money';

interface RecentOrder {
    id: number;
    number: string;
    name: string;
    total_paisa: number;
    status: string;
    payment_method: string;
}

interface Props {
    order_count: number;
    revenue_paisa: number;
    unpaid_cod: number;
    recent: RecentOrder[];
}

const statusStyles: Record<string, string> = {
    pending: 'bg-surface-container text-on-surface',
    awaiting_payment: 'bg-surface-container text-on-surface',
    paid: 'bg-secondary text-white',
    fulfilled: 'bg-primary text-white',
    cancelled: 'bg-error-container text-on-error-container',
};

export default function AdminDashboard({ order_count, revenue_paisa, unpaid_cod, recent }: Props) {
    const stats = [
        { label: 'Orders', value: order_count.toLocaleString(), href: '/admin/orders' },
        { label: 'Revenue (paid + fulfilled)', value: formatNpr(revenue_paisa), href: '/admin/orders' },
        { label: 'Unpaid COD orders', value: unpaid_cod.toLocaleString(), href: '/admin/orders?payment=cod' },
    ];

    return (
        <AdminLayout active="dashboard">
            <Head title="Admin — RPM LIVING" />

            <div className="flex items-end justify-between gap-4">
                <div>
                    <span className="font-space text-[10px] font-semibold tracking-widest text-secondary uppercase">
                        Operations
                    </span>
                    <h1 className="font-space text-3xl font-medium tracking-tight uppercase">Dashboard</h1>
                </div>
                <Link
                    href="/admin/products/create"
                    className="font-space bg-primary px-5 py-3 text-[11px] tracking-widest text-white uppercase hover:bg-secondary"
                >
                    New Product
                </Link>
            </div>

            <div className="mt-8 grid grid-cols-1 gap-4 md:grid-cols-3">
                {stats.map((stat) => (
                    <Link
                        key={stat.label}
                        href={stat.href}
                        className="border border-surface-variant bg-surface-container-lowest p-5 hover:border-primary"
                    >
                        <span className="font-space text-[10px] tracking-widest text-on-surface-variant uppercase">
                            {stat.label}
                        </span>
                        <p className="font-space mt-2 text-2xl font-bold">{stat.value}</p>
                    </Link>
                ))}
            </div>

            <div className="mt-10">
                <div className="flex items-baseline justify-between">
                    <h2 className="font-space text-lg font-medium uppercase">Recent Orders</h2>
                    <Link href="/admin/orders" className="text-xs text-secondary hover:underline">
                        All orders
                    </Link>
                </div>

                {recent.length === 0 ? (
                    <p className="mt-4 border border-surface-variant bg-surface-container-lowest p-6 text-sm text-on-surface-variant">
                        No orders yet.
                    </p>
                ) : (
                    <table className="mt-4 w-full border-collapse text-sm">
                        <thead>
                            <tr className="border-b border-surface-variant text-left">
                                <th className="font-space py-2 text-[10px] tracking-widest text-on-surface-variant uppercase">
                                    Order
                                </th>
                                <th className="font-space py-2 text-[10px] tracking-widest text-on-surface-variant uppercase">
                                    Customer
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
                            {recent.map((order) => (
                                <tr key={order.id} className="border-b border-surface-variant">
                                    <td className="py-3">
                                        <Link
                                            href={`/admin/orders/${order.id}`}
                                            className="font-mono text-xs hover:text-secondary"
                                        >
                                            {order.number}
                                        </Link>
                                    </td>
                                    <td className="py-3">{order.name}</td>
                                    <td className="py-3 text-xs uppercase">{order.payment_method}</td>
                                    <td className="py-3">
                                        <span
                                            className={`font-space px-2 py-1 text-[9px] tracking-widest uppercase ${statusStyles[order.status] ?? ''}`}
                                        >
                                            {order.status.replace('_', ' ')}
                                        </span>
                                    </td>
                                    <td className="font-space py-3 text-right font-bold">
                                        {formatNpr(order.total_paisa)}
                                    </td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                )}
            </div>
        </AdminLayout>
    );
}
