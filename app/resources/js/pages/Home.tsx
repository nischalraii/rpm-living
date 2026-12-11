import { Head, Link } from '@inertiajs/react';
import { useEffect, useState } from 'react';

import ProductTile from '../components/ProductTile';
import ResponsiveImage from '../components/ResponsiveImage';
import StoreLayout from '../components/StoreLayout';
import type { HeroSlide, HomeSection, ProductCard } from '../lib/types';

interface Props {
    slides: HeroSlide[];
    sections: HomeSection[];
}

function HeroSlider({ slides }: { slides: HeroSlide[] }) {
    const [index, setIndex] = useState(0);

    useEffect(() => {
        if (slides.length < 2) return;
        const timer = window.setInterval(() => {
            setIndex((current) => (current + 1) % slides.length);
        }, 6000);
        return () => window.clearInterval(timer);
    }, [slides.length]);

    if (slides.length === 0) return null;

    const slide = slides[index] ?? (slides[0] as HeroSlide);
    const show = (target: number) => setIndex(((target % slides.length) + slides.length) % slides.length);

    return (
        <section className="relative flex h-[82svh] max-h-[760px] min-h-[480px] w-full items-end justify-start overflow-hidden bg-surface-container">
            {slides.map((item, position) => (
                <div
                    key={item.id}
                    className={`absolute inset-0 h-full w-full transition-opacity duration-1000 ease-out ${
                        position === index ? 'opacity-100' : 'pointer-events-none opacity-0'
                    }`}
                >
                    <ResponsiveImage
                        src={item.image_url}
                        srcSet={item.image_srcset}
                        webpSrcSet={item.image_webp_srcset}
                        sizes="100vw"
                        alt=""
                        className="h-full w-full object-cover object-center"
                        loading={position === 0 ? 'eager' : 'lazy'}
                        fetchPriority={position === 0 ? 'high' : 'auto'}
                    />
                </div>
            ))}
            <div className="pointer-events-none absolute inset-0 bg-gradient-to-t from-black/75 via-black/20 to-transparent" />

            <div className="relative z-10 flex w-full flex-col justify-between gap-6 px-5 pb-10 md:flex-row md:items-end md:px-10 md:pb-14 lg:px-16">
                <div className="flex max-w-2xl flex-col gap-2">
                    {slide.eyebrow && (
                        <span className="font-space text-[11px] tracking-[0.2em] text-white/80 uppercase">
                            {slide.eyebrow}
                        </span>
                    )}
                    <h1 className="font-space text-5xl leading-[1.05] font-semibold tracking-tight text-white uppercase md:text-6xl">
                        {slide.title}
                    </h1>
                    {slide.subtitle && (
                        <p className="font-space mt-1 text-base tracking-widest text-white/90 uppercase md:text-lg">
                            {slide.subtitle}
                        </p>
                    )}
                </div>

                <div className="flex shrink-0 flex-col items-end gap-4">
                    {slide.cta_label && slide.cta_url && (
                        <Link
                            href={slide.cta_url}
                            className="font-space inline-block bg-primary px-10 py-5 text-[12px] tracking-[0.15em] text-on-primary uppercase transition-all duration-200 hover:bg-secondary active:scale-[0.99]"
                        >
                            {slide.cta_label}
                        </Link>
                    )}

                    {slides.length > 1 && (
                        <div className="flex items-center gap-2">
                            <button
                                type="button"
                                aria-label="Previous slide"
                                onClick={() => show(index - 1)}
                                className="flex h-9 w-9 items-center justify-center border border-white/40 text-white transition-colors hover:bg-white/10"
                            >
                                <span className="material-symbols-outlined text-lg">chevron_left</span>
                            </button>
                            {slides.map((item, position) => (
                                <button
                                    key={item.id}
                                    type="button"
                                    aria-label={`Go to slide ${position + 1}`}
                                    onClick={() => show(position)}
                                    className={`h-2 w-8 transition-colors ${
                                        position === index ? 'bg-white' : 'bg-white/35 hover:bg-white/60'
                                    }`}
                                />
                            ))}
                            <button
                                type="button"
                                aria-label="Next slide"
                                onClick={() => show(index + 1)}
                                className="flex h-9 w-9 items-center justify-center border border-white/40 text-white transition-colors hover:bg-white/10"
                            >
                                <span className="material-symbols-outlined text-lg">chevron_right</span>
                            </button>
                        </div>
                    )}
                </div>
            </div>
        </section>
    );
}

function SectionHeading({ section }: { section: HomeSection }) {
    return (
        <div className="mb-12 flex w-full flex-col justify-between border-b border-surface-variant pb-4 md:flex-row md:items-baseline">
            <div>
                {section.eyebrow && (
                    <span className="font-mono text-xs text-on-surface-variant uppercase">{section.eyebrow}</span>
                )}
                {section.title && (
                    <h2 className="font-space mt-1 text-3xl tracking-tight text-on-surface uppercase">
                        {section.title}
                    </h2>
                )}
            </div>
            {section.cta_label && section.cta_url && (
                <Link
                    href={section.cta_url}
                    className="font-space mt-4 text-[11px] tracking-wider text-on-surface uppercase underline underline-offset-8 transition-colors hover:text-secondary md:mt-0"
                >
                    {section.cta_label}
                </Link>
            )}
        </div>
    );
}

function CategoryRow({ section }: { section: HomeSection }) {
    return (
        <section className="w-full bg-surface px-5 py-20 md:px-10 lg:px-16">
            <SectionHeading section={section} />
            <div className="grid grid-cols-2 gap-6 md:grid-cols-3 lg:grid-cols-6">
                {section.category_tiles.map((category) => (
                    <Link key={category.name} href={category.href} className="group flex cursor-pointer flex-col">
                        <div className="relative mb-3 aspect-[4/5] w-full overflow-hidden bg-surface-container">
                            <ResponsiveImage
                                className="h-full w-full object-cover transition-transform duration-700 ease-out group-hover:scale-105"
                                src={category.image_url}
                                srcSet={category.image_srcset}
                                webpSrcSet={category.image_webp_srcset}
                                sizes="(max-width: 767px) 50vw, (max-width: 1023px) 33vw, 17vw"
                                alt={category.name}
                            />
                            <div className="absolute inset-0 bg-primary/0 transition-colors duration-300 group-hover:bg-primary/5" />
                        </div>
                        <span className="font-space text-sm font-medium tracking-tight text-on-surface uppercase transition-colors group-hover:text-secondary">
                            {category.name}
                        </span>
                    </Link>
                ))}
            </div>
        </section>
    );
}

function ProductRow({ section }: { section: HomeSection }) {
    return (
        <section className="w-full border-t border-surface-variant bg-surface-container-low px-5 py-20 md:px-10 lg:px-16">
            <SectionHeading section={section} />
            <div className="grid grid-cols-1 gap-8 sm:grid-cols-2 lg:grid-cols-4">
                {section.products.map((product: ProductCard) => (
                    <ProductTile key={product.id} product={product} />
                ))}
            </div>
        </section>
    );
}

function TextBlock({ section }: { section: HomeSection }) {
    return (
        <section className="w-full bg-surface px-5 py-20 md:px-10 lg:px-16">
            <div className="max-w-3xl">
                {section.eyebrow && (
                    <span className="font-mono text-xs text-on-surface-variant uppercase">{section.eyebrow}</span>
                )}
                {section.title && (
                    <h2 className="font-space mt-1 text-3xl tracking-tight text-on-surface uppercase">
                        {section.title}
                    </h2>
                )}
                {/* Text blocks are escaped plain text: rendered as a React
                    text child, never dangerouslySetInnerHTML. */}
                <p className="mt-4 leading-relaxed whitespace-pre-line text-on-surface-variant">{section.text}</p>
                {section.cta_label && section.cta_url && (
                    <Link
                        href={section.cta_url}
                        className="font-space mt-6 inline-block text-[11px] tracking-wider text-on-surface uppercase underline underline-offset-8 transition-colors hover:text-secondary"
                    >
                        {section.cta_label}
                    </Link>
                )}
            </div>
        </section>
    );
}

export default function Home({ slides, sections }: Props) {
    return (
        <StoreLayout>
            <Head title="RPM LIVING — Motorcycle Apparel & High-Performance Gear" />

            <HeroSlider slides={slides} />

            {sections.map((section, position) => {
                const key = `${section.kind}-${section.title ?? ''}-${position}`;
                if (section.kind === 'category_row') return <CategoryRow key={key} section={section} />;
                if (section.kind === 'product_row') return <ProductRow key={key} section={section} />;
                return <TextBlock key={key} section={section} />;
            })}
        </StoreLayout>
    );
}
