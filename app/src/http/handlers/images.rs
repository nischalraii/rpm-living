//! Responsive-image variant building (image-quality fix). Seeded
//! masters live at `products/{slug}.jpg` (1184px wide) and
//! `home/*.jpg`, with pre-encoded derivatives beside them: smaller
//! widths plus WebP twins, and `-portrait` crops for the portrait
//! tiles. A variant is only advertised when its file actually exists
//! on disk, and a srcset is only emitted when at least one suffixed
//! derivative exists — so an admin-uploaded photo (stored as-is) gets
//! no srcset and keeps serving its original file full-size rather
//! than ever pointing at a 404 or a downscaled candidate.

use std::path::{Path, PathBuf};

/// Directory the public disk maps to (`/storage/...` URLs).
fn public_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("storage/app/public")
}

fn exists(stored_path: &str) -> bool {
    public_dir().join(stored_path).exists()
}

/// `srcset` over `variants` (suffixed derivatives such as
/// `("-640", 640)`), prefixed with the master file at `master_width`
/// when one is given. `extension` is `jpg` or `webp`. `None` when no
/// suffixed derivative exists.
fn build(stored_path: &str, variants: &[(&str, u32)], master_width: Option<u32>, extension: &str) -> Option<String> {
    let stem = stored_path.strip_suffix(".jpg")?;
    let mut parts = Vec::new();

    for (suffix, width) in variants {
        let candidate = format!("{stem}{suffix}.{extension}");
        if exists(&candidate) {
            parts.push(format!("/storage/{candidate} {width}w"));
        }
    }

    if parts.is_empty() {
        return None;
    }

    if let Some(width) = master_width {
        let master = format!("{stem}.{extension}");
        if exists(&master) {
            parts.insert(0, format!("/storage/{master} {width}w"));
        }
    }

    Some(parts.join(", "))
}

/// JPG `srcset` for a landscape master (product detail, hero).
pub fn srcset_for(stored_path: &str, variants: &[(&str, u32)], master_width: Option<u32>) -> Option<String> {
    build(stored_path, variants, master_width, "jpg")
}

/// WebP `srcset` for the same landscape master (frontend `<picture>`).
pub fn webp_srcset_for(stored_path: &str, variants: &[(&str, u32)], master_width: Option<u32>) -> Option<String> {
    build(stored_path, variants, master_width, "webp")
}

/// Portrait-tile variants (640px `-portrait` derivative of the seeded
/// products): `(portrait_url, jpg_srcset, webp_srcset)`, all `None`
/// unless the portrait files exist — tiles then fall back to the
/// landscape master.
pub fn portrait_variants(stored_path: &str) -> (Option<String>, Option<String>, Option<String>) {
    let Some(stem) = stored_path.strip_suffix(".jpg") else {
        return (None, None, None);
    };
    let portrait = format!("{stem}-portrait");

    if !exists(&format!("{portrait}.jpg")) {
        return (None, None, None);
    }

    let variant: &[(&str, u32)] = &[("", 640)];
    (
        Some(format!("/storage/{portrait}.jpg")),
        srcset_for(&format!("{portrait}.jpg"), &[], None).or_else(|| {
            if exists(&format!("{portrait}.jpg")) {
                Some(format!("/storage/{portrait}.jpg 640w"))
            } else {
                None
            }
        }),
        webp_srcset_for(&format!("{portrait}.jpg"), variant, None).filter(|_| exists(&format!("{portrait}.webp"))),
    )
}
