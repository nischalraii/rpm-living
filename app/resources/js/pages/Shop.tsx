import { Head, usePage } from '@inertiajs/react';
import { useEffect, useRef } from 'react';
import type { FormEvent } from 'react';

import ProductTile from '../components/ProductTile';
import StoreLayout from '../components/StoreLayout';
import type { ProductCard, ShopFilters } from '../lib/types';

interface Props {
    products: ProductCard[];
    filters: ShopFilters;
}

const CATEGORIES = [
    ['', 'All Categories'],
    ['helmets', 'Helmets'],
    ['gear', 'Riding Gear'],
    ['parts', 'Parts'],
    ['accessories', 'Accessories'],
    ['maintenance', 'Maintenance'],
] as const;

const PRICES = [
    ['', 'All Prices'],
    ['under-15k', 'Under NPR 15,000'],
    ['15k-50k', 'NPR 15,000 – 50,000'],
    ['above-50k', 'Above NPR 50,000'],
] as const;

const SORTS = [
    ['featured', 'Featured'],
    ['price-asc', 'Price: Low to High'],
    ['price-desc', 'Price: High to Low'],
] as const;

export default function Shop({ products, filters }: Props) {
    // Filters live in the query string, so every filtered view is linkable.
    const apply = (event: FormEvent<HTMLSelectElement>) => {
        event.currentTarget.form?.requestSubmit();
    };
    const searching = Boolean(filters.q?.trim());
    const searchRef = useRef<HTMLInputElement>(null);
    const { url } = usePage();

    // Arriving from the header Search link (?focus=search) puts the cursor
    // straight in the box; ordinary filtered views leave focus alone.
    useEffect(() => {
        if (new URLSearchParams(url.split('?')[1] ?? '').get('focus') === 'search') {
            searchRef.current?.focus();
        }
    }, [url]);

    return (
        <StoreLayout>
            <Head title="Shop Catalogue — RPM LIVING" />

            <section className="w-full px-5 pt-12 pb-6 md:px-10 lg:px-16">
                <div className="flex flex-col justify-between gap-4 md:flex-row md:items-baseline">
                    <div className="flex items-baseline gap-4">
                        <h1 className="font-space text-3xl font-medium tracking-tight text-on-surface uppercase">
                            Shop Catalogue
                        </h1>
                        <span className="font-mono text-xs text-on-surface-variant uppercase">
                            [{products.length} Units Available]
                        </span>
                    </div>
                    <div className="flex items-center gap-6">
                        <span className="font-mono text-xs tracking-wider text-on-surface-variant uppercase">
                            Kathmandu Studio Edition
                        </span>
                        <span className="h-1.5 w-1.5 rounded-full bg-secondary" />
                        <span className="font-space text-[10px] font-semibold tracking-widest text-on-surface uppercase">
                            NPR / All Duties Inc.
                        </span>
                    </div>
                </div>
            </section>

            <section className="sticky top-16 z-30 w-full border-b border-surface-variant/40 bg-surface/95 px-5 py-4 backdrop-blur-sm md:px-10 lg:px-16">
                <form
                    method="get"
                    action="/shop"
                    className="flex w-full flex-wrap items-center justify-between gap-4 bg-surface-container-low px-4 py-3 sm:px-6"
                >
                    <div className="flex flex-wrap items-center gap-6">
                        <div className="flex flex-col">
                            <label htmlFor="q" className="font-space text-[10px] text-on-surface-variant uppercase">
                                Search
                            </label>
                            <input
                                ref={searchRef}
                                id="q"
                                name="q"
                                type="search"
                                defaultValue={filters.q ?? ''}
                                placeholder="Helmet, carbon, gloves…"
                                className="font-space w-44 bg-transparent py-0 text-sm text-on-surface placeholder:text-on-surface-variant/60 focus:outline-none"
                            />
                            {searching && (
                                <a
                                    href="/shop"
                                    className="font-space mt-1 text-[10px] tracking-wider text-secondary uppercase hover:underline"
                                >
                                    Clear search
                                </a>
                            )}
                        </div>

                        <span className="hidden h-6 w-px bg-surface-variant sm:block" />

                        <div className="flex flex-col">
                            <label
                                htmlFor="category"
                                className="font-space text-[10px] text-on-surface-variant uppercase"
                            >
                                Category
                            </label>
                            <select
                                id="category"
                                name="category"
                                defaultValue={filters.category ?? ''}
                                onChange={apply}
                                className="font-space cursor-pointer bg-transparent py-0 pr-4 text-sm text-on-surface focus:outline-none"
                            >
                                {CATEGORIES.map(([value, label]) => (
                                    <option key={value} value={value}>
                                        {label}
                                    </option>
                                ))}
                            </select>
                        </div>

                        <span className="hidden h-6 w-px bg-surface-variant sm:block" />

                        <div className="flex flex-col">
                            <label htmlFor="price" className="font-space text-[10px] text-on-surface-variant uppercase">
                                Price Range
                            </label>
                            <select
                                id="price"
                                name="price"
                                defaultValue={filters.price ?? ''}
                                onChange={apply}
                                className="font-space cursor-pointer bg-transparent py-0 pr-4 text-sm text-on-surface focus:outline-none"
                            >
                                {PRICES.map(([value, label]) => (
                                    <option key={value} value={value}>
                                        {label}
                                    </option>
                                ))}
                            </select>
                        </div>
                    </div>

                    <div className="flex items-center gap-3">
                        <label htmlFor="sort" className="font-space text-[10px] text-on-surface-variant uppercase">
                            Sort
                        </label>
                        <select
                            id="sort"
                            name="sort"
                            defaultValue={filters.sort}
                            onChange={apply}
                            className="font-mono cursor-pointer bg-transparent text-xs tracking-wider text-on-surface uppercase focus:outline-none"
                        >
                            {SORTS.map(([value, label]) => (
                                <option key={value} value={value}>
                                    {label}
                                </option>
                            ))}
                        </select>
                    </div>
                </form>
            </section>

            <section className="w-full px-5 py-12 md:px-10 lg:px-16">
                {products.length === 0 ? (
                    <p className="font-space text-sm text-on-surface-variant uppercase">
                        {searching
                            ? `No pieces match “${filters.q}”. Try fewer words, or browse the full catalogue.`
                            : 'No pieces match these filters.'}
                    </p>
                ) : (
                    <div className="grid grid-cols-1 gap-x-8 gap-y-12 sm:grid-cols-2 lg:grid-cols-4">
                        {products.map((product) => (
                            <ProductTile key={product.id} product={product} />
                        ))}
                    </div>
                )}
            </section>
        </StoreLayout>
    );
}
