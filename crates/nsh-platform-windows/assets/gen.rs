// Generates the open-hand ("grab") and fist ("grabbing") cursors as
// Windows .cur files plus a zoomed BMP preview for eyeballing.
// Run: rustc gen.rs && ./gen.exe

use std::fs;

type P = (f32, f32);

fn seg_dist(p: P, a: P, b: P) -> f32 {
    let (ax, ay) = a;
    let (bx, by) = b;
    let (px, py) = p;
    let dx = bx - ax;
    let dy = by - ay;
    let len2 = dx * dx + dy * dy;
    let t = if len2 == 0.0 {
        0.0
    } else {
        (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0)
    };
    let (qx, qy) = (ax + t * dx, ay + t * dy);
    ((px - qx) * (px - qx) + (py - qy) * (py - qy)).sqrt()
}

fn capsule(p: P, a: P, b: P, r: f32) -> bool {
    seg_dist(p, a, b) <= r
}

fn ellipse(p: P, c: P, rx: f32, ry: f32) -> bool {
    let dx = (p.0 - c.0) / rx;
    let dy = (p.1 - c.1) / ry;
    dx * dx + dy * dy <= 1.0
}

fn rrect(p: P, x0: f32, y0: f32, x1: f32, y1: f32, r: f32) -> bool {
    let cx = p.0.clamp(x0 + r, x1 - r);
    let cy = p.1.clamp(y0 + r, y1 - r);
    let dx = p.0 - cx;
    let dy = p.1 - cy;
    dx * dx + dy * dy <= r * r
}

fn circle(p: P, c: P, r: f32) -> bool {
    let dx = p.0 - c.0;
    let dy = p.1 - c.1;
    dx * dx + dy * dy <= r * r
}

/// Open hand: four fingers up, thumb out to the left.
fn open_hand(p: P) -> bool {
    let fingers = [
        capsule(p, (9.5, 6.0), (9.5, 17.5), 1.7),
        capsule(p, (13.5, 3.5), (13.5, 17.5), 1.7),
        capsule(p, (17.5, 5.0), (17.5, 17.5), 1.7),
        capsule(p, (21.5, 7.0), (21.5, 17.5), 1.7),
    ];
    let palm = rrect(p, 7.0, 14.0, 23.5, 24.5, 4.2);
    let thumb = capsule(p, (8.0, 20.0), (4.5, 15.0), 2.0);
    fingers.iter().any(|&f| f) || palm || thumb
}

/// Closed fist: rounded mass, knuckle bumps on top, thumb wrapped low.
fn closed_fist(p: P) -> bool {
    let mass = rrect(p, 8.0, 10.5, 24.0, 24.0, 5.0);
    let knuckles = [
        circle(p, (11.5, 11.5), 2.2),
        circle(p, (15.2, 10.3), 2.2),
        circle(p, (18.9, 10.7), 2.2),
        circle(p, (22.4, 11.7), 2.2),
    ];
    let thumb = capsule(p, (7.2, 20.5), (13.5, 18.0), 2.5);
    mass || knuckles.iter().any(|&k| k) || thumb
}

const S: usize = 32;
const SS: usize = 4; // supersample factor

fn raster(shape: fn(P) -> bool) -> Vec<Vec<bool>> {
    let n = S * SS;
    let mut m = vec![vec![false; n]; n];
    for y in 0..n {
        for x in 0..n {
            let p = (
                (x as f32 + 0.5) / SS as f32,
                (y as f32 + 0.5) / SS as f32,
            );
            m[y][x] = shape(p);
        }
    }
    let mut out = vec![vec![false; S]; S];
    for y in 0..S {
        for x in 0..S {
            let mut hits = 0;
            for sy in 0..SS {
                for sx in 0..SS {
                    if m[y * SS + sy][x * SS + sx] {
                        hits += 1;
                    }
                }
            }
            out[y][x] = hits * 2 >= SS * SS;
        }
    }
    out
}

fn cur(mask: &[Vec<bool>], hot: (u32, u32)) -> Vec<u8> {
    let mut img: Vec<u8> = Vec::new();
    // BITMAPINFOHEADER (height doubled: XOR + AND).
    img.extend_from_slice(&40u32.to_le_bytes());
    img.extend_from_slice(&(S as i32).to_le_bytes());
    img.extend_from_slice(&((S as i32) * 2).to_le_bytes());
    img.extend_from_slice(&1u16.to_le_bytes());
    img.extend_from_slice(&32u16.to_le_bytes());
    img.extend_from_slice(&0u32.to_le_bytes()); // compression
    img.extend_from_slice(&0u32.to_le_bytes()); // size image
    img.extend_from_slice(&0u32.to_le_bytes()); // ppm x
    img.extend_from_slice(&0u32.to_le_bytes()); // ppm y
    img.extend_from_slice(&0u32.to_le_bytes()); // colors used
    img.extend_from_slice(&0u32.to_le_bytes()); // important
    // XOR: 32bpp BGRA, bottom-up. Black outline, white fill.
    for y in (0..S).rev() {
        for x in 0..S {
            if mask[y][x] {
                let edge = (x == 0 || !mask[y][x - 1])
                    || (x == S - 1 || !mask[y][x + 1])
                    || (y == 0 || !mask[y - 1][x])
                    || (y == S - 1 || !mask[y + 1][x]);
                if edge {
                    img.extend_from_slice(&[0, 0, 0, 255]);
                } else {
                    img.extend_from_slice(&[255, 255, 255, 255]);
                }
            } else {
                img.extend_from_slice(&[0, 0, 0, 0]);
            }
        }
    }
    // AND mask: 1bpp, bottom-up, rows padded to 32 bits (all transparent).
    for _ in 0..S {
        img.extend_from_slice(&[0u8; 4]);
    }
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(&0u16.to_le_bytes()); // reserved
    out.extend_from_slice(&2u16.to_le_bytes()); // type: cursor
    out.extend_from_slice(&1u16.to_le_bytes()); // one image
    out.push(S as u8);
    out.push(S as u8);
    out.push(0); // palette
    out.push(0);
    out.extend_from_slice(&1u16.to_le_bytes()); // planes
    out.extend_from_slice(&32u16.to_le_bytes()); // bpp
    out.extend_from_slice(&(img.len() as u32).to_le_bytes());
    out.extend_from_slice(&22u32.to_le_bytes()); // offset
    out.extend_from_slice(&hot.0.to_le_bytes());
    out.extend_from_slice(&hot.1.to_le_bytes());
    out.extend_from_slice(&img);
    out
}

fn bmp(shapes: &[&[Vec<bool>]]) -> Vec<u8> {
    // Preview: each cursor scaled 6x, side by side, white bg.
    let z = 6usize;
    let gap = 4;
    let w = shapes.len() * (S * z + gap) + gap;
    let h = S * z + 2 * gap;
    let row = (w * 3 + 3) & !3;
    let mut px = vec![vec![[255u8, 255, 255]; w]; h];
    for (i, m) in shapes.iter().enumerate() {
        let ox = gap + i * (S * z + gap);
        for y in 0..S {
            for x in 0..S {
                if m[y][x] {
                    let edge = (x == 0 || !m[y][x - 1])
                        || (x == S - 1 || !m[y][x + 1])
                        || (y == 0 || !m[y - 1][x])
                        || (y == S - 1 || !m[y + 1][x]);
                    let c = if edge { [0, 0, 0] } else { [225, 225, 225] };
                    for dy in 0..z {
                        for dx in 0..z {
                            px[gap + y * z + dy][ox + x * z + dx] = c;
                        }
                    }
                }
            }
        }
    }
    let mut img: Vec<u8> = Vec::new();
    let data_len = row * h;
    img.extend_from_slice(&[66, 77]); // BM
    img.extend_from_slice(&((54 + data_len) as u32).to_le_bytes());
    img.extend_from_slice(&[0; 4]);
    img.extend_from_slice(&54u32.to_le_bytes());
    img.extend_from_slice(&40u32.to_le_bytes());
    img.extend_from_slice(&(w as i32).to_le_bytes());
    img.extend_from_slice(&(h as i32).to_le_bytes());
    img.extend_from_slice(&1u16.to_le_bytes());
    img.extend_from_slice(&24u16.to_le_bytes());
    img.extend_from_slice(&0u32.to_le_bytes());
    img.extend_from_slice(&(data_len as u32).to_le_bytes());
    img.extend_from_slice(&[0; 16]);
    for y in (0..h).rev() {
        for x in 0..w {
            let c = px[y][x];
            img.extend_from_slice(&[c[2], c[1], c[0]]);
        }
        for _ in 0..(row - w * 3) {
            img.push(0);
        }
    }
    img
}

fn main() {
    let open = raster(open_hand);
    let closed = raster(closed_fist);
    fs::write("grab_open.cur", cur(&open, (13, 17))).unwrap();
    fs::write("grab_closed.cur", cur(&closed, (13, 15))).unwrap();
    fs::write("preview.bmp", bmp(&[&open, &closed])).unwrap();
    println!("written");
}
