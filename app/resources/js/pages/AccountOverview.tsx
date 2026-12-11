import { Head, Link, router, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import AccountLayout from '../components/AccountLayout';
import { formatNpr } from '../lib/money';

interface Profile {
    name: string;
    email: string;
    phone: string | null;
    member_since: string;
}

interface Vehicle {
    id: number;
    make_model: string;
    year: number | null;
    notes: string | null;
}

interface OrderSummary {
    id: number;
    number: string;
    created_at: string;
    status: string;
    payment_method: string;
    total_paisa: number;
    summary: string;
}

interface Props {
    profile: Profile;
    vehicles: Vehicle[];
    recent: OrderSummary[];
    wishlist_count: number;
}

const field =
    'mt-1 w-full border border-surface-variant bg-surface-container-lowest px-3 py-2 text-sm focus:border-primary focus:outline-none';
const label = 'font-space text-[10px] tracking-widest text-on-surface-variant uppercase';

export default function AccountOverview({ profile, vehicles, recent, wishlist_count }: Props) {
    const profileForm = useForm({ name: profile.name, phone: profile.phone ?? '' });
    const vehicleForm = useForm({ make_model: '', year: '', notes: '' });

    const saveProfile = (event: FormEvent) => {
        event.preventDefault();
        profileForm.post('/account/profile', { preserveScroll: true });
    };

    const addVehicle = (event: FormEvent) => {
        event.preventDefault();
        vehicleForm.post('/account/vehicles', { preserveScroll: true, onSuccess: () => vehicleForm.reset() });
    };

    const deleteVehicle = (id: number) => {
        if (window.confirm('Remove this motorcycle?')) {
            router.post(`/account/vehicles/${id}/delete`, {}, { preserveScroll: true });
        }
    };

    return (
        <AccountLayout active="profile">
            <Head title="Account — RPM LIVING" />

            <div className="flex flex-wrap items-end justify-between gap-4 border-b border-surface-variant pb-4">
                <div>
                    <span className="font-space text-[10px] font-semibold tracking-widest text-secondary uppercase">
                        Account
                    </span>
                    <h1 className="font-space text-3xl font-medium tracking-tight uppercase">Profile &amp; Vehicles</h1>
                </div>
                <span className="font-mono text-xs text-on-surface-variant">Since {profile.member_since}</span>
            </div>

            <section className="mt-6 border border-surface-variant bg-surface-container-lowest p-6">
                <h2 className="font-space text-sm font-medium uppercase">Profile</h2>
                <form onSubmit={saveProfile} className="mt-4 grid grid-cols-1 gap-4 md:grid-cols-2">
                    <div>
                        <label htmlFor="name" className={label}>
                            Name
                        </label>
                        <input
                            id="name"
                            value={profileForm.data.name}
                            onChange={(event) => profileForm.setData('name', event.target.value)}
                            className={field}
                        />
                        {profileForm.errors.name && (
                            <p className="mt-1 text-xs text-error">{profileForm.errors.name}</p>
                        )}
                    </div>
                    <div>
                        <label htmlFor="phone" className={label}>
                            Phone
                        </label>
                        <input
                            id="phone"
                            value={profileForm.data.phone}
                            onChange={(event) => profileForm.setData('phone', event.target.value)}
                            className={field}
                        />
                    </div>
                    <div>
                        <span className={label}>Email</span>
                        <p className="mt-2 font-mono text-sm">{profile.email}</p>
                    </div>
                    <div className="flex items-end">
                        <button
                            type="submit"
                            disabled={profileForm.processing}
                            className="font-space bg-secondary px-6 py-3 text-[10px] tracking-widest text-white uppercase hover:bg-on-secondary-container disabled:opacity-50"
                        >
                            Save Profile
                        </button>
                    </div>
                </form>
            </section>

            <section className="mt-8">
                <div className="flex items-baseline justify-between">
                    <h2 className="font-space text-lg font-medium uppercase">Saved Garage</h2>
                    <Link href="/account/wishlist" className="text-xs text-secondary hover:underline">
                        Wishlist ({wishlist_count})
                    </Link>
                </div>

                <div className="mt-3 space-y-3">
                    {vehicles.map((vehicle) => (
                        <div key={vehicle.id} className="border border-surface-variant bg-surface-container-lowest p-4">
                            <div className="flex items-center justify-between gap-4">
                                <div>
                                    <p className="font-space text-sm font-medium uppercase">{vehicle.make_model}</p>
                                    <p className="font-mono text-xs text-on-surface-variant">
                                        {vehicle.year ?? 'Year unknown'}
                                        {vehicle.notes ? ` · ${vehicle.notes}` : ''}
                                    </p>
                                </div>
                                <button
                                    type="button"
                                    onClick={() => deleteVehicle(vehicle.id)}
                                    className="font-space text-[10px] tracking-widest text-error uppercase hover:underline"
                                >
                                    Remove
                                </button>
                            </div>

                            <details className="mt-2">
                                <summary className="cursor-pointer text-xs text-secondary">Edit</summary>
                                <VehicleEdit vehicle={vehicle} />
                            </details>
                        </div>
                    ))}

                    {vehicles.length === 0 && (
                        <p className="border border-surface-variant bg-surface-container-lowest p-4 text-sm text-on-surface-variant">
                            No motorcycles saved yet.
                        </p>
                    )}
                </div>

                <form
                    onSubmit={addVehicle}
                    className="mt-4 grid grid-cols-1 gap-3 border border-surface-variant bg-surface-container-lowest p-4 md:grid-cols-4"
                >
                    <div className="md:col-span-2">
                        <label htmlFor="make_model" className={label}>
                            Make &amp; Model
                        </label>
                        <input
                            id="make_model"
                            value={vehicleForm.data.make_model}
                            onChange={(event) => vehicleForm.setData('make_model', event.target.value)}
                            placeholder="RE Continental GT 650"
                            className={field}
                        />
                        {vehicleForm.errors.make_model && (
                            <p className="mt-1 text-xs text-error">{vehicleForm.errors.make_model}</p>
                        )}
                    </div>
                    <div>
                        <label htmlFor="year" className={label}>
                            Year
                        </label>
                        <input
                            id="year"
                            type="number"
                            value={vehicleForm.data.year}
                            onChange={(event) => vehicleForm.setData('year', event.target.value)}
                            className={field}
                        />
                    </div>
                    <div className="flex items-end">
                        <button
                            type="submit"
                            className="font-space w-full bg-primary px-4 py-2.5 text-[10px] tracking-widest text-white uppercase hover:bg-secondary"
                        >
                            Add Bike
                        </button>
                    </div>
                </form>
            </section>

            <section className="mt-8">
                <div className="flex items-baseline justify-between">
                    <h2 className="font-space text-lg font-medium uppercase">Recent Orders</h2>
                    <Link href="/account/orders" className="text-xs text-secondary hover:underline">
                        All orders
                    </Link>
                </div>

                <div className="mt-3 space-y-3">
                    {recent.map((order) => (
                        <article
                            key={order.id}
                            className="border border-surface-variant bg-surface-container-lowest p-4"
                        >
                            <div className="flex justify-between gap-4 border-b border-surface-variant pb-2">
                                <div>
                                    <p className="font-mono text-xs text-on-surface-variant">
                                        {order.number} · {order.created_at}
                                    </p>
                                    <p className="font-space mt-1 text-sm font-medium uppercase">{order.summary}</p>
                                </div>
                                <span className="font-space font-bold">{formatNpr(order.total_paisa)}</span>
                            </div>
                            <div className="mt-2 flex items-center justify-between text-xs">
                                <span className="font-space text-secondary uppercase">
                                    {order.status.replace('_', ' ')}
                                </span>
                                <Link href={`/order/${order.number}`} className="font-space uppercase underline">
                                    View Details →
                                </Link>
                            </div>
                        </article>
                    ))}

                    {recent.length === 0 && (
                        <p className="border border-surface-variant bg-surface-container-lowest p-4 text-sm text-on-surface-variant">
                            No orders yet.{' '}
                            <Link href="/shop" className="text-secondary underline">
                                Start shopping
                            </Link>
                            .
                        </p>
                    )}
                </div>
            </section>
        </AccountLayout>
    );
}

function VehicleEdit({ vehicle }: { vehicle: Vehicle }) {
    const form = useForm({
        make_model: vehicle.make_model,
        year: vehicle.year ? String(vehicle.year) : '',
        notes: vehicle.notes ?? '',
    });

    return (
        <form
            onSubmit={(event) => {
                event.preventDefault();
                form.post(`/account/vehicles/${vehicle.id}`, { preserveScroll: true });
            }}
            className="mt-3 grid grid-cols-1 gap-3 md:grid-cols-4"
        >
            <input
                value={form.data.make_model}
                onChange={(event) => form.setData('make_model', event.target.value)}
                className={field}
            />
            <input
                value={form.data.year}
                onChange={(event) => form.setData('year', event.target.value)}
                placeholder="Year"
                className={field}
            />
            <input
                value={form.data.notes}
                onChange={(event) => form.setData('notes', event.target.value)}
                placeholder="Notes"
                className={field}
            />
            <button
                type="submit"
                className="font-space bg-surface-container px-4 py-2 text-[10px] tracking-widest uppercase hover:bg-surface-container-high"
            >
                Save
            </button>
        </form>
    );
}
