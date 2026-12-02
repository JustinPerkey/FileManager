//! `filemanager-shoot --compare <old-dir> <new-dir> <out-dir>`: one PNG per
//! image, the old one on the left and the new one on the right, for the
//! human's side-by-side review.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use image::{GenericImage, Rgba, RgbaImage};

/// Space between the two images, and around them, in pixels.
const GAP: u32 = 16;
const BACKGROUND: Rgba<u8> = Rgba([128, 128, 128, 255]);

/// What a comparison did, one line per image for the CI log.
#[derive(Debug, Default)]
pub struct Report {
    pub lines: Vec<String>,
    /// Whether any image could not be compared (unreadable or unwritable). An
    /// image present in only one folder is reported, not a failure.
    pub failed: bool,
}

/// Writes `<out>/<name>.png` for every PNG in `old` and every PNG in `new`:
/// the two side by side, or the one that exists beside an empty panel.
///
/// # Errors
/// `out` cannot be created or a folder cannot be listed.
pub fn compare(old: &Path, new: &Path, out: &Path) -> Result<Report, String> {
    std::fs::create_dir_all(out).map_err(|e| format!("cannot create {}: {e}", out.display()))?;
    let mut names = png_names(old)?;
    for name in png_names(new)? {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names.sort();
    let mut report = Report::default();
    for name in names {
        let shown = name.to_string_lossy().into_owned();
        let old_image = load(&old.join(&name));
        let new_image = load(&new.join(&name));
        let line = match (old_image, new_image) {
            (Err(e), _) if old.join(&name).exists() => Err(e),
            (_, Err(e)) if new.join(&name).exists() => Err(e),
            (old_image, new_image) => {
                let side = side_by_side(old_image.ok().as_ref(), new_image.ok().as_ref());
                side.save(out.join(&name))
                    .map_err(|e| format!("cannot write {shown}: {e}"))
            }
        };
        match line {
            Ok(()) if !new.join(&name).exists() => {
                report
                    .lines
                    .push(format!("removed {shown}: only the old image exists"));
            }
            Ok(()) if !old.join(&name).exists() => {
                report.lines.push(format!("new {shown}: no old image"));
            }
            Ok(()) => report.lines.push(format!("ok {shown}")),
            Err(e) => {
                report.failed = true;
                report.lines.push(format!("FAIL {shown}: {e}"));
            }
        }
    }
    Ok(report)
}

fn png_names(dir: &Path) -> Result<Vec<OsString>, String> {
    let mut names = Vec::new();
    let entries =
        std::fs::read_dir(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
    for entry in entries {
        let path: PathBuf = entry.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        if path.extension().is_some_and(|e| e == "png") {
            if let Some(name) = path.file_name() {
                names.push(name.to_owned());
            }
        }
    }
    Ok(names)
}

fn load(path: &Path) -> Result<RgbaImage, String> {
    image::open(path)
        .map(image::DynamicImage::into_rgba8)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))
}

/// The two images on a grey ground, top-aligned; a missing one leaves its
/// panel empty.
fn side_by_side(old: Option<&RgbaImage>, new: Option<&RgbaImage>) -> RgbaImage {
    let dims = |i: Option<&RgbaImage>| i.map_or((0, 0), RgbaImage::dimensions);
    let ((ow, oh), (nw, nh)) = (dims(old), dims(new));
    let mut out = RgbaImage::from_pixel(ow + nw + GAP * 3, oh.max(nh) + GAP * 2, BACKGROUND);
    for (image, x) in [(old, GAP), (new, ow + GAP * 2)] {
        if let Some(image) = image {
            out.copy_from(image, x, GAP)
                .expect("the canvas is sized to hold both images");
        }
    }
    out
}
