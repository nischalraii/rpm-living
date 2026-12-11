import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

export default function AdminLogin() {
    const form = useForm({
        email: '',
        password: '',
        remember: false,
    });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post('/admin/login');
    };

    return (
        <div className="flex min-h-screen items-center justify-center bg-surface px-5 text-on-surface antialiased">
            <Head title="Admin Login — RPM LIVING" />

            <div className="w-full max-w-md border border-surface-variant bg-surface-container-lowest p-8">
                <p className="font-space text-[10px] font-semibold tracking-widest text-secondary uppercase">
                    RPM LIVING <span className="text-on-surface-variant">Admin</span>
                </p>
                <h1 className="font-space mt-1 text-3xl font-medium tracking-tight uppercase">Admin Login</h1>
                <p className="mt-2 text-sm text-on-surface-variant">
                    Sign in to manage products, orders and cash collection.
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
                    Shopping with us?{' '}
                    <Link href="/login" className="text-secondary underline">
                        Customer sign in
                    </Link>
                </p>
            </div>
        </div>
    );
}
