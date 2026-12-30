//! Dusty files: "folder patterns".
//!
//! A folder's own icon filled with a picture of the user's choosing: the folder's silhouette (the Lucide folder the app draws
//! everywhere) stays, its outline keeps the folder colour, and only its fill becomes the picture. macOS draws folders with a
//! custom picture the same way (the folder's shape with a picture inside it).
//!
//! The pattern is kept per folder in `Settings::folder_patterns` (folder path → picture path) and shows wherever the app draws
//! that folder's icon: the sidebar, the lists, the columns, the grid and Home. A folder can carry a picture of its own, or one
//! that the picture of a nearer parent covers.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

use gpui_kit::RenderImage;
use gpui_kit::*;

/// Lucide's `folder` icon (24 × 24): the outline the app's own folder icons are drawn from.
const FOLDER_D: &str = "M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z";

/// The picture that fills this folder's icon, if the user gave one (the nearest one of the folder or a parent of it).
pub fn image_for(patterns: &[(PathBuf, PathBuf)], folder: &Path) -> Option<PathBuf> {
    if patterns.is_empty() {
        return None;
    }
    let mut at: Option<&Path> = Some(folder);
    while let Some(dir) = at {
        if let Some((_, img)) = patterns.iter().find(|(p, _)| p.as_path() == dir) {
            if img.is_file() {
                return Some(img.clone());
            }
        }
        at = dir.parent().filter(|p| !p.as_os_str().is_empty());
    }
    None
}

/// Sets (or replaces) the picture of `folder`; `image` is the picture the user picked.
pub fn set(patterns: &mut Vec<(PathBuf, PathBuf)>, folder: &Path, image: &Path) {
    let folder = folder.to_path_buf();
    let image = image.to_path_buf();
    if let Some(slot) = patterns.iter_mut().find(|(p, _)| p == &folder) {
        slot.1 = image;
    } else {
        patterns.push((folder, image));
    }
}

/// Takes the picture of `folder` back off.
pub fn clear(patterns: &mut Vec<(PathBuf, PathBuf)>, folder: &Path) {
    patterns.retain(|(p, _)| p != folder);
}

/// Whether the folder has a picture of its own (a parent's does not count: that one cannot be taken off here).
pub fn own(patterns: &[(PathBuf, PathBuf)], folder: &Path) -> bool {
    patterns.iter().any(|(p, _)| p == folder)
}

/// Drops the cached pictures (a picture was changed or a file behind one was rewritten).
pub fn forget() {
    if let Some(c) = CACHE.get() {
        c.lock().map(|mut m| m.clear()).ok();
    }
}

type Key = (PathBuf, u32, u64, String);
static CACHE: OnceLock<Mutex<HashMap<Key, Option<Arc<RenderImage>>>>> = OnceLock::new();

/// The folder icon filled with the folder's picture at `px` square, drawn with `color` (the folder tint) for its outline.
/// `None` when the folder has no picture or the picture cannot be read.
pub fn picture(patterns: &[(PathBuf, PathBuf)], folder: &Path, px: u32, color: Hsla) -> Option<Arc<RenderImage>> {
    let image = image_for(patterns, folder)?;
    let modified = std::fs::metadata(&image).and_then(|m| m.modified()).ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_millis() as u64;
    let stroke = hex(color);
    let px = px.max(16);
    let key: Key = (image.clone(), px, modified, stroke.clone());
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(hit) = cache.lock().ok().and_then(|m| m.get(&key).cloned()) {
        return hit;
    }
    let made = build(&image, px, &stroke);
    if let Ok(mut m) = cache.lock() {
        // (a failed picture is kept too: the row would otherwise read and decode the file again on every paint)
        m.insert(key, made.clone());
    }
    made
}

/// `#rrggbb` of an Hsla colour (the folder tint the app draws its folder glyphs in).
fn hex(c: Hsla) -> String {
    let r: gpui_kit::Rgba = c.into();
    let to = |v: f32| (v.clamp(0., 1.) * 255.).round() as u8;
    format!("#{:02x}{:02x}{:02x}", to(r.r), to(r.g), to(r.b))
}

/// The folder outline filled with `image` at `px` square.
fn build(image: &Path, px: u32, stroke: &str) -> Option<Arc<RenderImage>> {
    // a picture made small first: the SVG carries it as a data URI, and a wallpaper-sized one would stall the UI thread
    let mut art = image::open(image).ok()?;
    let side = (px * 2).min(512);
    art = art.resize_to_fill(side, side, image::imageops::FilterType::Triangle);
    let mut png: Vec<u8> = Vec::new();
    art.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).ok()?;
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"64\" height=\"64\" viewBox=\"0 0 24 24\">\
<defs><clipPath id=\"f\"><path d=\"{FOLDER_D}\"/></clipPath></defs>\
<image href=\"data:image/png;base64,{}\" x=\"0\" y=\"0\" width=\"24\" height=\"24\" preserveAspectRatio=\"xMidYMid slice\" clip-path=\"url(#f)\"/>\
<path d=\"{FOLDER_D}\" fill=\"none\" stroke=\"{stroke}\" stroke-width=\"2\" stroke-linejoin=\"round\" stroke-linecap=\"round\"/>\
</svg>",
        base64(&png)
    );
    crate::icon_theme::raster_svg_bytes(svg.as_bytes(), px)
}

/// Base64 of `bytes` (the standard alphabet with padding: what a data URI takes).
fn base64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let (b0, b1, b2) = (chunk[0] as u32, *chunk.get(1).unwrap_or(&0) as u32, *chunk.get(2).unwrap_or(&0) as u32);
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { T[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[(n & 63) as usize] as char } else { '=' });
    }
    out
}
