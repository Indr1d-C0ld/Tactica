//! Pittore del terreno: dipinge la mappa in pixel art isometrica 2:1.
//!
//! Ogni casella occupa sullo schermo un rombo di 32x16 pixel e ogni livello di
//! altezza 10 pixel: a ingrandimento 1 un pixel dipinto è un pixel dello
//! schermo. La luce viene da sinistra, quindi il disegno cambia con la vista:
//! se ne prepara uno per ognuna delle quattro rotazioni (`q`).
//!
//! I toni sono indici di rampe di sette colori: ombre, contatti e bordi in luce
//! spostano l'indice, non mescolano i colori, così il disegno resta netto.

use tactica_core::{Biome, Terrain};

pub const TW: i32 = 32;
pub const TH: i32 = 16;
/// Pixel per livello di altezza.
pub const LV: i32 = 10;
/// Di quanti pixel acqua e lava stanno sotto il bordo della casella.
pub const SUNK: i32 = 3;
pub const FRAMES: i32 = 4;
const PAGE: i32 = 1024;

type Ramp = [u32; 7];

const EARTH: Ramp = [
    0x24161c, 0x3b2426, 0x57352c, 0x774c36, 0x986945, 0xb98b5e, 0xd8b283,
];
const EARTH_MARSH: Ramp = [
    0x181619, 0x292425, 0x3e352e, 0x574a39, 0x72634a, 0x8f7f61, 0xb0a180,
];
const EARTH_HIGH: Ramp = [
    0x211d26, 0x373034, 0x524641, 0x706155, 0x907e6a, 0xb09f86, 0xd0c3a8,
];
const EARTH_VOLCANO: Ramp = [
    0x130e15, 0x231920, 0x37272c, 0x4f3837, 0x6a4d46, 0x876859, 0xa88a75,
];
const SAND: Ramp = [
    0x6b3f2a, 0x94603a, 0xbd8850, 0xdcae68, 0xefcb86, 0xf9e3a9, 0xfff6d2,
];
const LAVA: Ramp = [
    0x4a0f14, 0x8a1d14, 0xc23a10, 0xea6a10, 0xfb9c1e, 0xffd24a, 0xfff3a6,
];
const CRUST: Ramp = [
    0x120c11, 0x1e151b, 0x2e2028, 0x432f36, 0x5c4448, 0x7a5f5e, 0x9a7f78,
];

fn grass(b: Biome) -> Ramp {
    match b {
        Biome::Meadow => [
            0x1b3a2c, 0x275733, 0x387737, 0x52963b, 0x78b547, 0xa6d35c, 0xd9ee8c,
        ],
        Biome::Marsh => [
            0x1a2d2a, 0x274236, 0x395a3e, 0x517348, 0x708d57, 0x97ab6c, 0xc4cd90,
        ],
        Biome::Highlands => [
            0x1d3438, 0x2b4e47, 0x3f6d54, 0x5a8c60, 0x80aa72, 0xadc88d, 0xdde6b8,
        ],
        Biome::Desert => [
            0x3a3420, 0x574b29, 0x7a6a33, 0x9c8a42, 0xbca956, 0xd8c877, 0xefe5a4,
        ],
        Biome::Volcano => [
            0x272326, 0x3d3732, 0x564e3e, 0x72664a, 0x90825e, 0xaea27a, 0xcfc6a2,
        ],
    }
}

fn stone(b: Biome) -> Ramp {
    match b {
        Biome::Meadow | Biome::Highlands => [
            0x23222e, 0x383847, 0x525365, 0x717385, 0x9395a2, 0xb7b9be, 0xdddcd7,
        ],
        Biome::Marsh => [
            0x1e292b, 0x31403e, 0x4a5b53, 0x677769, 0x889481, 0xaab29b, 0xcfd2ba,
        ],
        Biome::Desert => [
            0x3b2430, 0x5c3a3d, 0x82564a, 0xa77a5c, 0xc79e76, 0xe0c197, 0xf4e2c0,
        ],
        Biome::Volcano => [
            0x17141c, 0x28232d, 0x3c3540, 0x544b55, 0x70656c, 0x8e8286, 0xb1a5a3,
        ],
    }
}

fn thicket(b: Biome) -> Ramp {
    match b {
        Biome::Marsh => [
            0x101f1f, 0x1a302b, 0x284538, 0x395c42, 0x52774d, 0x73935b, 0x9cb076,
        ],
        Biome::Volcano => [
            0x1c191c, 0x2c2726, 0x40392f, 0x584d3a, 0x736548, 0x92835e, 0xb3a67e,
        ],
        Biome::Desert => [
            0x24301f, 0x374627, 0x4f5f30, 0x6b7a3b, 0x8b9549, 0xadb160, 0xd0ce85,
        ],
        _ => [
            0x0f2422, 0x17382c, 0x214f33, 0x2f683a, 0x458441, 0x68a54b, 0x99c65e,
        ],
    }
}

fn water(b: Biome) -> Ramp {
    match b {
        Biome::Marsh => [
            0x14333a, 0x1f4d4f, 0x2e6a64, 0x458979, 0x6aa88e, 0x9ac8a8, 0xd5ecca,
        ],
        Biome::Highlands => [
            0x163060, 0x20508a, 0x3278ae, 0x52a2c8, 0x84c8dc, 0xb9e6ec, 0xf2fcfc,
        ],
        Biome::Desert => [
            0x0f4a63, 0x17708a, 0x239aa6, 0x46c0ba, 0x82dccb, 0xbdf0de, 0xf4fdf2,
        ],
        _ => [
            0x123a6b, 0x1a5591, 0x2478b4, 0x3a9fd0, 0x68c6e2, 0xa5e6ee, 0xeafcf8,
        ],
    }
}

fn earth(b: Biome) -> Ramp {
    match b {
        Biome::Marsh => EARTH_MARSH,
        Biome::Highlands => EARTH_HIGH,
        Biome::Volcano => EARTH_VOLCANO,
        _ => EARTH,
    }
}

// ------------------------------------------------------------------ rumore

fn hash(x: i32, y: i32, salt: u32) -> u32 {
    let mut h = (x as u32)
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add((y as u32).wrapping_mul(0x85EB_CA77))
        .wrapping_add(salt.wrapping_mul(0xC2B2_AE3D));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

/// Un numero fra 0 e 1 per ogni punto intero.
fn rnd(x: i32, y: i32, salt: u32) -> f32 {
    (hash(x, y, salt) & 0xFFFF) as f32 / 65535.0
}

/// Rumore morbido fra 0 e 1; `py` è il periodo verticale (0 = nessuno).
fn noise_p(x: f32, y: f32, py: i32, salt: u32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (x - xi, y - yi);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (xi, yi) = (xi as i32, yi as i32);
    let wrap = |v: i32| if py > 0 { v.rem_euclid(py) } else { v };
    let at = |a: i32, b: i32| rnd(xi + a, wrap(yi + b), salt);
    let top = at(0, 0) + (at(1, 0) - at(0, 0)) * sx;
    let bot = at(0, 1) + (at(1, 1) - at(0, 1)) * sx;
    top + (bot - top) * sy
}

fn noise(x: f32, y: f32, salt: u32) -> f32 {
    noise_p(x, y, 0, salt)
}

fn fbm(x: f32, y: f32, salt: u32) -> f32 {
    noise(x, y, salt) * 0.6
        + noise(x * 2.1, y * 2.1, salt + 1) * 0.28
        + noise(x * 4.3, y * 4.3, salt + 2) * 0.12
}

/// Celle irregolari: (identità, distanza dal centro, distanza dal confine, dx, dy).
fn cells(x: f32, y: f32, salt: u32) -> (u32, f32, f32, f32, f32) {
    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
    let (mut d1, mut d2) = (9.0f32, 9.0f32);
    let (mut id, mut ox, mut oy) = (0, 0.0, 0.0);
    for j in -1..=1 {
        for i in -1..=1 {
            let (cx, cy) = (xi + i, yi + j);
            let px = cx as f32 + 0.15 + 0.7 * rnd(cx, cy, salt);
            let py = cy as f32 + 0.15 + 0.7 * rnd(cx, cy, salt + 7);
            let (dx, dy) = (x - px, y - py);
            let d = (dx * dx + dy * dy).sqrt();
            if d < d1 {
                d2 = d1;
                d1 = d;
                (id, ox, oy) = (hash(cx, cy, salt + 13), dx, dy);
            } else if d < d2 {
                d2 = d;
            }
        }
    }
    (id, d1, d2 - d1, ox, oy)
}

// ------------------------------------------------------------------ mappa

#[derive(Clone, Copy, PartialEq)]
pub struct Cell {
    pub height: i32,
    pub terrain: Terrain,
}

fn liquid(t: Terrain) -> bool {
    matches!(t, Terrain::Water | Terrain::Lava)
}

/// Quota della sommità, in pixel.
pub fn top_px(c: Cell) -> i32 {
    (c.height + 1) * LV - if liquid(c.terrain) { SUNK } else { 0 }
}

/// Un disegno finito: immagini RGBA e triangoli già pronti.
#[derive(Default)]
pub struct Painted {
    pub size: (i32, i32),
    pub pixels: Vec<u8>,
    pub verts: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    /// Acqua e lava: `FRAMES` fotogrammi affiancati.
    pub anim_size: (i32, i32),
    pub anim_pixels: Vec<u8>,
    pub anim_verts: Vec<[f32; 3]>,
    pub anim_uvs: Vec<[f32; 2]>,
}

/// La mappa vista dalla rotazione `q`: `u` cresce verso destra in basso, `v`
/// verso sinistra in basso.
struct View<'a> {
    w: i32,
    h: i32,
    q: i32,
    cells: &'a [Cell],
    biome: Biome,
    salt: u32,
}

/// Impaccatore a ripiani.
struct Shelf {
    width: i32,
    x: i32,
    y: i32,
    row: i32,
}

impl Shelf {
    fn put(&mut self, w: i32, h: i32) -> (i32, i32) {
        if self.x + w > self.width {
            self.x = 0;
            self.y += self.row;
            self.row = 0;
        }
        let at = (self.x, self.y);
        self.x += w;
        self.row = self.row.max(h);
        at
    }
}

fn rgb(ramp: &Ramp, tone: f32) -> [u8; 4] {
    let c = ramp[(tone.round() as i32).clamp(0, 6) as usize];
    [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]
}

fn hexa(c: u32) -> [u8; 4] {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]
}

const CLEAR: [u8; 4] = [0, 0, 0, 0];

impl View<'_> {
    /// Dimensioni della griglia (u, v).
    fn dims(&self) -> (i32, i32) {
        if self.q % 2 == 0 {
            (self.w, self.h)
        } else {
            (self.h, self.w)
        }
    }

    /// Punto della griglia vista -> mondo (x, z).
    fn world(&self, u: f32, v: f32) -> (f32, f32) {
        let (w, h) = (self.w as f32, self.h as f32);
        match self.q {
            0 => (u, v),
            1 => (v, h - u),
            2 => (w - u, h - v),
            _ => (w - v, u),
        }
    }

    fn cell(&self, u: i32, v: i32) -> Option<Cell> {
        let (du, dv) = self.dims();
        if u < 0 || v < 0 || u >= du || v >= dv {
            return None;
        }
        let (x, z) = self.world(u as f32 + 0.5, v as f32 + 0.5);
        Some(self.cells[(z as i32 * self.w + x as i32) as usize])
    }

    /// Quanto la luce è coperta: si risale verso sinistra cercando rilievi.
    fn shadow(&self, u: f32, v: f32, top: f32) -> bool {
        let mut t = 0.08;
        while t < 4.0 {
            let Some(c) = self.cell((u - t).floor() as i32, (v + t * 0.35).floor() as i32) else {
                return false;
            };
            if top_px(c) as f32 > top + 1.0 + t * 13.0 {
                return true;
            }
            t += 0.08;
        }
        false
    }

    /// Scurimento vicino alle pareti più alte (toni).
    fn contact(&self, iu: i32, iv: i32, fu: f32, fv: f32, top: i32) -> f32 {
        let mut dark: f32 = 0.0;
        for (du, dv, d) in [(-1, 0, fu), (0, -1, fv), (1, 0, 1.0 - fu), (0, 1, 1.0 - fv)] {
            if let Some(c) = self.cell(iu + du, iv + dv)
                && top_px(c) > top + SUNK
            {
                dark = dark.max(if d < 0.1 {
                    1.6
                } else if d < 0.24 {
                    0.8
                } else {
                    0.0
                });
            }
        }
        dark
    }

    /// Distanza (in caselle) dalla prima casella che non soddisfa `same`.
    fn edge_distance(&self, u: f32, v: f32, same: impl Fn(Option<Cell>) -> bool) -> f32 {
        let (iu, iv) = (u.floor() as i32, v.floor() as i32);
        let mut best = 1.5f32;
        for dv in -1..=1 {
            for du in -1..=1 {
                if (du, dv) != (0, 0) && !same(self.cell(iu + du, iv + dv)) {
                    let (lo_u, lo_v) = ((iu + du) as f32, (iv + dv) as f32);
                    let ex = (lo_u - u).max(u - lo_u - 1.0).max(0.0);
                    let ey = (lo_v - v).max(v - lo_v - 1.0).max(0.0);
                    best = best.min((ex * ex + ey * ey).sqrt());
                }
            }
        }
        best
    }

    /// Terreno del punto: fra caselle solide alla stessa quota il confine è
    /// frastagliato, non dritto.
    fn blended(&self, u: f32, v: f32, own: Cell) -> Terrain {
        let (x, z) = self.world(u, v);
        let du = (noise(x * 5.0, z * 5.0, self.salt + 21) - 0.5) * 0.5;
        let dv = (noise(x * 5.0, z * 5.0, self.salt + 22) - 0.5) * 0.5;
        match self.cell((u + du).floor() as i32, (v + dv).floor() as i32) {
            Some(c) if c.height == own.height && !liquid(c.terrain) => c.terrain,
            _ => own.terrain,
        }
    }

    // -------------------------------------------------------------- sommità

    fn top_pixel(&self, iu: i32, iv: i32, px: i32, py: i32) -> [u8; 4] {
        let own = self.cell(iu, iv).expect("casella");
        let to_uv = |px: i32, py: i32| {
            let (a, b) = ((px as f32 + 0.5 - 16.0) / 16.0, (py as f32 + 0.5) / 8.0);
            ((a + b) / 2.0, (b - a) / 2.0)
        };
        let (ru, rv) = to_uv(px, py);
        // Fuori dal rombo si continua il colore del bordo: niente cuciture.
        let (fu, fv) = (ru.clamp(0.002, 0.998), rv.clamp(0.002, 0.998));
        let (u, v) = (iu as f32 + fu, iv as f32 + fv);
        let (x, z) = self.world(u, v);
        let top = top_px(own);
        // Coordinate di schermo continue, per fili d'erba e punti di luce.
        let sx = (iu - iv) * 16 + px;
        let sy = (iu + iv) * 8 + py;

        let mut light = -self.contact(iu, iv, fu, fv, top);
        if self.shadow(u, v, top as f32) {
            light -= 1.7;
        } else if self.shadow(u - 0.05, v, top as f32) && (sx + sy) % 2 == 0 {
            light -= 1.0;
        }
        // Bordi: in luce verso il vuoto, appena segnati fra caselle pari.
        let (bu, bv) = to_uv(px, py + 1);
        let (tu, tv) = to_uv(px, py - 1);
        let lower = |du: i32, dv: i32| self.cell(iu + du, iv + dv).is_none_or(|c| top_px(c) < top);
        let mut rim = 0.0;
        if bu >= 1.0 {
            rim = if lower(1, 0) { 0.9 } else { -0.55 };
        } else if bv >= 1.0 {
            rim = if lower(0, 1) { 1.5 } else { -0.55 };
        } else if (tu <= 0.0 && lower(-1, 0)) || (tv <= 0.0 && lower(0, -1)) {
            rim = 0.6;
        }
        let terrain = self.blended(u, v, own);
        let mut c = match terrain {
            Terrain::Grass => self.grass(x, z, sx, sy, light + rim),
            Terrain::Stone => self.stone(x, z, own.height, light + rim),
            Terrain::Sand => self.sand(x, z, sx, sy, light + rim),
            _ => self.undergrowth(x, z, sx, sy, light + rim),
        };
        // Bagliore della lava sulle caselle vicine.
        let glow = self.edge_distance(u, v, |c| c.is_none_or(|c| c.terrain != Terrain::Lava));
        if glow < 0.42 && (glow < 0.22 || (sx + sy) % 2 == 0) {
            c = mix(c, hexa(0xff7a24), if glow < 0.12 { 0.5 } else { 0.28 });
        }
        c
    }

    fn grass(&self, x: f32, z: f32, sx: i32, sy: i32, light: f32) -> [u8; 4] {
        let ramp = grass(self.biome);
        let s = self.salt;
        let patch = fbm(x * 0.55, z * 0.55, s + 1);
        let mut tone = 3.0 + ((patch - 0.5) * 5.0).clamp(-1.0, 1.0).round() * 0.7;
        tone += (noise(x * 3.0, z * 3.0, s + 4) - 0.5) * 1.1;
        // Ciuffi: due fili chiari su una base scura, in posizioni sparse.
        let (gx, gy) = (sx.div_euclid(6), sy.div_euclid(5));
        let r = hash(gx, gy, s + 31);
        if r % 100 < 46 {
            let ox = (r >> 8) as i32 % 3 + 1;
            let oy = (r >> 12) as i32 % 2 + 1;
            let (dx, dy) = (sx.rem_euclid(6) - ox, sy.rem_euclid(5) - oy);
            match (dx, dy) {
                (0, 0) | (2, 0) => tone += 1.5,
                (0, 1) | (2, 1) => tone += 0.8,
                (1, 1) | (1, 2) => tone -= 1.1,
                _ => {}
            }
        }
        // Fiorellini a gruppi, dove il prato è più chiaro.
        if light > -0.9 && noise(x * 0.9, z * 0.9, s + 40) > 0.62 {
            let (fx, fy) = (sx.div_euclid(5), sy.div_euclid(4));
            let r = hash(fx, fy, s + 41);
            if r % 100 < 24 {
                let (dx, dy) = (sx.rem_euclid(5) - 1, sy.rem_euclid(4) - 1);
                let petals: [u32; 4] = match self.biome {
                    Biome::Marsh => [0xb68ae0, 0xe2d9f4, 0x8c6fc4, 0xe6d27a],
                    Biome::Volcano | Biome::Desert => [0xe8874a, 0xf4d27c, 0xd65f3c, 0xf4d27c],
                    _ => [0xfdf6e0, 0xf6c944, 0xef6f8c, 0x8fb4f4],
                };
                let col = petals[(r >> 9) as usize % 4];
                match (dx, dy) {
                    (0, 0) => return hexa(0xf7d34e),
                    (1, 0) | (-1, 0) | (0, -1) => return hexa(col),
                    (0, 1) => tone -= 1.4,
                    _ => {}
                }
            }
        }
        rgb(&ramp, tone + light)
    }

    fn stone(&self, x: f32, z: f32, height: i32, light: f32) -> [u8; 4] {
        let s = self.salt;
        let (wx, wz) = (
            x + noise(x * 3.0, z * 3.0, s + 50) * 0.16,
            z + noise(x * 3.0, z * 3.0, s + 51) * 0.16,
        );
        let (id, _, edge, dx, dy) = cells(wx * 2.3, wz * 2.3, s + 52);
        let mut tone = 3.3 + ((id >> 4) % 5) as f32 * 0.32;
        // Ogni lastra è bombata: chiara verso la luce, scura dall'altra parte.
        let (lu, lv) = self.toward_light(dx, dy);
        tone += (lv - lu) * 1.1;
        tone += (noise(x * 9.0, z * 9.0, s + 53) - 0.5) * 0.9;
        if edge < 0.1 {
            tone = 1.2;
        } else if edge < 0.17 {
            tone -= 0.7;
        }
        // Muschio nelle fessure, neve sulle cime dell'altopiano.
        let moss = fbm(x * 0.8, z * 0.8, s + 55);
        if matches!(self.biome, Biome::Meadow | Biome::Marsh) && moss > 0.6 && edge < 0.34 {
            return rgb(&grass(self.biome), 2.4 + (moss - 0.6) * 6.0 + light);
        }
        if self.biome == Biome::Highlands && height >= 5 && moss + height as f32 * 0.035 > 0.7 {
            let snow: Ramp = [
                0x4a5a86, 0x6d80aa, 0x93a7c8, 0xb8cbe0, 0xd6e4ee, 0xeef6f8, 0xffffff,
            ];
            let crease = if edge < 0.07 { 1.5 } else { 0.0 };
            return rgb(
                &snow,
                5.2 - crease
                    + (noise(x * 2.4, z * 2.4, s + 56) - 0.5) * 1.8
                    + (lv - lu) * 0.8
                    + light * 1.2,
            );
        }
        rgb(&stone(self.biome), tone + light)
    }

    /// Componenti di un vettore del mondo lungo gli assi della vista.
    fn toward_light(&self, dx: f32, dz: f32) -> (f32, f32) {
        match self.q {
            0 => (dx, dz),
            1 => (-dz, dx),
            2 => (-dx, -dz),
            _ => (dz, -dx),
        }
    }

    fn sand(&self, x: f32, z: f32, sx: i32, sy: i32, light: f32) -> [u8; 4] {
        let s = self.salt;
        let warp = fbm(x * 0.7, z * 0.7, s + 60) * 5.5;
        let wave = ((x * 0.75 + z * 0.35) * 9.0 + warp * 3.0).sin();
        let mut tone = 3.9 + (fbm(x * 0.5, z * 0.5, s + 61) - 0.5) * 1.6;
        if wave > 0.82 {
            tone += 1.0;
        } else if wave < -0.86 {
            tone -= 0.9;
        }
        let r = hash(sx.div_euclid(9), sy.div_euclid(7), s + 62);
        if r % 100 < 14 {
            let (dx, dy) = (sx.rem_euclid(9) - 3, sy.rem_euclid(7) - 2);
            match (dx, dy) {
                (0, 0) | (1, 0) => return rgb(&stone(self.biome), 5.0 + light),
                (0, 1) | (1, 1) | (2, 1) => return rgb(&stone(self.biome), 3.0 + light),
                (1, 2) | (2, 2) => tone -= 1.2,
                _ => {}
            }
        }
        rgb(&SAND, tone + light)
    }

    /// Sottobosco: foglie larghe a strati, con vuoti scuri.
    fn undergrowth(&self, x: f32, z: f32, sx: i32, sy: i32, light: f32) -> [u8; 4] {
        let s = self.salt;
        let (id, d, edge, dx, dy) = cells(sx as f32 / 5.2, sy as f32 / 3.9, s + 70);
        let mut tone =
            2.2 + ((id >> 3) % 4) as f32 * 0.45 + (fbm(x * 0.6, z * 0.6, s + 71) - 0.5) * 1.8;
        tone -= (dx * 0.8 + dy * 1.7) * 1.3;
        if edge < 0.14 {
            tone -= 1.6;
        } else if d < 0.16 && id % 3 == 0 {
            tone += 0.9;
        }
        if id % 41 == 0 && d < 0.3 {
            // Bacche.
            return hexa(if dy < 0.0 { 0xf0607a } else { 0xa82c50 });
        }
        rgb(&thicket(self.biome), tone + light)
    }

    // -------------------------------------------------------------- liquidi

    fn liquid_pixel(&self, iu: i32, iv: i32, px: i32, py: i32, frame: i32) -> [u8; 4] {
        let own = self.cell(iu, iv).expect("casella");
        let (a, b) = ((px as f32 + 0.5 - 16.0) / 16.0, (py as f32 + 0.5) / 8.0);
        let (fu, fv) = (
            ((a + b) / 2.0).clamp(0.002, 0.998),
            ((b - a) / 2.0).clamp(0.002, 0.998),
        );
        let (u, v) = (iu as f32 + fu, iv as f32 + fv);
        let (x, z) = self.world(u, v);
        let top = top_px(own);
        let s = self.salt;
        let sx = (iu - iv) * 16 + px;
        let sy = (iu + iv) * 8 + py;
        let ph = frame as f32 / FRAMES as f32 * std::f32::consts::TAU;
        let (cx, cz) = (ph.cos() * 0.22, ph.sin() * 0.22);
        let shade = if self.shadow(u, v, top as f32) {
            -1.0
        } else {
            0.0
        };
        // La sponda: caselle solide non più basse dell'acqua.
        let shore = self.edge_distance(u, v, |c| {
            c.is_none_or(|c| c.terrain == own.terrain || top_px(c) < top)
        });
        if own.terrain == Terrain::Lava {
            let warp = noise(x * 2.0 + cx, z * 2.0 + cz, s + 80) * 0.35;
            let (id, _, edge, dx, dy) = cells(x * 2.0 + warp, z * 2.0 - warp, s + 81);
            let glow = 0.2 + 0.07 * (ph + (id % 7) as f32).sin();
            if edge < glow || id % 5 == 0 {
                let heat = noise(x * 6.0 + cx * 2.0, z * 6.0 + cz * 2.0, s + 82);
                return rgb(
                    &LAVA,
                    5.6 - edge / glow.max(0.1) * 2.6 * f32::from(u8::from(id % 5 != 0))
                        + (heat - 0.5) * 2.4,
                );
            }
            let (lu, lv) = self.toward_light(dx, dy);
            let hot = if edge < glow + 0.09 {
                return rgb(&LAVA, 0.6);
            } else {
                0.0
            };
            return rgb(
                &CRUST,
                2.4 + (lv - lu) * 2.0 + (noise(x * 8.0, z * 8.0, s + 83) - 0.5) * 1.6 + hot + shade,
            );
        }
        let ramp = water(self.biome);
        let foam = 0.08 + 0.05 * noise(x * 6.0 + cx * 3.0, z * 6.0 + cz * 3.0, s + 84) * 2.0;
        if shore < foam {
            return rgb(&ramp, 6.0 + shade * 1.5);
        }
        if (0.0..0.035).contains(&(shore - foam - 0.07)) && (sx + frame) % 3 != 0 {
            return rgb(&ramp, 4.7 + shade);
        }
        let mut tone = 3.1 - (shore.min(1.2) * 1.35) + (fbm(x * 0.8, z * 0.8, s + 85) - 0.5) * 1.4;
        // Riflessi: creste sottili che si deformano nel ciclo.
        let n = noise(x * 2.6 + cx, z * 2.6 + cz, s + 86) * 0.65
            + noise(x * 4.7 - cz, z * 4.7 + cx, s + 87) * 0.35;
        let crest = (n - 0.5).abs();
        if crest < 0.022 {
            tone += 1.9;
        } else if crest < 0.05 {
            tone += 0.8;
        }
        let r = hash(sx.div_euclid(11), sy.div_euclid(7), s + 88);
        if r % 100 < 16 && (r >> 8) as i32 % FRAMES == frame {
            let (dx, dy) = (sx.rem_euclid(11) - 5, sy.rem_euclid(7) - 3);
            if (dy == 0 && dx.abs() <= 1) || (dx == 0 && dy.abs() <= 1) {
                return rgb(&ramp, 6.0);
            }
        }
        rgb(&ramp, tone + shade)
    }

    // -------------------------------------------------------------- pareti

    /// Pixel di una parete: `c` colonna da sinistra (0-15), `r` pixel sotto il
    /// bordo superiore, `len` altezza visibile, `skirt` = bordo della mappa.
    #[allow(clippy::too_many_arguments)]
    fn side_pixel(
        &self,
        iu: i32,
        iv: i32,
        left: bool,
        c: i32,
        r: i32,
        len: i32,
        skirt: i32,
        frame: i32,
    ) -> [u8; 4] {
        let own = self.cell(iu, iv).expect("casella");
        let t = (c as f32 + 0.5) / 16.0;
        let (u, v) = if left {
            (iu as f32 + t, iv as f32 + 1.0)
        } else {
            (iu as f32 + 1.0, iv as f32 + 1.0 - t)
        };
        let (x, z) = self.world(u, v);
        // Ascissa continua lungo la parete, uguale fra caselle affiancate.
        let along = if left { iu * 16 + c } else { -iv * 16 + c };
        let s = self.salt + if left { 0 } else { 500 } + if left { iv } else { iu } as u32 * 17;
        let y = top_px(own) - r;
        let base = len - skirt;
        let mut light = if left { 0.35 } else { -0.95 };
        light -= (r as f32 / 38.0).min(1.6);
        if skirt == 0 && r >= base - 3 {
            light -= 0.8;
        }
        if liquid(own.terrain) {
            return self.fall(own.terrain, along, r, y, len, skirt, frame, light, s);
        }
        if r >= base {
            // Sotto il livello zero: roccia che si assottiglia nel vuoto.
            let deep = r - base;
            let cut = 5.0
                + noise(along as f32 / 7.0, 0.5, s + 90) * 15.0
                + noise(along as f32 / 2.3, 1.5, s + 91) * 6.0;
            if deep as f32 > cut.min(skirt as f32 - 1.0) {
                return CLEAR;
            }
            light -= 0.6 + deep as f32 / 14.0;
            if deep as f32 > cut - 1.5 {
                light -= 1.5;
            }
        }
        let fringe = match own.terrain {
            Terrain::Grass => 2.0 + noise(along as f32 / 2.2, 3.0, s + 92) * 5.0,
            Terrain::Sand => 1.0 + noise(along as f32 / 4.0, 3.0, s + 92) * 3.0,
            Terrain::Thicket => 3.0 + noise(along as f32 / 2.0, 3.0, s + 92) * 8.0,
            _ => 1.0,
        };
        let rf = r as f32;
        if own.terrain != Terrain::Stone && rf < fringe {
            let tip = rf + 1.0 >= fringe;
            let fall =
                4.3 - rf * 0.45 - if tip { 1.1 } else { 0.0 } + (rnd(along, 0, s + 93) - 0.5) * 1.5;
            return match own.terrain {
                Terrain::Grass => rgb(&grass(self.biome), fall + light),
                Terrain::Sand => rgb(&SAND, fall + 0.8 + light),
                _ => rgb(&thicket(self.biome), fall - 0.8 + light),
            };
        }
        if own.terrain != Terrain::Stone && rf < fringe + 1.5 {
            light -= 1.0;
        }
        let (fa, fy) = (along as f32, y as f32);
        match own.terrain {
            Terrain::Stone => self.cliff(fa, fy, light + if r == 0 { 1.3 } else { 0.0 }, s, x + z),
            Terrain::Sand => {
                // Arenaria: strati sottili ondulati.
                let wob = noise(fa / 11.0, 0.0, s + 94) * 5.0;
                let band = ((fy + wob) / 3.0).floor() as i32;
                let mut tone = 2.3 + rnd(band, 0, self.salt + 95) * 2.2;
                if ((fy + wob) / 3.0).fract().abs() < 0.3 && rnd(band, 1, self.salt + 95) > 0.5 {
                    tone -= 1.1;
                }
                rgb(&SAND, tone + (rnd(along, y, s + 96) - 0.5) * 0.5 + light)
            }
            _ => {
                let ramp = earth(self.biome);
                // Sassi incastonati nella terra.
                let (id, d, _, dx, dy) = cells(fa / 7.5, fy / 6.0, s + 97);
                if id % 100 < 24 {
                    let size = 0.2 + (id >> 8 & 7) as f32 * 0.02;
                    if d < size {
                        return rgb(&stone(self.biome), 3.9 + (dy - dx) * 5.0 + light);
                    }
                    if d < size + 0.12 {
                        light -= 1.1;
                    }
                }
                let wob = noise(fa / 9.0, 0.0, s + 98) * 6.0;
                let band = noise(0.5, (fy + wob) / 4.5, self.salt + 99);
                let mut tone =
                    2.6 + (band - 0.5) * 2.6 + (noise(fa / 2.6, fy / 1.9, s + 100) - 0.5) * 1.9;
                // Radici sotto l'erba.
                if rf < fringe + 9.0 && noise(fa / 1.6 + (rf * 0.4).sin(), 7.0, s + 101) > 0.86 {
                    tone += 1.4;
                }
                if rnd(along, y, s + 102) > 0.965 {
                    tone += 1.3;
                }
                rgb(&ramp, tone + light)
            }
        }
    }

    /// Parete di roccia a blocchi, con spigoli in luce e crepe.
    fn cliff(&self, a: f32, y: f32, light: f32, s: u32, _at: f32) -> [u8; 4] {
        let warp = noise(a / 8.0, y / 8.0, s + 110) * 3.0;
        let (id, _, edge, dx, dy) = cells((a + warp) / 8.5, (y + warp * 0.6) / 6.0, s + 111);
        let mut tone = 3.0 + ((id >> 5) % 5) as f32 * 0.3;
        tone += dy * 2.0 - dx * 1.2;
        tone += (noise(a / 2.0, y / 1.4, s + 112) - 0.5) * 1.3;
        if edge < 0.13 {
            tone = 0.9;
        } else if edge < 0.24 && dy > 0.1 {
            tone += 0.9;
        }
        let m = noise(a / 10.0, y / 13.0, s + 113);
        if matches!(self.biome, Biome::Meadow | Biome::Marsh) && m > 0.72 {
            return rgb(&grass(self.biome), tone - 0.9 + light);
        }
        rgb(&stone(self.biome), tone + light)
    }

    /// Cascata d'acqua o di lava; il disegno scorre e si richiude in quattro fotogrammi.
    #[allow(clippy::too_many_arguments)]
    fn fall(
        &self,
        t: Terrain,
        along: i32,
        r: i32,
        y: i32,
        len: i32,
        skirt: i32,
        frame: i32,
        light: f32,
        s: u32,
    ) -> [u8; 4] {
        let ramp = if t == Terrain::Lava {
            LAVA
        } else {
            water(self.biome)
        };
        let lava = t == Terrain::Lava;
        // Periodo di 16 pixel: 4 per fotogramma.
        let fy = (y + frame * 4) as f32;
        let streak = noise_p(along as f32 / 1.7, fy / 4.0, 4, s + 120) * 0.6
            + noise_p(along as f32 / 3.4, fy / 8.0, 2, s + 121) * 0.4;
        let mut tone = if lava { 2.6 } else { 2.5 } + (streak - 0.5) * 5.0 + light * 0.7;
        if r < 2 {
            tone += 1.8;
        }
        if skirt > 0 {
            // Al bordo della mappa il getto si sfrangia nel vuoto.
            let left = len - r;
            let cut = noise_p(along as f32 / 2.1, fy / 8.0, 2, s + 122) * 22.0;
            if (left as f32) < cut
                || (left < 14 && (along + r + frame) % 2 == 0 && (left as f32) < cut + 6.0)
            {
                return CLEAR;
            }
        } else if len - r <= 3 && rnd(along / 2, frame + r, s + 123) > 0.35 {
            tone = if lava { 5.0 } else { 6.0 };
        }
        rgb(&ramp, tone)
    }
}

fn mix(a: [u8; 4], b: [u8; 4], k: f32) -> [u8; 4] {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * k).round() as u8;
    [m(a[0], b[0]), m(a[1], b[1]), m(a[2], b[2]), 255]
}

struct Quad {
    /// Angoli nel mondo, in senso orario dall'alto a sinistra del disegno.
    at: [[f32; 3]; 4],
    /// Angoli nel disegno, in pixel.
    uv: [[f32; 2]; 4],
}

/// Dipinge la mappa dalla rotazione `q`. `level` è l'altezza di un livello nel mondo.
pub fn paint(
    w: i32,
    h: i32,
    cells: &[Cell],
    biome: Biome,
    q: i32,
    salt: u32,
    level: f32,
) -> Painted {
    let view = View {
        w,
        h,
        q: q.rem_euclid(4),
        cells,
        biome,
        salt,
    };
    let (du, dv) = view.dims();
    let unit = level / LV as f32;
    let mut shelves = [
        Shelf {
            width: PAGE * 2,
            x: 0,
            y: 0,
            row: 0,
        },
        Shelf {
            width: PAGE,
            x: 0,
            y: 0,
            row: 0,
        },
    ];
    // Prima si dispongono i pezzi, poi si dipingono: l'altezza dell'atlante si sa solo alla fine.
    enum Piece {
        Top(i32, i32),
        Side(i32, i32, bool, i32, i32),
    }
    let mut pieces: Vec<(usize, i32, i32, Piece)> = Vec::new();
    let mut quads: [Vec<Quad>; 2] = [Vec::new(), Vec::new()];
    let world = |u: i32, v: i32, y: i32| {
        let (x, z) = view.world(u as f32, v as f32);
        [x, y as f32 * unit, z]
    };
    for pass in 0..2 {
        for iv in 0..dv {
            for iu in 0..du {
                let own = view.cell(iu, iv).expect("casella");
                let k = usize::from(liquid(own.terrain));
                let top = top_px(own);
                if pass == 0 {
                    let (ax, ay) = shelves[k].put(TW, TH);
                    let (fx, fy) = (ax as f32, ay as f32);
                    quads[k].push(Quad {
                        at: [
                            world(iu, iv, top),
                            world(iu + 1, iv, top),
                            world(iu + 1, iv + 1, top),
                            world(iu, iv + 1, top),
                        ],
                        uv: [
                            [fx + 16.0, fy],
                            [fx + 32.0, fy + 8.0],
                            [fx + 16.0, fy + 16.0],
                            [fx, fy + 8.0],
                        ],
                    });
                    pieces.push((k, ax, ay, Piece::Top(iu, iv)));
                    continue;
                }
                for left in [true, false] {
                    let near = if left {
                        view.cell(iu, iv + 1)
                    } else {
                        view.cell(iu + 1, iv)
                    };
                    let skirt = if near.is_none() { 26 } else { 0 };
                    let bottom = near.map_or(-skirt, top_px);
                    let len = top - bottom;
                    if len <= 0 {
                        continue;
                    }
                    let (ax, ay) = shelves[k].put(16, len);
                    let (fx, fy, fl) = (ax as f32, ay as f32, len as f32);
                    let (a, b) = if left {
                        ((iu, iv + 1), (iu + 1, iv + 1))
                    } else {
                        ((iu + 1, iv + 1), (iu + 1, iv))
                    };
                    quads[k].push(Quad {
                        at: [
                            world(a.0, a.1, top),
                            world(b.0, b.1, top),
                            world(b.0, b.1, bottom),
                            world(a.0, a.1, bottom),
                        ],
                        uv: [
                            [fx, fy],
                            [fx + 16.0, fy],
                            [fx + 16.0, fy + fl],
                            [fx, fy + fl],
                        ],
                    });
                    pieces.push((k, ax, ay, Piece::Side(iu, iv, left, len, skirt)));
                }
            }
        }
    }
    let size = (PAGE * 2, (shelves[0].y + shelves[0].row).max(1));
    let anim = (PAGE * FRAMES, (shelves[1].y + shelves[1].row).max(1));
    let mut out = Painted {
        size,
        pixels: vec![0; (size.0 * size.1 * 4) as usize],
        anim_size: anim,
        anim_pixels: vec![0; (anim.0 * anim.1 * 4) as usize],
        ..Painted::default()
    };
    for (k, ax, ay, piece) in &pieces {
        for frame in 0..if *k == 1 { FRAMES } else { 1 } {
            let (pw, ph) = match piece {
                Piece::Top(..) => (TW, TH),
                Piece::Side(_, _, _, len, _) => (16, *len),
            };
            for py in 0..ph {
                for px in 0..pw {
                    let c = match *piece {
                        Piece::Top(iu, iv) if *k == 1 => view.liquid_pixel(iu, iv, px, py, frame),
                        Piece::Top(iu, iv) => view.top_pixel(iu, iv, px, py),
                        Piece::Side(iu, iv, left, len, skirt) => {
                            view.side_pixel(iu, iv, left, px, py, len, skirt, frame)
                        }
                    };
                    let (buf, bw) = if *k == 1 {
                        (&mut out.anim_pixels, anim.0)
                    } else {
                        (&mut out.pixels, size.0)
                    };
                    let i = (((ay + py) * bw + ax + px + frame * PAGE) * 4) as usize;
                    buf[i..i + 4].copy_from_slice(&c);
                }
            }
        }
    }
    for (k, list) in quads.iter().enumerate() {
        let (tw, th) = if k == 1 { anim } else { size };
        let (verts, uvs) = if k == 1 {
            (&mut out.anim_verts, &mut out.anim_uvs)
        } else {
            (&mut out.verts, &mut out.uvs)
        };
        for quad in list {
            for i in [0, 1, 2, 0, 2, 3] {
                verts.push(quad.at[i]);
                uvs.push([quad.uv[i][0] / tw as f32, quad.uv[i][1] / th as f32]);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<Cell> {
        let kinds = [
            Terrain::Grass,
            Terrain::Stone,
            Terrain::Sand,
            Terrain::Water,
            Terrain::Lava,
            Terrain::Thicket,
        ];
        (0..5 * 7)
            .map(|i| Cell {
                height: (i * 7) % 5,
                terrain: kinds[(i % 6) as usize],
            })
            .collect()
    }

    #[test]
    fn every_view_covers_the_same_map() {
        for q in 0..4 {
            let p = paint(5, 7, &sample(), Biome::Meadow, q, 9, 0.5);
            assert_eq!(p.verts.len(), p.uvs.len());
            assert_eq!(p.pixels.len() as i32, p.size.0 * p.size.1 * 4);
            // Le sommità ci sono tutte e stanno dentro la mappa.
            let tops = (p.verts.len() + p.anim_verts.len()) / 6;
            assert!(tops >= 35, "vista {q}: {tops} riquadri");
            for v in p.verts.iter().chain(&p.anim_verts) {
                assert!(
                    (0.0..=5.0).contains(&v[0]) && (0.0..=7.0).contains(&v[2]),
                    "{v:?}"
                );
            }
            for t in p.uvs.iter().chain(&p.anim_uvs) {
                assert!(
                    (0.0..=1.0).contains(&t[0]) && (0.0..=1.0).contains(&t[1]),
                    "{t:?}"
                );
            }
        }
    }

    #[test]
    fn painting_is_repeatable() {
        let a = paint(5, 7, &sample(), Biome::Marsh, 1, 3, 0.5);
        let b = paint(5, 7, &sample(), Biome::Marsh, 1, 3, 0.5);
        assert!(a.pixels == b.pixels && a.anim_pixels == b.anim_pixels);
    }
}
