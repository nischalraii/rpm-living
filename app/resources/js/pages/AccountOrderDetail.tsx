import { Head, Link } from '@inertiajs/react';

import AccountLayout from '../components/AccountLayout';
import { formatNpr } from '../lib/money';

interface OrderItem {
    name: string;
    variant: string | null;
    quantity: number;
    unit_price_paisa: number;
}

interface OrderDetail {
    number: string;
    name: string;
    email: string;
    phone: string;
    address: string;
    delivery_method: string;
    payment_method: string;
    status: string;
    subtotal_paisa: number;
    shipping_paisa: number;
    total_paisa: number;
    paid_at: string | null;
    created_at: string;
    items: OrderItem[];
}

const STEP_ORDER = ['pending', 'awaiting_payment', 'paid', 'fulfilled'];

export default function AccountOrderDetail({ order }: { order: OrderDetail }) {
    const cancelled = order.status === 'cancelled';
    const current = STEP_ORDER.indexOf(order.status);

    const stepState = (step: string) => {
        if (cancelled) return 'text-on-surface-variant';
        const index = STEP_ORDER.indexOf(step);
        return index <= current ? 'text-emerald-700' : 'text-on-surface-variant';
    };

    return (
        <AccountLayout active="orders">
            <Head title={`Order ${order.number} — RPM LIVING`} />

            <div className="flex flex-wrap items-end justify-between gap-4 border-b border-surface-variant pb-4">
                <div>
                    <Link
                        href="/account/orders"
                        className="font-space text-[10px] tracking-widest text-secondary uppercase hover:underline"
                    >
                        ← Order History
                    </Link>
                    <h1 className="font-space mt-1 text-3xl font-medium tracking-tight uppercase">
                        Order {order.number}
                    </h1>
                    <p className="mt-1 font-mono text-xs text-on-surface-variant">Placed {order.created_at}</p>
                </div>
                <span
                    className={`font-space px-3 py-1 text-[10px] tracking-widest uppercase ${cancelled ? 'bg-error-container text-on-error-container' : 'bg-secondary text-white'}`}
                >
                    {order.status.replace('_', ' ')}
                </span>
            </div>

            <div className="mt-6 border border-surface-variant bg-surface-container-lowest p-5">
                <h2 className="font-space text-sm font-medium uppercase">Tracking</h2>
                {cancelled ? (
                    <p className="mt-2 text-sm text-error">
                        This order was cancelled. Contact support if you were charged.
                    </p>
                ) : (
                    <ol className="mt-3 grid grid-cols-2 gap-3 text-xs md:grid-cols-4">
                        {[
                            ['pending', 'Placed'],
                            ['awaiting_payment', 'Awaiting Payment'],
                            ['paid', 'Paid'],
                            ['fulfilled', 'Fulfilled'],
                        ].map(([step, label]) => (
                            <li
                                key={step}
                                className={`border-t-2 pt-2 ${stepState(step)}`}
                                style={{ borderColor: 'currentColor' }}
                            >
                                <span className="font-space block tracking-widest uppercase">{label}</span>
                            </li>
                        ))}
                    </ol>
                )}
            </div>

            <div className="mt-6 grid grid-cols-1 gap-6 md:grid-cols-2">
                <section className="border border-surface-variant bg-surface-container-lowest p-5">
                    <h2 className="font-space text-sm font-medium uppercase">Delivery</h2>
                    <p className="mt-2 text-sm">{order.name}</p>
                    <p className="text-sm text-on-surface-variant">{order.address}</p>
                    <p className="font-mono mt-2 text-xs">{order.phone}</p>
                    <p className="font-mono mt-1 text-xs text-on-surface-variant">{order.email}</p>
                    <p className="font-space mt-3 text-[10px] tracking-widest text-secondary uppercase">
                        {order.delivery_method === 'express' ? 'Express Courier' : 'Valley Dispatch'}
                    </p>
                </section>

                <section className="border border-surface-variant bg-surface-container-lowest p-5">
                    <h2 className="font-space text-sm font-medium uppercase">Payment</h2>
                    <p className="font-mono mt-2 text-xs uppercase">{order.payment_method}</p>
                    {order.paid_at && <p className="mt-1 text-xs text-on-surface-variant">Paid {order.paid_at}</p>}

                    <dl className="font-mono mt-4 space-y-1 border-t border-surface-variant pt-3 text-sm">
                        <div className="flex justify-between">
                            <dt>Subtotal</dt>
                            <dd>{formatNpr(order.subtotal_paisa)}</dd>
                        </div>
                        <div className="flex justify-between">
                            <dt>Shipping</dt>
                            <dd>{order.shipping_paisa === 0 ? 'FREE' : formatNpr(order.shipping_paisa)}</dd>
                        </div>
                        <div className="font-space flex justify-between border-t border-surface-variant pt-2 text-base font-bold">
                            <dt>Total</dt>
                            <dd>{formatNpr(order.total_paisa)}</dd>
                        </div>
                    </dl>
                </section>
            </div>

            <section className="mt-6 border border-surface-variant bg-surface-container-lowest p-5">
                <h2 className="font-space text-sm font-medium uppercase">Items</h2>
                <div className="mt-3 divide-y divide-surface-variant">
                    {order.items.map((item, index) => (
                        <div
                            key={`${item.name}-${index}`}
                            className="flex items-center justify-between gap-4 py-3 text-sm"
                        >
                            <div>
                                <p className="font-space uppercase">{item.name}</p>
                                <p className="font-mono text-xs text-on-surface-variant">
                                    {item.variant ? `${item.variant} · ` : ''}Qty {item.quantity}
                                </p>
                            </div>
                            <span className="font-mono">{formatNpr(item.unit_price_paisa * item.quantity)}</span>
                        </div>
                    ))}
                </div>
            </section>
        </AccountLayout>
    );
}
