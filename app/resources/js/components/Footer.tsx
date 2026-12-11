import { Link, usePage } from '@inertiajs/react';

export default function Footer() {
    const { props } = usePage<{ auth_user: { is_admin: boolean } | null }>();
    // Stage 14 (D15): admins have no saved addresses to link to.
    const isAdmin = Boolean(props.auth_user?.is_admin);
    return (
        <footer className="mt-auto w-full border-t border-[#E5E3DD] bg-[#F7F6F2] py-12">
            <div className="flex w-full flex-col items-baseline justify-between gap-6 px-5 md:flex-row md:px-10 lg:px-16">
                <div className="flex flex-col gap-1">
                    <span className="font-space text-lg font-medium tracking-tight text-on-surface uppercase">
                        RPM LIVING
                    </span>
                    <span className="font-mono text-xs text-on-surface-variant">Kathmandu • Nepal (NPR)</span>
                </div>
                <nav className="font-space flex flex-wrap items-center gap-6 text-[11px] tracking-wider text-on-surface-variant uppercase">
                    <Link href="/shop" className="transition-colors hover:text-on-surface">
                        Shop
                    </Link>
                    {!isAdmin && (
                        <Link
                            href="/account/addresses"
                            title="Saved addresses arrive in stage 08"
                            className="transition-colors hover:text-on-surface"
                        >
                            Saved Addresses
                        </Link>
                    )}
                    <a
                        href="mailto:concierge@rpmliving.com.np"
                        title="+977 1 4410000"
                        className="transition-colors hover:text-on-surface"
                    >
                        Contact
                    </a>
                    <span className="cursor-default">Shipping &amp; Returns</span>
                    <a
                        href="https://instagram.com"
                        target="_blank"
                        rel="noreferrer"
                        className="transition-colors hover:text-on-surface"
                    >
                        Instagram
                    </a>
                    <span className="cursor-default">Privacy Policy</span>
                </nav>
            </div>
        </footer>
    );
}
