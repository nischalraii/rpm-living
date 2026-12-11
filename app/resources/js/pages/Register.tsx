import { Head, Link, useForm, usePage } from '@inertiajs/react';
import type { FormEvent } from 'react';

import StoreLayout from '../components/StoreLayout';

export default function Register() {
    const { props } = usePage<{ [key: string]: unknown; auth_error?: string | null }>();
    const form = useForm({
        name: '',
        email: '',
        password: '',
        password_confirmation: '',
    });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post('/register');
    };

    const field =
        'mt-1 w-full border border-surface-variant bg-surface-container-lowest px-3 py-2 text-sm focus:border-primary focus:outline-none';
    const label = 'font-space text-[10px] tracking-widest text-on-surface-variant uppercase';

    return (
        <StoreLayout>
            <Head title="Create Account — RPM LIVING" />

            <div className="flex flex-1 items-center justify-center px-5 py-16">
                <div className="w-full max-w-md border border-surface-variant bg-surface-container-lowest p-8">
                    <Link
                        href="/"
                        className="font-space text-[10px] font-semibold tracking-widest text-secondary uppercase"
                    >
                        RPM LIVING
                    </Link>
                    <h1 className="font-space mt-1 text-3xl font-medium tracking-tight uppercase">Create Account</h1>
                    <p className="mt-2 text-sm text-on-surface-variant">
                        Save addresses, keep a wishlist and follow your orders.
                    </p>

                    {props.auth_error && (
                        <p className="mt-4 border border-error/30 bg-error-container p-3 text-sm text-on-error-container">
                            {props.auth_error}
                        </p>
                    )}

                    <form onSubmit={submit} className="mt-6 space-y-4">
                        <div>
                            <label htmlFor="name" className={label}>
                                Name
                            </label>
                            <input
                                id="name"
                                value={form.data.name}
                                onChange={(event) => form.setData('name', event.target.value)}
                                className={field}
                            />
                            {form.errors.name && <p className="mt-1 text-xs text-error">{form.errors.name}</p>}
                        </div>
                        <div>
                            <label htmlFor="email" className={label}>
                                Email
                            </label>
                            <input
                                id="email"
                                type="email"
                                value={form.data.email}
                                onChange={(event) => form.setData('email', event.target.value)}
                                className={field}
                            />
                            {form.errors.email && <p className="mt-1 text-xs text-error">{form.errors.email}</p>}
                        </div>
                        <div>
                            <label htmlFor="password" className={label}>
                                Password
                            </label>
                            <input
                                id="password"
                                type="password"
                                value={form.data.password}
                                onChange={(event) => form.setData('password', event.target.value)}
                                className={field}
                            />
                            {form.errors.password && <p className="mt-1 text-xs text-error">{form.errors.password}</p>}
                        </div>
                        <div>
                            <label htmlFor="password_confirmation" className={label}>
                                Confirm Password
                            </label>
                            <input
                                id="password_confirmation"
                                type="password"
                                value={form.data.password_confirmation}
                                onChange={(event) => form.setData('password_confirmation', event.target.value)}
                                className={field}
                            />
                        </div>

                        <button
                            type="submit"
                            disabled={form.processing}
                            className="font-space w-full bg-secondary py-4 text-xs tracking-widest text-white uppercase transition-colors hover:bg-on-secondary-container disabled:opacity-50"
                        >
                            Create Account
                        </button>
                    </form>

                    <p className="mt-4 text-xs text-on-surface-variant">
                        Already registered?{' '}
                        <Link href="/login" className="text-secondary underline">
                            Sign in
                        </Link>
                    </p>
                </div>
            </div>
        </StoreLayout>
    );
}
