// Reads lines "json_path radius yaw roll pitch out_raw" from stdin; writes w,h (u32 le) + RGBA bytes.
use std::io::{BufRead, Write};
use bf_picture::sprite::{Mesh, render_sprite_pitched};
fn main() {
    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let p: Vec<&str> = line.split('\t').collect();
        if p.len() < 6 { continue; }
        let text = std::fs::read_to_string(p[0]).unwrap();
        let mesh = Mesh::from_json(&text).unwrap();
        let r: u32 = p[1].parse().unwrap();
        let yaw: f64 = p[2].parse().unwrap();
        let roll: f64 = p[3].parse().unwrap();
        let pitch: f64 = p[4].parse().unwrap();
        let img = render_sprite_pitched(&mesh, r, yaw, roll, pitch);
        let mut f = std::fs::File::create(p[5]).unwrap();
        f.write_all(&(img.w as u32).to_le_bytes()).unwrap();
        f.write_all(&(img.h as u32).to_le_bytes()).unwrap();
        f.write_all(&img.data).unwrap();
    }
}
