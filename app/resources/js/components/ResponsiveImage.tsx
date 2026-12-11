interface ResponsiveImageProps {
    src: string;
    srcSet?: string | null;
    webpSrcSet?: string | null;
    sizes?: string;
    alt: string;
    className?: string;
    loading?: 'eager' | 'lazy';
    fetchPriority?: 'high' | 'low' | 'auto';
}

/**
 * `<picture>` wrapper for responsive / WebP variants (image-quality
 * fix). When the backend supplies no variants (admin uploads), this
 * degrades to a plain `<img src>` — never a broken candidate.
 */
export default function ResponsiveImage({
    src,
    srcSet,
    webpSrcSet,
    sizes,
    alt,
    className,
    loading = 'lazy',
    fetchPriority,
}: ResponsiveImageProps) {
    if (!srcSet && !webpSrcSet) {
        return <img src={src} alt={alt} className={className} loading={loading} fetchPriority={fetchPriority} />;
    }

    return (
        <picture className="block h-full w-full">
            {webpSrcSet && <source type="image/webp" srcSet={webpSrcSet} sizes={sizes} />}
            <img
                src={src}
                srcSet={srcSet ?? undefined}
                sizes={srcSet ? sizes : undefined}
                alt={alt}
                className={className}
                loading={loading}
                fetchPriority={fetchPriority}
            />
        </picture>
    );
}
