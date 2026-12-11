import { Link } from '@inertiajs/react';

import { formatNpr } from '../lib/money';
import type { ProductCard } from '../lib/types';
import ResponsiveImage from './ResponsiveImage';

const TILE_SIZES = '(max-width: 639px) 100vw, (max-width: 1023px) 50vw, 25vw';

export default function ProductTile({ product }: { product: ProductCard }) {
    return (
        <article className="group flex cursor-pointer flex-col">
            <Link
                href={`/product/${product.slug}`}
                className="relative flex aspect-[4/5] w-full items-center justify-center overflow-hidden border border-surface-variant/30 bg-surface-container-low"
            >
                <ResponsiveImage
                    className="h-full w-full object-cover transition-transform duration-500 ease-out group-hover:scale-105"
                    src={product.image_portrait_url ?? product.image_url}
                    srcSet={product.image_portrait_srcset}
                    webpSrcSet={product.image_portrait_webp_srcset}
                    sizes={TILE_SIZES}
                    alt={product.name}
                />
                {/* Wishlist writes land in stage 08; shown here as the prototype draws it. */}
                <span
                    title="Wishlist arrives in stage 08"
                    className="absolute top-3 right-3 p-1 text-on-surface-variant"
                    aria-hidden="true"
                >
                    <span className="material-symbols-outlined text-[20px]">favorite</span>
                </span>
            </Link>
            <div className="mt-4 flex flex-col gap-1">
                <Link
                    href={`/product/${product.slug}`}
                    className="font-space text-base font-medium text-on-surface uppercase transition-colors group-hover:text-secondary"
                >
                    {product.name}
                </Link>
                <span className="font-space text-sm font-semibold text-on-surface">
                    {formatNpr(product.price_paisa)}
                </span>
            </div>
        </article>
    );
}
