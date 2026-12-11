import { Head } from '@inertiajs/react';
import { useEffect, useRef } from 'react';

import StoreLayout from '../components/StoreLayout';

interface Props {
    action: string;
    fields: [string, string][];
}

/**
 * eSewa's flow is a signed form POST: the server has produced the fields and
 * signature, and the browser submits them to the gateway. The secret never
 * reaches this page.
 */
export default function CheckoutGateway({ action, fields }: Props) {
    const formRef = useRef<HTMLFormElement>(null);

    useEffect(() => {
        formRef.current?.submit();
    }, []);

    return (
        <StoreLayout>
            <Head title="Redirecting to payment — RPM LIVING" />

            <div className="flex w-full flex-col items-center justify-center px-5 py-24 text-center md:px-10 lg:px-16">
                <span className="material-symbols-outlined mb-4 text-4xl text-secondary">lock</span>
                <h1 className="font-space text-2xl font-medium tracking-tight uppercase">Redirecting to Payment</h1>
                <p className="mt-2 max-w-md text-sm text-on-surface-variant">
                    You are being sent to the secure eSewa payment page. Do not close this window.
                </p>

                <form ref={formRef} action={action} method="POST" className="mt-8">
                    {fields.map(([name, value]) => (
                        <input key={name} type="hidden" name={name} value={value} />
                    ))}
                    <button
                        type="submit"
                        className="font-space bg-secondary px-8 py-4 text-xs tracking-widest text-white uppercase transition-colors hover:bg-on-secondary-container"
                    >
                        Continue to eSewa
                    </button>
                </form>
            </div>
        </StoreLayout>
    );
}
