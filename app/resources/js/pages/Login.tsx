import { Head, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import StoreLayout from '../components/StoreLayout';

export default function Login() {
    const form = useForm({
        email: '',
        password: '',
        remember: false,
    });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post('/login');
    };

    return (
        <StoreLayout>
            <Head title="Sign In — RPM LIVING" />

            <div className="flex flex-1 items-center justify-center px-5 py-16">
                <div className="w-full max-w-md border border-surface-variant bg-surface-container-lowest p-8">
                    <p className="font-space text-[10px] font-semibold tracking-widest text-secondary uppercase">
                        RPM LIVING
                    </p>
                    <h1 className="font-space mt-1 text-3xl font-medium tracking-tight uppercase">Sign In</h1>
                    <p className="mt-2 text-sm text-on-surface-variant">
                        Welcome back. Sign in to your account, orders and wishlist.
                    </p>

                    <form onSubmit={submit} className="mt-8 space-y-4">
                        <div>
                            <label
                                htmlFor="email"
                                className="font-space text-[10px] tracking-widest text-on-surface-variant uppercase"
                            >
                                Email
                            </label>
                            <input
                                id="email"
                                type="email"
                                autoComplete="username"
                                value={form.data.email}
                                onChange={(event) => form.setData('email', event.target.value)}
                                className="mt-1 w-full border border-surface-variant bg-surface-container-lowest px-3 py-2 text-sm focus:border-primary focus:outline-none"
                            />
                            {form.errors.email && <p className="mt-1 text-xs text-error">{form.errors.email}</p>}
                        </div>

                        <div>
                            <label
                                htmlFor="password"
                                className="font-space text-[10px] tracking-widest text-on-surface-variant uppercase"
                            >
                                Password
                            </label>
                            <input
                                id="password"
                                type="password"
                                autoComplete="current-password"
                                value={form.data.password}
                                onChange={(event) => form.setData('password', event.target.value)}
                                className="mt-1 w-full border border-surface-variant bg-surface-container-lowest px-3 py-2 text-sm focus:border-primary focus:outline-none"
                            />
                            {form.errors.password && <p className="mt-1 text-xs text-error">{form.errors.password}</p>}
                        </div>

                        <label className="flex items-center gap-2 text-sm text-on-surface-variant">
                            <input
                                type="checkbox"
                                checked={form.data.remember}
                                onChange={(event) => form.setData('remember', event.target.checked)}
                                className="accent-primary"
                            />
                            Remember me
                        </label>

                        <button
                            type="submit"
                            disabled={form.processing}
                            className="font-space w-full bg-secondary py-4 text-xs tracking-widest text-white uppercase transition-colors hover:bg-on-secondary-container disabled:opacity-50"
                        >
                            Sign In
                        </button>
                    </form>

                    <p className="mt-4 text-xs text-on-surface-variant">
                        New to RPM LIVING?{' '}
                        <a href="/register" className="text-secondary underline">
                            Register
                        </a>
                    </p>
                </div>
            </div>
        </StoreLayout>
    );
}
