import { Head, Link, useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import AdminLayout from '../components/AdminLayout';

interface VariantRow {
    size: string;
    stock: number;
}

interface ProductFormProps {
    id: number | null;
    name: string;
    slug: string;
    category: string;
    description: string;
    price_npr: number;
    colorway: string | null;
    is_active: boolean;
    stock: number;
    variants: VariantRow[];
    image_url: string | null;
}

interface Props {
    product: ProductFormProps;
    categories: string[];
}

const stockKeys = {
    s: 'stock_s',
    m: 'stock_m',
    l: 'stock_l',
    xl: 'stock_xl',
} as const;

export default function AdminProductForm({ product, categories }: Props) {
    const variantStock = (size: string) => product.variants.find((variant) => variant.size === size)?.stock ?? '';
    const form = useForm({
        name: product.name,
        slug: product.slug,
        category: product.category,
        description: product.description,
        price_npr: String(product.price_npr),
        colorway: product.colorway ?? '',
        is_active: product.is_active ? '1' : '0',
        stock: String(product.stock),
        stock_s: String(variantStock('S')),
        stock_m: String(variantStock('M')),
        stock_l: String(variantStock('L')),
        stock_xl: String(variantStock('XL')),
        image: null as File | null,
    });

    const editing = product.id !== null;
    const url = editing ? `/admin/products/${product.id}` : '/admin/products';
    const helmets = form.data.category === 'helmets';

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post(url, { forceFormData: true });
    };

    const field =
        'mt-1 w-full border border-surface-variant bg-surface-container-lowest px-3 py-2 text-sm focus:border-primary focus:outline-none';
    const label = 'font-space text-[10px] tracking-widest text-on-surface-variant uppercase';

    return (
        <AdminLayout active="products">
            <Head title={`${editing ? 'Edit' : 'New'} Product — RPM LIVING`} />

            <div className="flex items-end justify-between gap-4">
                <div>
                    <Link
                        href="/admin/products"
                        className="font-space text-[10px] tracking-widest text-secondary uppercase hover:underline"
                    >
                        ← Products
                    </Link>
                    <h1 className="font-space mt-1 text-3xl font-medium tracking-tight uppercase">
                        {editing ? 'Edit Product' : 'New Product'}
                    </h1>
                </div>
            </div>

            <form onSubmit={submit} className="mt-8 grid grid-cols-1 gap-8 lg:grid-cols-12">
                <div className="space-y-4 lg:col-span-8">
                    <div className="grid grid-cols-1 gap-4 md:grid-cols-2">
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
                            <label htmlFor="slug" className={label}>
                                Slug (blank generates one)
                            </label>
                            <input
                                id="slug"
                                value={form.data.slug}
                                onChange={(event) => form.setData('slug', event.target.value)}
                                className={field}
                                placeholder="apex-carbon"
                            />
                            {form.errors.slug && <p className="mt-1 text-xs text-error">{form.errors.slug}</p>}
                        </div>
                        <div>
                            <label htmlFor="category" className={label}>
                                Category
                            </label>
                            <select
                                id="category"
                                value={form.data.category}
                                onChange={(event) => form.setData('category', event.target.value)}
                                className={field}
                            >
                                {categories.map((category) => (
                                    <option key={category} value={category}>
                                        {category}
                                    </option>
                                ))}
                            </select>
                            {form.errors.category && <p className="mt-1 text-xs text-error">{form.errors.category}</p>}
                        </div>
                        <div>
                            <label htmlFor="price_npr" className={label}>
                                Price (NPR)
                            </label>
                            <input
                                id="price_npr"
                                type="number"
                                min="1"
                                value={form.data.price_npr}
                                onChange={(event) => form.setData('price_npr', event.target.value)}
                                className={field}
                            />
                            {form.errors.price_npr && (
                                <p className="mt-1 text-xs text-error">{form.errors.price_npr}</p>
                            )}
                        </div>
                        <div>
                            <label htmlFor="colorway" className={label}>
                                Colourway
                            </label>
                            <input
                                id="colorway"
                                value={form.data.colorway}
                                onChange={(event) => form.setData('colorway', event.target.value)}
                                className={field}
                            />
                        </div>
                        <div>
                            <label htmlFor="is_active" className={label}>
                                State
                            </label>
                            <select
                                id="is_active"
                                value={form.data.is_active}
                                onChange={(event) => form.setData('is_active', event.target.value)}
                                className={field}
                            >
                                <option value="1">Active</option>
                                <option value="0">Inactive</option>
                            </select>
                        </div>
                    </div>

                    <div>
                        <label htmlFor="description" className={label}>
                            Description
                        </label>
                        <textarea
                            id="description"
                            rows={5}
                            value={form.data.description}
                            onChange={(event) => form.setData('description', event.target.value)}
                            className={field}
                        />
                        {form.errors.description && (
                            <p className="mt-1 text-xs text-error">{form.errors.description}</p>
                        )}
                    </div>

                    {helmets ? (
                        <div>
                            <h2 className="font-space text-sm font-medium uppercase">Size Stock</h2>
                            <p className="mt-1 text-xs text-on-surface-variant">
                                Leave a size blank to keep it unavailable/unchanged.
                            </p>
                            <div className="mt-3 grid grid-cols-2 gap-3 md:grid-cols-4">
                                {(['s', 'm', 'l', 'xl'] as const).map((size) => {
                                    const key = stockKeys[size];

                                    return (
                                        <div key={size}>
                                            <label htmlFor={`stock_${size}`} className={label}>
                                                Size {size.toUpperCase()}
                                            </label>
                                            <input
                                                id={`stock_${size}`}
                                                type="number"
                                                min="0"
                                                value={form.data[key]}
                                                onChange={(event) => form.setData(key, event.target.value)}
                                                className={field}
                                            />
                                        </div>
                                    );
                                })}
                            </div>
                        </div>
                    ) : (
                        <div className="max-w-xs">
                            <label htmlFor="stock" className={label}>
                                Stock
                            </label>
                            <input
                                id="stock"
                                type="number"
                                min="0"
                                value={form.data.stock}
                                onChange={(event) => form.setData('stock', event.target.value)}
                                className={field}
                            />
                        </div>
                    )}

                    <button
                        type="submit"
                        disabled={form.processing}
                        className="font-space bg-secondary px-8 py-4 text-xs tracking-widest text-white uppercase hover:bg-on-secondary-container disabled:opacity-50"
                    >
                        {editing ? 'Save Product' : 'Create Product'}
                    </button>
                </div>

                <aside className="lg:col-span-4">
                    <div className="border border-surface-variant bg-surface-container-lowest p-5">
                        <h2 className="font-space text-sm font-medium uppercase">Image</h2>
                        {product.image_url && (
                            <img
                                src={product.image_url}
                                alt={product.name}
                                className="mt-3 aspect-square w-full bg-surface-container object-cover"
                            />
                        )}
                        <input
                            type="file"
                            accept="image/*"
                            onChange={(event) => form.setData('image', event.target.files?.[0] ?? null)}
                            className="mt-3 w-full text-xs"
                        />
                        <p className="mt-2 text-xs text-on-surface-variant">
                            Stored locally on the public disk; the storefront serves a copy, never a hotlink.
                        </p>
                        {form.errors.image && <p className="mt-1 text-xs text-error">{form.errors.image}</p>}
                    </div>
                </aside>
            </form>
        </AdminLayout>
    );
}
