import { Head, router, useForm } from '@inertiajs/react';
import type { FormEvent, ReactNode } from 'react';
import { useState } from 'react';

import AdminLayout from '../components/AdminLayout';

interface SlideRow {
    id: number;
    title: string;
    eyebrow: string | null;
    subtitle: string | null;
    cta_label: string | null;
    cta_url: string | null;
    image_url: string;
    position: number;
    is_active: boolean;
}

interface NavRow {
    id: number;
    label: string;
    url: string;
    audience: string;
    position: number;
    is_active: boolean;
}

interface SectionRow {
    id: number;
    kind: string;
    title: string | null;
    eyebrow: string | null;
    position: number;
    is_active: boolean;
    product_source: string | null;
    category: string | null;
    product_ids: string | null;
    limit: number | null;
    text: string | null;
    cta_label: string | null;
    cta_url: string | null;
}

interface ProductOption {
    id: number;
    name: string;
    is_active: boolean;
}

interface Props {
    slides: SlideRow[];
    nav_items: NavRow[];
    sections: SectionRow[];
    categories: string[];
    products: ProductOption[];
}

const field =
    'mt-1 w-full border border-surface-variant bg-surface-container-lowest px-3 py-2 text-sm focus:border-primary focus:outline-none';
const label = 'font-space text-[10px] tracking-widest text-on-surface-variant uppercase';
const submitClass =
    'font-space bg-secondary px-5 py-3 text-[10px] tracking-widest text-white uppercase hover:bg-on-secondary-container disabled:opacity-50';

function StateBadge({ isActive }: { isActive: boolean }) {
    return (
        <span
            className={`font-space px-2 py-1 text-[9px] tracking-widest uppercase ${
                isActive ? 'bg-secondary text-white' : 'bg-surface-container text-on-surface-variant'
            }`}
        >
            {isActive ? 'Published' : 'Hidden'}
        </span>
    );
}

function RowActions({
    onEdit,
    onToggle,
    onDelete,
    isActive,
}: {
    onEdit: () => void;
    onToggle: () => void;
    onDelete: () => void;
    isActive: boolean;
}) {
    return (
        <div className="flex flex-wrap gap-x-4 gap-y-1">
            <button
                type="button"
                onClick={onEdit}
                className="font-space text-[10px] tracking-widest text-secondary uppercase hover:underline"
            >
                Edit
            </button>
            <button
                type="button"
                onClick={onToggle}
                className="font-space text-[10px] tracking-widest text-on-surface-variant uppercase hover:underline"
            >
                {isActive ? 'Hide' : 'Publish'}
            </button>
            <button
                type="button"
                onClick={onDelete}
                className="font-space text-[10px] tracking-widest text-error uppercase hover:underline"
            >
                Delete
            </button>
        </div>
    );
}

function Panel({ title, children }: { title: string; children: ReactNode }) {
    return (
        <section className="mt-10">
            <h2 className="font-space text-xl font-medium tracking-tight uppercase">{title}</h2>
            <div className="mt-4">{children}</div>
        </section>
    );
}

function SlideForm({ slide, onDone }: { slide: SlideRow | null; onDone: () => void }) {
    const form = useForm({
        title: slide?.title ?? '',
        eyebrow: slide?.eyebrow ?? '',
        subtitle: slide?.subtitle ?? '',
        cta_label: slide?.cta_label ?? '',
        cta_url: slide?.cta_url ?? '',
        position: String(slide?.position ?? 0),
        is_active: slide ? (slide.is_active ? '1' : '0') : '1',
        image: null as File | null,
    });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post(slide ? `/admin/content/slides/${slide.id}` : '/admin/content/slides', {
            forceFormData: true,
            onSuccess: onDone,
        });
    };

    return (
        <form
            onSubmit={submit}
            className="mt-4 grid grid-cols-1 gap-4 border border-surface-variant bg-surface-container-lowest p-4 md:grid-cols-2"
        >
            <div>
                <label htmlFor="slide_title" className={label}>
                    Title
                </label>
                <input
                    id="slide_title"
                    value={form.data.title}
                    onChange={(event) => form.setData('title', event.target.value)}
                    className={field}
                />
            </div>
            <div>
                <label htmlFor="slide_eyebrow" className={label}>
                    Eyebrow
                </label>
                <input
                    id="slide_eyebrow"
                    value={form.data.eyebrow}
                    onChange={(event) => form.setData('eyebrow', event.target.value)}
                    className={field}
                />
            </div>
            <div>
                <label htmlFor="slide_subtitle" className={label}>
                    Subtitle
                </label>
                <input
                    id="slide_subtitle"
                    value={form.data.subtitle}
                    onChange={(event) => form.setData('subtitle', event.target.value)}
                    className={field}
                />
            </div>
            <div>
                <label htmlFor="slide_image" className={label}>
                    Image (leave blank to keep)
                </label>
                <input
                    id="slide_image"
                    type="file"
                    accept="image/*"
                    onChange={(event) => form.setData('image', event.target.files?.[0] ?? null)}
                    className="mt-2 w-full text-xs"
                />
            </div>
            <div>
                <label htmlFor="slide_cta_label" className={label}>
                    Button label
                </label>
                <input
                    id="slide_cta_label"
                    value={form.data.cta_label}
                    onChange={(event) => form.setData('cta_label', event.target.value)}
                    className={field}
                />
            </div>
            <div>
                <label htmlFor="slide_cta_url" className={label}>
                    Button link (/path or https://…)
                </label>
                <input
                    id="slide_cta_url"
                    value={form.data.cta_url}
                    onChange={(event) => form.setData('cta_url', event.target.value)}
                    className={field}
                />
            </div>
            <div>
                <label htmlFor="slide_position" className={label}>
                    Position
                </label>
                <input
                    id="slide_position"
                    type="number"
                    min="0"
                    value={form.data.position}
                    onChange={(event) => form.setData('position', event.target.value)}
                    className={field}
                />
            </div>
            <div>
                <label htmlFor="slide_active" className={label}>
                    State
                </label>
                <select
                    id="slide_active"
                    value={form.data.is_active}
                    onChange={(event) => form.setData('is_active', event.target.value)}
                    className={field}
                >
                    <option value="1">Published</option>
                    <option value="0">Hidden</option>
                </select>
            </div>
            <div className="flex flex-wrap items-center gap-3 md:col-span-2">
                <button type="submit" disabled={form.processing} className={submitClass}>
                    {slide ? 'Save Slide' : 'Add Slide'}
                </button>
                <button
                    type="button"
                    onClick={onDone}
                    className="font-space text-[10px] tracking-widest text-on-surface-variant uppercase hover:underline"
                >
                    Cancel
                </button>
            </div>
        </form>
    );
}

function NavForm({ item, onDone }: { item: NavRow | null; onDone: () => void }) {
    const form = useForm({
        label: item?.label ?? '',
        url: item?.url ?? '',
        audience: item?.audience ?? 'all',
        position: String(item?.position ?? 0),
        is_active: item ? (item.is_active ? '1' : '0') : '1',
    });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post(item ? `/admin/content/nav/${item.id}` : '/admin/content/nav', { onSuccess: onDone });
    };

    return (
        <form
            onSubmit={submit}
            className="mt-4 grid grid-cols-1 gap-4 border border-surface-variant bg-surface-container-lowest p-4 md:grid-cols-2"
        >
            <div>
                <label htmlFor="nav_label" className={label}>
                    Label
                </label>
                <input
                    id="nav_label"
                    value={form.data.label}
                    onChange={(event) => form.setData('label', event.target.value)}
                    className={field}
                />
            </div>
            <div>
                <label htmlFor="nav_url" className={label}>
                    Link (/path or https://…)
                </label>
                <input
                    id="nav_url"
                    value={form.data.url}
                    onChange={(event) => form.setData('url', event.target.value)}
                    className={field}
                />
            </div>
            <div>
                <label htmlFor="nav_audience" className={label}>
                    Who sees it
                </label>
                <select
                    id="nav_audience"
                    value={form.data.audience}
                    onChange={(event) => form.setData('audience', event.target.value)}
                    className={field}
                >
                    <option value="all">Everyone</option>
                    <option value="guests">Guests only</option>
                    <option value="members">Signed-in members only</option>
                </select>
            </div>
            <div>
                <label htmlFor="nav_position" className={label}>
                    Position
                </label>
                <input
                    id="nav_position"
                    type="number"
                    min="0"
                    value={form.data.position}
                    onChange={(event) => form.setData('position', event.target.value)}
                    className={field}
                />
            </div>
            <div>
                <label htmlFor="nav_active" className={label}>
                    State
                </label>
                <select
                    id="nav_active"
                    value={form.data.is_active}
                    onChange={(event) => form.setData('is_active', event.target.value)}
                    className={field}
                >
                    <option value="1">Published</option>
                    <option value="0">Hidden</option>
                </select>
            </div>
            <div className="flex flex-wrap items-center gap-3 md:col-span-2">
                <button type="submit" disabled={form.processing} className={submitClass}>
                    {item ? 'Save Item' : 'Add Item'}
                </button>
                <button
                    type="button"
                    onClick={onDone}
                    className="font-space text-[10px] tracking-widest text-on-surface-variant uppercase hover:underline"
                >
                    Cancel
                </button>
            </div>
        </form>
    );
}

function SectionForm({
    section,
    categories,
    products,
    onDone,
}: {
    section: SectionRow | null;
    categories: string[];
    products: ProductOption[];
    onDone: () => void;
}) {
    const form = useForm({
        kind: section?.kind ?? 'product_row',
        title: section?.title ?? '',
        eyebrow: section?.eyebrow ?? '',
        position: String(section?.position ?? 0),
        is_active: section ? (section.is_active ? '1' : '0') : '1',
        product_source: section?.product_source ?? 'newest',
        category: section?.category ?? '',
        product_ids: section?.product_ids ?? '',
        limit: String(section?.limit ?? 4),
        text: section?.text ?? '',
        cta_label: section?.cta_label ?? '',
        cta_url: section?.cta_url ?? '',
    });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.post(section ? `/admin/content/sections/${section.id}` : '/admin/content/sections', {
            onSuccess: onDone,
        });
    };

    const kind = form.data.kind;
    const source = form.data.product_source;

    return (
        <form
            onSubmit={submit}
            className="mt-4 grid grid-cols-1 gap-4 border border-surface-variant bg-surface-container-lowest p-4 md:grid-cols-2"
        >
            <div>
                <label htmlFor="section_kind" className={label}>
                    Kind
                </label>
                <select
                    id="section_kind"
                    value={form.data.kind}
                    onChange={(event) => form.setData('kind', event.target.value)}
                    className={field}
                >
                    <option value="product_row">Product row</option>
                    <option value="category_row">Category row</option>
                    <option value="text_block">Text block</option>
                </select>
            </div>
            <div>
                <label htmlFor="section_position" className={label}>
                    Position
                </label>
                <input
                    id="section_position"
                    type="number"
                    min="0"
                    value={form.data.position}
                    onChange={(event) => form.setData('position', event.target.value)}
                    className={field}
                />
            </div>
            <div>
                <label htmlFor="section_title" className={label}>
                    Title
                </label>
                <input
                    id="section_title"
                    value={form.data.title}
                    onChange={(event) => form.setData('title', event.target.value)}
                    className={field}
                />
            </div>
            <div>
                <label htmlFor="section_eyebrow" className={label}>
                    Eyebrow
                </label>
                <input
                    id="section_eyebrow"
                    value={form.data.eyebrow}
                    onChange={(event) => form.setData('eyebrow', event.target.value)}
                    className={field}
                />
            </div>

            {kind === 'product_row' && (
                <>
                    <div>
                        <label htmlFor="section_source" className={label}>
                            Products from
                        </label>
                        <select
                            id="section_source"
                            value={form.data.product_source}
                            onChange={(event) => form.setData('product_source', event.target.value)}
                            className={field}
                        >
                            <option value="newest">Newest products</option>
                            <option value="category">A category</option>
                            <option value="manual">Hand-picked ids</option>
                        </select>
                    </div>
                    <div>
                        <label htmlFor="section_limit" className={label}>
                            Max tiles
                        </label>
                        <input
                            id="section_limit"
                            type="number"
                            min="1"
                            max="48"
                            value={form.data.limit}
                            onChange={(event) => form.setData('limit', event.target.value)}
                            className={field}
                        />
                    </div>
                    {source === 'category' && (
                        <div>
                            <label htmlFor="section_category" className={label}>
                                Category
                            </label>
                            <select
                                id="section_category"
                                value={form.data.category}
                                onChange={(event) => form.setData('category', event.target.value)}
                                className={field}
                            >
                                <option value="">Choose…</option>
                                {categories.map((category) => (
                                    <option key={category} value={category}>
                                        {category}
                                    </option>
                                ))}
                            </select>
                        </div>
                    )}
                    {source === 'manual' && (
                        <div className="md:col-span-2">
                            <label htmlFor="section_product_ids" className={label}>
                                Product ids (comma separated, in order)
                            </label>
                            <input
                                id="section_product_ids"
                                value={form.data.product_ids}
                                onChange={(event) => form.setData('product_ids', event.target.value)}
                                className={field}
                                placeholder="1, 2, 3"
                            />
                            <p className="mt-1 text-xs text-on-surface-variant">
                                Catalogue: {products.map((product) => `#${product.id} ${product.name}`).join(' · ')}
                            </p>
                        </div>
                    )}
                </>
            )}

            {kind === 'category_row' && (
                <div>
                    <label htmlFor="section_category_row" className={label}>
                        One category (blank = all tiles)
                    </label>
                    <select
                        id="section_category_row"
                        value={form.data.category}
                        onChange={(event) => form.setData('category', event.target.value)}
                        className={field}
                    >
                        <option value="">All category tiles</option>
                        {categories.map((category) => (
                            <option key={category} value={category}>
                                {category}
                            </option>
                        ))}
                    </select>
                </div>
            )}

            {kind === 'text_block' && (
                <div className="md:col-span-2">
                    <label htmlFor="section_text" className={label}>
                        Body text (plain text, shown as-is)
                    </label>
                    <textarea
                        id="section_text"
                        rows={5}
                        value={form.data.text}
                        onChange={(event) => form.setData('text', event.target.value)}
                        className={field}
                    />
                </div>
            )}

            <div>
                <label htmlFor="section_cta_label" className={label}>
                    Link label (optional)
                </label>
                <input
                    id="section_cta_label"
                    value={form.data.cta_label}
                    onChange={(event) => form.setData('cta_label', event.target.value)}
                    className={field}
                />
            </div>
            <div>
                <label htmlFor="section_cta_url" className={label}>
                    Link (/path or https://…)
                </label>
                <input
                    id="section_cta_url"
                    value={form.data.cta_url}
                    onChange={(event) => form.setData('cta_url', event.target.value)}
                    className={field}
                />
            </div>
            <div>
                <label htmlFor="section_active" className={label}>
                    State
                </label>
                <select
                    id="section_active"
                    value={form.data.is_active}
                    onChange={(event) => form.setData('is_active', event.target.value)}
                    className={field}
                >
                    <option value="1">Published</option>
                    <option value="0">Hidden</option>
                </select>
            </div>
            <div className="flex flex-wrap items-center gap-3 md:col-span-2">
                <button type="submit" disabled={form.processing} className={submitClass}>
                    {section ? 'Save Section' : 'Add Section'}
                </button>
                <button
                    type="button"
                    onClick={onDone}
                    className="font-space text-[10px] tracking-widest text-on-surface-variant uppercase hover:underline"
                >
                    Cancel
                </button>
            </div>
        </form>
    );
}

type PanelMode =
    | { kind: 'idle' }
    | { kind: 'new-slide' }
    | { kind: 'edit-slide'; slide: SlideRow }
    | { kind: 'new-nav' }
    | { kind: 'edit-nav'; item: NavRow }
    | { kind: 'new-section' }
    | { kind: 'edit-section'; section: SectionRow };

export default function AdminContent({ slides, nav_items, sections, categories, products }: Props) {
    const [mode, setMode] = useState<PanelMode>({ kind: 'idle' });

    const toggle = (url: string) => router.post(url, {}, { preserveScroll: true });
    const destroy = (url: string, name: string) => {
        if (window.confirm(`Delete ${name}? This cannot be undone.`)) {
            router.post(url, {}, { preserveScroll: true });
        }
    };

    return (
        <AdminLayout active="content">
            <Head title="Admin Content — RPM LIVING" />

            <div>
                <span className="font-space text-[10px] font-semibold tracking-widest text-secondary uppercase">
                    Homepage CMS
                </span>
                <h1 className="font-space text-3xl font-medium tracking-tight uppercase">Content</h1>
                <p className="mt-2 max-w-2xl text-sm text-on-surface-variant">
                    Hero slides, header menu and homepage sections. Publishing is a toggle plus a position: hidden rows
                    never appear on the storefront, and there is no draft or scheduling in this version.
                </p>
            </div>

            <Panel title="Hero Slides">
                <div className="space-y-3">
                    {slides.map((slide) => (
                        <div
                            key={slide.id}
                            className="flex flex-wrap items-center gap-4 border border-surface-variant bg-surface-container-lowest p-3"
                        >
                            <img
                                src={slide.image_url}
                                alt={slide.title}
                                className="h-16 w-24 bg-surface-container object-cover"
                            />
                            <div className="min-w-40 flex-1">
                                <p className="font-space text-sm font-medium uppercase">{slide.title}</p>
                                <p className="font-mono text-[10px] text-on-surface-variant">
                                    Position {slide.position}
                                    {slide.cta_label && slide.cta_url ? ` · ${slide.cta_label} → ${slide.cta_url}` : ''}
                                </p>
                            </div>
                            <StateBadge isActive={slide.is_active} />
                            <RowActions
                                isActive={slide.is_active}
                                onEdit={() => setMode({ kind: 'edit-slide', slide })}
                                onToggle={() => toggle(`/admin/content/slides/${slide.id}/toggle`)}
                                onDelete={() => destroy(`/admin/content/slides/${slide.id}/delete`, slide.title)}
                            />
                        </div>
                    ))}
                    {slides.length === 0 && (
                        <p className="border border-surface-variant bg-surface-container-lowest p-6 text-sm text-on-surface-variant">
                            No hero slides yet. The homepage will show no hero.
                        </p>
                    )}
                </div>

                {mode.kind === 'new-slide' && <SlideForm slide={null} onDone={() => setMode({ kind: 'idle' })} />}
                {mode.kind === 'edit-slide' && (
                    <SlideForm slide={mode.slide} onDone={() => setMode({ kind: 'idle' })} />
                )}
                {mode.kind === 'idle' && (
                    <button
                        type="button"
                        onClick={() => setMode({ kind: 'new-slide' })}
                        className="font-space mt-4 bg-primary px-5 py-3 text-[11px] tracking-widest text-white uppercase hover:bg-secondary"
                    >
                        New Slide
                    </button>
                )}
            </Panel>

            <Panel title="Navigation Menu">
                <div className="space-y-3">
                    {nav_items.map((item) => (
                        <div
                            key={item.id}
                            className="flex flex-wrap items-center gap-4 border border-surface-variant bg-surface-container-lowest p-3"
                        >
                            <div className="min-w-40 flex-1">
                                <p className="font-space text-sm font-medium uppercase">{item.label}</p>
                                <p className="font-mono text-[10px] text-on-surface-variant">
                                    {item.url} · position {item.position} · for{' '}
                                    {item.audience === 'all' ? 'everyone' : item.audience}
                                </p>
                            </div>
                            <StateBadge isActive={item.is_active} />
                            <RowActions
                                isActive={item.is_active}
                                onEdit={() => setMode({ kind: 'edit-nav', item })}
                                onToggle={() => toggle(`/admin/content/nav/${item.id}/toggle`)}
                                onDelete={() => destroy(`/admin/content/nav/${item.id}/delete`, item.label)}
                            />
                        </div>
                    ))}
                    {nav_items.length === 0 && (
                        <p className="border border-surface-variant bg-surface-container-lowest p-6 text-sm text-on-surface-variant">
                            No menu items yet.
                        </p>
                    )}
                </div>

                {mode.kind === 'new-nav' && <NavForm item={null} onDone={() => setMode({ kind: 'idle' })} />}
                {mode.kind === 'edit-nav' && <NavForm item={mode.item} onDone={() => setMode({ kind: 'idle' })} />}
                {mode.kind === 'idle' && (
                    <button
                        type="button"
                        onClick={() => setMode({ kind: 'new-nav' })}
                        className="font-space mt-4 bg-primary px-5 py-3 text-[11px] tracking-widest text-white uppercase hover:bg-secondary"
                    >
                        New Menu Item
                    </button>
                )}
            </Panel>

            <Panel title="Homepage Sections">
                <div className="space-y-3">
                    {sections.map((section) => (
                        <div
                            key={section.id}
                            className="flex flex-wrap items-center gap-4 border border-surface-variant bg-surface-container-lowest p-3"
                        >
                            <div className="min-w-40 flex-1">
                                <p className="font-space text-sm font-medium uppercase">
                                    {section.title ?? section.kind}
                                </p>
                                <p className="font-mono text-[10px] text-on-surface-variant">
                                    {section.kind} · position {section.position}
                                    {section.product_source ? ` · ${section.product_source}` : ''}
                                    {section.category ? ` · ${section.category}` : ''}
                                    {section.limit ? ` · max ${section.limit}` : ''}
                                </p>
                            </div>
                            <StateBadge isActive={section.is_active} />
                            <RowActions
                                isActive={section.is_active}
                                onEdit={() => setMode({ kind: 'edit-section', section })}
                                onToggle={() => toggle(`/admin/content/sections/${section.id}/toggle`)}
                                onDelete={() =>
                                    destroy(
                                        `/admin/content/sections/${section.id}/delete`,
                                        section.title ?? section.kind,
                                    )
                                }
                            />
                        </div>
                    ))}
                    {sections.length === 0 && (
                        <p className="border border-surface-variant bg-surface-container-lowest p-6 text-sm text-on-surface-variant">
                            No homepage sections yet. The homepage body will be empty.
                        </p>
                    )}
                </div>

                {mode.kind === 'new-section' && (
                    <SectionForm
                        section={null}
                        categories={categories}
                        products={products}
                        onDone={() => setMode({ kind: 'idle' })}
                    />
                )}
                {mode.kind === 'edit-section' && (
                    <SectionForm
                        section={mode.section}
                        categories={categories}
                        products={products}
                        onDone={() => setMode({ kind: 'idle' })}
                    />
                )}
                {mode.kind === 'idle' && (
                    <button
                        type="button"
                        onClick={() => setMode({ kind: 'new-section' })}
                        className="font-space mt-4 bg-primary px-5 py-3 text-[11px] tracking-widest text-white uppercase hover:bg-secondary"
                    >
                        New Section
                    </button>
                )}
            </Panel>
        </AdminLayout>
    );
}
