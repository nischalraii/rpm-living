import { Head, Link, router } from '@inertiajs/react';

import AdminLayout from '../components/AdminLayout';
import { formatNpr } from '../lib/money';

interface ProductRow {
    id: number;
    name: string;
    slug: string;
    category: string;
    price_paisa: number;
    stock: number;
    variant_count: number;
    is_active: boolean;
    image_url: string;
}

interface Filters {
    q: string | null;
    category: string | null;
    active: string | null;
}

interface Props {
    products: ProductRow[];
    categories: string[];
    filters: Filters;
}

export default function AdminProducts({ products, categories, filters }: Props) {
    const toggle = (id: number) => router.post(`/admin/products/${id}/toggle`, {}, { preserveScroll: true });
    const destroy = (id: number, name: string) => {
        if (window.confirm(`Delete ${name}? This cannot be undone.`)) {
            router.post(`/admin/products/${id}/delete`, {}, { preserveScroll: true });
        }
    };

    return (
        <AdminLayout active="products">
            <Head title="Admin Products — RPM LIVING" />

            <div className="flex items-end justify-between gap-4">
                <div>
                    <span className="font-space text-[10px] font-semibold tracking-widest text-secondary uppercase">
                        Catalogue
                    </span>
                    <h1 className="font-space text-3xl font-medium tracking-tight uppercase">Products</h1>
                </div>
                <Link
                    href="/admin/products/create"
                    className="font-space bg-primary px-5 py-3 text-[11px] tracking-widest text-white uppercase hover:bg-secondary"
                >
                    New Product
                </Link>
            </div>

            <form
                method="get"
                action="/admin/products"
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
                        placeholder="Product name"
                        className="mt-1 w-full border border-surface-variant px-3 py-2 text-sm"
                    />
                </div>
                <div>
                    <label
                        htmlFor="category"
                        className="font-space text-[10px] tracking-widest text-on-surface-variant uppercase"
                    >
                        Category
                    </label>
                    <select
                        id="category"
                        name="category"
                        defaultValue={filters.category ?? ''}
                        className="mt-1 border border-surface-variant px-3 py-2 text-sm"
                    >
                        <option value="">All</option>
                        {categories.map((category) => (
                            <option key={category} value={category}>
                                {category}
                            </option>
                        ))}
                    </select>
                </div>
                <div>
                    <label
                        htmlFor="active"
                        className="font-space text-[10px] tracking-widest text-on-surface-variant uppercase"
                    >
                        State
                    </label>
                    <select
                        id="active"
                        name="active"
                        defaultValue={filters.active ?? ''}
                        className="mt-1 border border-surface-variant px-3 py-2 text-sm"
                    >
                        <option value="">All</option>
                        <option value="active">Active</option>
                        <option value="inactive">Inactive</option>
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
                                Product
                            </th>
                            <th className="font-space py-2 text-[10px] tracking-widest text-on-surface-variant uppercase">
                                Category
                            </th>
                            <th className="font-space py-2 text-[10px] tracking-widest text-on-surface-variant uppercase">
                                Price
                            </th>
                            <th className="font-space py-2 text-[10px] tracking-widest text-on-surface-variant uppercase">
                                Stock
                            </th>
                            <th className="font-space py-2 text-[10px] tracking-widest text-on-surface-variant uppercase">
                                State
                            </th>
                            <th className="font-space py-2 text-right text-[10px] tracking-widest text-on-surface-variant uppercase">
                                Actions
                            </th>
                        </tr>
                    </thead>
                    <tbody>
                        {products.map((product) => (
                            <tr key={product.id} className="border-b border-surface-variant">
                                <td className="py-3">
                                    <div className="flex items-center gap-3">
                                        <img
                                            src={product.image_url}
                                            alt={product.name}
                                            className="h-12 w-12 bg-surface-container object-cover"
                                        />
                                        <div>
                                            <p className="font-space text-sm font-medium uppercase">{product.name}</p>
                                            <p className="font-mono text-[10px] text-on-surface-variant">
                                                {product.slug}
                                            </p>
                                        </div>
                                    </div>
                                </td>
                                <td className="py-3 text-xs uppercase">{product.category}</td>
                                <td className="font-space py-3 font-bold">{formatNpr(product.price_paisa)}</td>
                                <td className="py-3 text-xs">
                                    {product.stock}
                                    {product.variant_count > 0 && (
                                        <span className="ml-1 text-on-surface-variant">
                                            ({product.variant_count} sizes)
                                        </span>
                                    )}
                                </td>
                                <td className="py-3">
                                    <span
                                        className={`font-space px-2 py-1 text-[9px] tracking-widest uppercase ${
                                            product.is_active
                                                ? 'bg-secondary text-white'
                                                : 'bg-surface-container text-on-surface-variant'
                                        }`}
                                    >
                                        {product.is_active ? 'Active' : 'Inactive'}
                                    </span>
                                </td>
                                <td className="py-3 text-right whitespace-nowrap">
                                    <Link
                                        href={`/admin/products/${product.id}/edit`}
                                        className="font-space text-[10px] tracking-widest text-secondary uppercase hover:underline"
                                    >
                                        Edit
                                    </Link>
                                    <button
                                        type="button"
                                        onClick={() => toggle(product.id)}
                                        className="font-space ml-4 text-[10px] tracking-widest text-on-surface-variant uppercase hover:underline"
                                    >
                                        {product.is_active ? 'Deactivate' : 'Activate'}
                                    </button>
                                    <button
                                        type="button"
                                        onClick={() => destroy(product.id, product.name)}
                                        className="font-space ml-4 text-[10px] tracking-widest text-error uppercase hover:underline"
                                    >
                                        Delete
                                    </button>
                                </td>
                            </tr>
                        ))}
                    </tbody>
                </table>

                {products.length === 0 && (
                    <p className="mt-4 border border-surface-variant bg-surface-container-lowest p-6 text-sm text-on-surface-variant">
                        No products match these filters.
                    </p>
                )}
            </div>
        </AdminLayout>
    );
}
