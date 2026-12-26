//! Sheets of frames and moving strips of them, for the benches (`src/bin/`).

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use bf_picture::img::Rgb8;

/// The middle `w` by `h` pixels of `img`.
pub fn crop(img: &Rgb8, (w, h): (usize, usize)) -> Rgb8 {
    let (x0, y0) = ((img.w - w) / 2, (img.h - h) / 2);
    let mut out = Rgb8::new(w, h, 3);
    for y in 0..h {
        out.row_mut(y).copy_from_slice(&img.row(y0 + y)[3 * x0..3 * (x0 + w)]);
    }
    out
}

/// The cells `cols` in a row, three pixels apart, each pixel `scale` times as big.
pub fn grid(cells: &[Rgb8], cols: usize, scale: usize) -> Rgb8 {
    let (cw, ch) = (cells[0].w * scale, cells[0].h * scale);
    let rows = cells.len().div_ceil(cols);
    let gap = 3;
    let mut out = Rgb8::filled(cols * (cw + gap) - gap, rows * (ch + gap) - gap, &[255, 0, 160]);
    for (i, c) in cells.iter().enumerate() {
        let (x0, y0) = ((i % cols) * (cw + gap), (i / cols) * (ch + gap));
        for y in 0..ch {
            for x in 0..cw {
                let px = c.px(x / scale, y / scale);
                out.px_mut(x0 + x, y0 + y).copy_from_slice(px);
            }
        }
    }
    out
}

/// `img` at a `k`th of its size: every `k` by `k` pixels their mean, as a phone's small picture has them.
pub fn shrink(img: &Rgb8, k: usize) -> Rgb8 {
    let (w, h) = (img.w / k, img.h / k);
    let mut out = Rgb8::new(w, h, 3);
    for y in 0..h {
        for x in 0..w {
            let mut sum = [0_usize; 3];
            for j in 0..k {
                for i in 0..k {
                    let px = img.px(x * k + i, y * k + j);
                    for (s, &v) in sum.iter_mut().zip(px) {
                        *s += usize::from(v);
                    }
                }
            }
            let px = out.px_mut(x, y);
            for (v, s) in px.iter_mut().zip(sum) {
                *v = (s / (k * k)) as u8;
            }
        }
    }
    out
}

/// Writes `frames` as a moving picture to `to`, an `.mp4` or a `.gif`, `fps` a second and `scale` times as big. Needs
/// ffmpeg.
///
/// # Errors
/// If there is no frame, the folder cannot be made or ffmpeg fails.
pub fn encode(frames: &[Rgb8], fps: f64, scale: usize, to: &Path) -> Result<(), String> {
    folder(to)?;
    let first = frames.first().ok_or("no frames")?;
    let (w, h) = (first.w * scale / 2 * 2, first.h * scale / 2 * 2);
    let mut cmd = Command::new("ffmpeg");
    cmd.args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgb24"])
        .args(["-s", &format!("{}x{}", first.w, first.h), "-r", &format!("{fps}")])
        .args(["-i", "-"]);
    if to.extension().is_some_and(|e| e == "gif") {
        cmd.args([
            "-vf",
            &format!(
                "scale={w}:{h}:flags=neighbor,split[a][b];[a]palettegen=stats_mode=diff[p];[b][p]paletteuse=dither=none"
            ),
        ]);
    } else {
        cmd.args([
            "-vf",
            &format!("scale={w}:{h}:flags=neighbor"),
            "-c:v",
            "libx264",
            "-crf",
            "16",
        ])
        .args(["-pix_fmt", "yuv420p"]);
    }
    let mut child = cmd
        .arg(to)
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| format!("ffmpeg did not start ({e}): give a folder for PNGs instead"))?;
    if let Some(mut pipe) = child.stdin.take() {
        for f in frames {
            pipe.write_all(&f.data).map_err(|e| format!("ffmpeg stopped: {e}"))?;
        }
    }
    let done = child.wait().map_err(|e| e.to_string())?;
    if done.success() {
        Ok(())
    } else {
        Err("ffmpeg failed".into())
    }
}

/// Makes the folder `to` lies in.
///
/// # Errors
/// If it cannot be made.
pub fn folder(to: &Path) -> Result<(), String> {
    match to.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))
        }
        _ => Ok(()),
    }
}

/// Writes `img` as a PNG to `to`.
///
/// # Errors
/// If the file cannot be written.
pub fn write_png(to: &Path, img: &Rgb8) -> Result<(), String> {
    folder(to)?;
    let say = |e: &dyn std::fmt::Display| format!("{}: {e}", to.display());
    let file = std::fs::File::create(to).map_err(|e| say(&e))?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), img.w as u32, img.h as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.set_compression(png::Compression::Fast);
    let mut w = enc.write_header().map_err(|e| say(&e))?;
    w.write_image_data(&img.data).map_err(|e| say(&e))
}
