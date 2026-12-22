//! Effetti in pixel art, calcolati pixel per pixel: incantesimi, colpi,
//! proiettili, aure, clima.
//!
//! Tutto avviene su una tela alla risoluzione del gioco, a 30 passi al secondo.
//! I volumi (fiamme, fumo, acqua) nascono da tante gocce sommate in un campo di
//! intensità e poi divise in fasce di colore con un retino ordinato: è il modo
//! con cui si dipingono a mano, e resta nitido con 256 colori. Scintille,
//! cristalli, fulmini e cerchi magici sono disegnati a pixel interi.
//!
//! La tela è in alfa premoltiplicato: colore con alfa 0 = luce che si somma.
//! Il modulo non dipende da Godot (`examples/fx_foglio.rs` lo disegna da solo).

pub const FPS: f32 = 30.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct P2 {
    pub x: f32,
    pub y: f32,
}

pub fn p2(x: f32, y: f32) -> P2 {
    P2 { x, y }
}

impl P2 {
    fn add(self, x: f32, y: f32) -> P2 {
        p2(self.x + x, self.y + y)
    }

    pub fn off(self, x: f32, y: f32) -> P2 {
        self.add(x, y)
    }

    fn lerp(self, o: P2, k: f32) -> P2 {
        p2(self.x + (o.x - self.x) * k, self.y + (o.y - self.y) * k)
    }

    fn dist(self, o: P2) -> f32 {
        ((self.x - o.x).powi(2) + (self.y - o.y).powi(2)).sqrt()
    }
}

type Rgb = [u8; 3];

/// Tinte degli effetti: ognuna è una scala di sette colori, dallo scuro al chiaro.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Hue {
    Fire,
    Ice,
    Thunder,
    Holy,
    Water,
    Earth,
    Wind,
    Dark,
    Arcane,
    Life,
    Poison,
    Blood,
    Steel,
    Gold,
    Smoke,
    Time,
    Dust,
}

impl Hue {
    pub const ALL: [Hue; 17] = [
        Hue::Fire,
        Hue::Ice,
        Hue::Thunder,
        Hue::Holy,
        Hue::Water,
        Hue::Earth,
        Hue::Wind,
        Hue::Dark,
        Hue::Arcane,
        Hue::Life,
        Hue::Poison,
        Hue::Blood,
        Hue::Steel,
        Hue::Gold,
        Hue::Smoke,
        Hue::Time,
        Hue::Dust,
    ];

    pub fn from_key(k: &str) -> Hue {
        match k {
            "fire" => Hue::Fire,
            "ice" => Hue::Ice,
            "thunder" => Hue::Thunder,
            "holy" => Hue::Holy,
            "water" => Hue::Water,
            "earth" => Hue::Earth,
            "wind" => Hue::Wind,
            "dark" => Hue::Dark,
            "life" | "heal" => Hue::Life,
            "poison" => Hue::Poison,
            "blood" => Hue::Blood,
            "steel" => Hue::Steel,
            "gold" => Hue::Gold,
            "smoke" => Hue::Smoke,
            "time" => Hue::Time,
            "dust" => Hue::Dust,
            _ => Hue::Arcane,
        }
    }

    fn ramp(self) -> &'static [Rgb; 7] {
        const fn h(v: u32) -> Rgb {
            [(v >> 16) as u8, (v >> 8) as u8, v as u8]
        }
        macro_rules! ramp {
            ($($v:literal),*) => {{ static R: [Rgb; 7] = [$(h($v)),*]; &R }};
        }
        match self {
            Hue::Fire => ramp!(
                0x3a0a12, 0x86161a, 0xd23a1c, 0xf47a1e, 0xffb832, 0xffe88a, 0xfffbe6
            ),
            Hue::Ice => ramp!(
                0x14285a, 0x235a9c, 0x3f93cf, 0x74c6ea, 0xaee6f7, 0xdcf7ff, 0xffffff
            ),
            Hue::Thunder => ramp!(
                0x231a5e, 0x3f3aa8, 0x5a78e0, 0x8ab8ff, 0xf4e25a, 0xfff6b4, 0xffffff
            ),
            Hue::Holy => ramp!(
                0x6a4418, 0xa8762a, 0xe0b04a, 0xf8dc80, 0xfff2b8, 0xfffbe2, 0xffffff
            ),
            Hue::Water => ramp!(
                0x0c1f4e, 0x14408a, 0x1f6cc0, 0x3a9ce0, 0x74c8f0, 0xb8e8fa, 0xf4fdff
            ),
            Hue::Earth => ramp!(
                0x261812, 0x4a2e1e, 0x744a2c, 0x9c6c3e, 0xc09458, 0xdcbc80, 0xf4e2b4
            ),
            Hue::Wind => ramp!(
                0x1a4a44, 0x2c7a68, 0x4ab08a, 0x82d8a8, 0xb8f0c8, 0xe0fce4, 0xffffff
            ),
            Hue::Dark => ramp!(
                0x0a0614, 0x22103c, 0x46206e, 0x7434a8, 0xa85cd8, 0xd89cf4, 0xf8dcff
            ),
            Hue::Arcane => ramp!(
                0x2a1050, 0x5a2494, 0x9640c8, 0xd868e0, 0xf4a0e8, 0xfcd4f4, 0xffffff
            ),
            Hue::Life => ramp!(
                0x0e3a20, 0x1c6e34, 0x38a84a, 0x78d85c, 0xb8f084, 0xe8fcb4, 0xffffec
            ),
            Hue::Poison => ramp!(
                0x1c2810, 0x34501a, 0x5a8420, 0x8ab82c, 0xbce048, 0xe0f888, 0xf8ffd0
            ),
            Hue::Blood => ramp!(
                0x28060e, 0x5c0c1a, 0x9c1828, 0xd43038, 0xf46a5c, 0xfcae98, 0xffe8dc
            ),
            Hue::Steel => ramp!(
                0x2a2e40, 0x4c5470, 0x7c88a4, 0xaab6cc, 0xd0dcea, 0xeef4fc, 0xffffff
            ),
            Hue::Gold => ramp!(
                0x4a2a0c, 0x8a5414, 0xc88820, 0xf0b830, 0xfcdc60, 0xfff2a8, 0xffffff
            ),
            Hue::Smoke => ramp!(
                0x1c1a24, 0x34323e, 0x504e5a, 0x74727c, 0x9c9a9e, 0xc4c2c0, 0xe8e6e0
            ),
            Hue::Time => ramp!(
                0x2c2048, 0x54407c, 0x8c6c9c, 0xc89c84, 0xecc878, 0xfcecac, 0xffffff
            ),
            Hue::Dust => ramp!(
                0x4a3c30, 0x6c5a44, 0x907a5c, 0xb09a78, 0xccb898, 0xe4d6bc, 0xf6eede
            ),
        }
    }

    /// Materia (fumo, polvere, acqua) invece che luce.
    fn is_matter(self) -> bool {
        matches!(
            self,
            Hue::Smoke | Hue::Dust | Hue::Water | Hue::Earth | Hue::Poison
        )
    }

    fn col(self, i: usize) -> Rgb {
        self.ramp()[i.min(6)]
    }
}

/// Generatore casuale minimo: gli effetti non toccano quello delle regole.
#[derive(Clone)]
pub struct Rand(u32);

impl Rand {
    pub fn new(seed: u32) -> Rand {
        Rand(seed.wrapping_mul(2_654_435_761) | 1)
    }

    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    fn unit(&mut self) -> f32 {
        (self.next() >> 8) as f32 / (1u32 << 24) as f32
    }

    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.unit()
    }

    fn below(&mut self, n: u32) -> u32 {
        self.next() % n.max(1)
    }

    fn chance(&mut self, k: f32) -> bool {
        self.unit() < k
    }
}

const BAYER: [[f32; 4]; 4] = [
    [0.0, 8.0, 2.0, 10.0],
    [12.0, 4.0, 14.0, 6.0],
    [3.0, 11.0, 1.0, 9.0],
    [15.0, 7.0, 13.0, 5.0],
];

fn bayer(x: i32, y: i32) -> f32 {
    (BAYER[(y & 3) as usize][(x & 3) as usize] + 0.5) / 16.0
}

/// Rumore liscio in [0, 1].
fn noise(x: f32, y: f32, z: f32) -> f32 {
    fn h(x: i32, y: i32, z: i32) -> f32 {
        let mut n = x
            .wrapping_mul(374_761_393)
            .wrapping_add(y.wrapping_mul(668_265_263))
            .wrapping_add(z.wrapping_mul(1_440_662_683)) as u32;
        n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
        (n ^ (n >> 16)) as f32 / u32::MAX as f32
    }
    let (xi, yi, zi) = (x.floor(), y.floor(), z.floor());
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (fx, fy, fz) = (s(x - xi), s(y - yi), s(z - zi));
    let (xi, yi, zi) = (xi as i32, yi as i32, zi as i32);
    let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let plane = |z| {
        l(
            l(h(xi, yi, z), h(xi + 1, yi, z), fx),
            l(h(xi, yi + 1, z), h(xi + 1, yi + 1, z), fx),
            fy,
        )
    };
    l(plane(zi), plane(zi + 1), fz)
}

#[derive(Clone, Copy)]
struct Area {
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
}

const EMPTY: Area = Area {
    x0: i32::MAX,
    y0: i32::MAX,
    x1: i32::MIN,
    y1: i32::MIN,
};

impl Area {
    fn grow(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        self.x0 = self.x0.min(x0);
        self.y0 = self.y0.min(y0);
        self.x1 = self.x1.max(x1);
        self.y1 = self.y1.max(y1);
    }
}

pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u8>,
}

impl Canvas {
    fn new(w: i32, h: i32) -> Canvas {
        Canvas {
            w,
            h,
            px: vec![0; (w * h * 4) as usize],
        }
    }

    fn at(&self, x: i32, y: i32) -> Option<usize> {
        (x >= 0 && y >= 0 && x < self.w && y < self.h).then(|| ((y * self.w + x) * 4) as usize)
    }

    /// Pixel pieno.
    fn put(&mut self, x: i32, y: i32, c: Rgb) {
        if let Some(i) = self.at(x, y) {
            self.px[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
    }

    /// Pixel semitrasparente sopra quel che c'è.
    fn mix(&mut self, x: i32, y: i32, c: Rgb, a: f32) {
        if let Some(i) = self.at(x, y) {
            let a = a.clamp(0.0, 1.0);
            for (k, v) in [c[0], c[1], c[2], 255].into_iter().enumerate() {
                self.px[i + k] = (self.px[i + k] as f32 * (1.0 - a) + v as f32 * a) as u8;
            }
        }
    }

    /// Luce che si somma alla scena.
    fn glow(&mut self, x: i32, y: i32, c: Rgb, k: f32) {
        if let Some(i) = self.at(x, y) {
            for (j, v) in c.into_iter().enumerate() {
                self.px[i + j] = self.px[i + j].saturating_add((v as f32 * k) as u8);
            }
        }
    }

    /// Alone tondo (`ry` lo schiaccia) a fasce retinate.
    fn halo(&mut self, c: P2, r: f32, ry: f32, col: Rgb, k: f32) {
        if r < 1.0 || k <= 0.0 {
            return;
        }
        let rr = r * ry;
        for y in (c.y - rr) as i32..=(c.y + rr) as i32 {
            for x in (c.x - r) as i32..=(c.x + r) as i32 {
                let d = (((x as f32 - c.x) / r).powi(2) + ((y as f32 - c.y) / rr).powi(2)).sqrt();
                if d < 1.0 {
                    let v = (1.0 - d) * 4.0 + bayer(x, y) - 0.5;
                    let step = v.floor().max(0.0) / 4.0;
                    if step > 0.0 {
                        self.glow(x, y, col, step * k);
                    }
                }
            }
        }
    }

    fn line(&mut self, a: P2, b: P2, mut f: impl FnMut(&mut Canvas, i32, i32, f32)) {
        let n = ((b.x - a.x).abs().max((b.y - a.y).abs()).ceil() as i32).clamp(1, 2000);
        for i in 0..=n {
            let k = i as f32 / n as f32;
            let p = a.lerp(b, k);
            f(self, p.x.round() as i32, p.y.round() as i32, k);
        }
    }

    /// Anello ellittico spesso `w`; `f(angolo)` dice quanto se ne vede.
    fn ring(&mut self, c: P2, r: f32, ry: f32, w: f32, col: Rgb, f: impl Fn(f32) -> f32) {
        if r < 1.0 {
            return;
        }
        let n = (r * 7.0) as i32 + 12;
        let mut last = (i32::MIN, i32::MIN);
        for i in 0..n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            let k = f(a);
            if k <= 0.0 {
                continue;
            }
            let mut t = 0.0;
            while t < w {
                let q = (
                    (c.x + (r - t) * a.cos()).round() as i32,
                    (c.y + (r - t) * ry * a.sin()).round() as i32,
                );
                if q != last && bayer(q.0, q.1) < k {
                    self.put(q.0, q.1, col);
                }
                last = q;
                t += 1.0;
            }
        }
    }

    /// Poligono convesso pieno.
    fn poly(&mut self, v: &[P2], c: Rgb) {
        let (mut y0, mut y1) = (f32::MAX, f32::MIN);
        for p in v {
            y0 = y0.min(p.y);
            y1 = y1.max(p.y);
        }
        for y in y0.floor() as i32..=y1.ceil() as i32 {
            let fy = y as f32 + 0.01;
            let (mut a, mut b) = (f32::MAX, f32::MIN);
            for i in 0..v.len() {
                let (p, q) = (v[i], v[(i + 1) % v.len()]);
                if (p.y <= fy) != (q.y <= fy) {
                    let x = p.x + (fy - p.y) / (q.y - p.y) * (q.x - p.x);
                    a = a.min(x);
                    b = b.max(x);
                }
            }
            if a <= b {
                for x in a.round() as i32..=b.round() as i32 {
                    self.put(x, y, c);
                }
            }
        }
    }

    /// Figura a pixel: `#` contorno, `o` scuro, `*` medio, `+` chiaro.
    fn glyph(&mut self, g: usize, c: P2, h: Hue, k: f32) {
        let rows = GLYPHS[g % GLYPHS.len()];
        let (gw, gh) = (rows[0].len() as i32, rows.len() as i32);
        let (x0, y0) = (c.x.round() as i32 - gw / 2, c.y.round() as i32 - gh / 2);
        for (y, r) in rows.iter().enumerate() {
            for (x, ch) in r.bytes().enumerate() {
                let i = match ch {
                    b'#' => 0,
                    b'o' => 3,
                    b'*' => 4,
                    b'+' => 6,
                    _ => continue,
                };
                let (x, y) = (x0 + x as i32, y0 + y as i32);
                if k >= 1.0 || bayer(x, y) < k {
                    self.put(x, y, h.col(i));
                }
            }
        }
    }
}

/// Figure piccole: nota, croce, teschio, foglia, bolla, fiocco, runa, piuma,
/// cuore, stella, ingranaggio, freccia su, freccia giù, Z, goccia, runa 2, clessidra.
const GLYPHS: [&[&str]; 17] = [
    &[
        "..####.", "..#++#.", "..#*##.", "..#*#..", ".##*#..", "#+**#..", "#**o#..", ".###...",
    ],
    &[
        "..###..", "..#+#..", "###+###", "#+++**#", "###*###", "..#*#..", "..###..",
    ],
    &[
        "..#####..",
        ".#+++**#.",
        "#+++****#",
        "#+##*##*#",
        "#+##*##o#",
        "##**#*o##",
        ".#*****#.",
        ".#+#*#o#.",
        "..#.#.#..",
    ],
    &["...###", ".##*+#", "#*++o#", "#**o#.", "#oo#..", ".##..."],
    &[".###.", "#+.*#", "#...#", "#*.o#", ".###."],
    &[
        "..+.+..", "...+...", "+..*..+", ".+***+.", "+..*..+", "...+...", "..+.+..",
    ],
    &[
        "+...+", "+..+.", "+.+..", "++...", "+.+..", "+..+.", "+...+",
    ],
    &[
        ".....##", "...##+#", "..#++*#", ".#++*#.", ".#+*#..", ".##o#..", "#o#....",
    ],
    &[
        ".##.##.", "#++#**#", "#+****#", "#****o#", ".#**o#.", "..#o#..", "...#...",
    ],
    &[
        "...+...", "...+...", "..+*+..", "++***++", "..+*+..", "...+...", "...+...",
    ],
    &[
        "..#.#..", ".#*#*#.", "#*+*+*#", ".#*#*#.", "#*+*+*#", ".#*#*#.", "..#.#..",
    ],
    &[
        "...#...", "..#+#..", ".#++*#.", "#++*#*#", "#+#.#*#", "##...##",
    ],
    &[
        "##...##", "#+#.#*#", "#++*#*#", ".#+**#.", "..#*#..", "...#...",
    ],
    &["#####", "#+++#", "##+##", "#+###", "#+++#", "#####"],
    &["..#..", ".#+#.", ".#*#.", "#+**#", "#**o#", ".###."],
    &[
        "..+..", ".+.+.", "+...+", ".+.+.", "..+..", ".+.+.", "+...+",
    ],
    &[
        "#######", ".#+*+#.", "..#*#..", "...#...", "..#+#..", ".#***#.", "#######",
    ],
];

pub const G_NOTE: usize = 0;
pub const G_CROSS: usize = 1;
pub const G_SKULL: usize = 2;
pub const G_LEAF: usize = 3;
pub const G_BUBBLE: usize = 4;
pub const G_FLAKE: usize = 5;
pub const G_RUNE: usize = 6;
pub const G_FEATHER: usize = 7;
pub const G_UP: usize = 11;
pub const G_DOWN: usize = 12;
pub const G_ZED: usize = 13;
pub const G_RUNE2: usize = 15;
pub const G_GLASS: usize = 16;

/// Campo di intensità di una tinta: le gocce si sommano, poi si colorano a fasce.
struct Field {
    v: Vec<f32>,
    dirty: Area,
}

impl Field {
    fn splat(&mut self, w: i32, h: i32, c: P2, r: f32, k: f32) {
        let (x0, x1) = (((c.x - r) as i32).max(0), ((c.x + r) as i32 + 1).min(w - 1));
        let (y0, y1) = (((c.y - r) as i32).max(0), ((c.y + r) as i32 + 1).min(h - 1));
        if x0 > x1 || y0 > y1 || r < 0.5 {
            return;
        }
        self.dirty.grow(x0, y0, x1, y1);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let d = ((x as f32 - c.x).powi(2) + (y as f32 - c.y).powi(2)) / (r * r);
                if d < 1.0 {
                    self.v[(y * w + x) as usize] += (1.0 - d).powi(2) * k;
                }
            }
        }
    }

    fn draw(&mut self, cv: &mut Canvas, hue: Hue) {
        let a = self.dirty;
        if a.x0 > a.x1 {
            return;
        }
        let w = cv.w;
        let get = |v: &Vec<f32>, x: i32, y: i32| {
            if x < 0 || y < 0 || x >= cv.w || y >= cv.h {
                0.0
            } else {
                v[(y * w + x) as usize]
            }
        };
        let mut out: Vec<(i32, i32, usize, f32)> = Vec::new();
        for y in a.y0..=a.y1 {
            for x in a.x0..=a.x1 {
                let v = self.v[(y * w + x) as usize];
                let d = bayer(x, y);
                if hue.is_matter() {
                    if v < 0.16 + d * 0.16 {
                        continue;
                    }
                    // Volume: la luce viene dall'alto a sinistra.
                    let slope = get(&self.v, x + 2, y + 2) - get(&self.v, x - 2, y - 2);
                    let soft = matches!(hue, Hue::Smoke | Hue::Dust);
                    let (mid, rough) = if soft { (3.3, 2.2) } else { (2.4, 4.2) };
                    let i = mid + slope * rough + (v.min(1.4) - 0.5) * 0.8 + (d - 0.5) * 0.9;
                    let alpha = match (soft, v > 0.42) {
                        (true, false) => 0.45,
                        (true, true) => 0.75,
                        (false, false) => 0.72,
                        (false, true) => 0.94,
                    };
                    let low = if soft { 1.0 } else { 0.0 };
                    out.push((x, y, i.clamp(low, 6.0) as usize, alpha));
                } else {
                    // Satura piano: anche il cuore di una fiamma grande resta leggibile.
                    let i = 6.7 * v / (v + 0.62) - 0.35 + (d - 0.5) * 0.9;
                    if i < 0.0 || v < 0.07 {
                        continue;
                    }
                    let alpha = if i < 1.0 { 0.7 } else { 1.0 };
                    out.push((x, y, (i as usize).min(6), alpha));
                }
            }
        }
        let ramp = hue.ramp();
        for (x, y, i, alpha) in out {
            if alpha >= 1.0 {
                cv.put(x, y, ramp[i]);
            } else {
                cv.mix(x, y, ramp[i], alpha);
            }
        }
        for y in a.y0..=a.y1 {
            self.v[(y * w + a.x0) as usize..=(y * w + a.x1) as usize].fill(0.0);
        }
        self.dirty = EMPTY;
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// Quadratino che si rimpicciolisce.
    Dot,
    /// Scia lungo la velocità.
    Streak,
    /// Goccia di campo.
    Blob,
    /// Scheggia che ruota, con due facce.
    Shard,
    /// Scintilla a croce.
    Star,
    Glyph(usize),
}

#[derive(Clone, Copy)]
struct Bit {
    p: P2,
    v: P2,
    g: f32,
    drag: f32,
    age: f32,
    life: f32,
    size: f32,
    hue: Hue,
    kind: Kind,
    spin: f32,
    /// Quota del suolo: chi ci cade sopra rimbalza.
    floor: f32,
    /// Verso cui è attirato (risucchio, assorbimento).
    pull: Option<P2>,
}

impl Bit {
    fn new(kind: Kind, hue: Hue, p: P2, v: P2, life: f32, size: f32) -> Bit {
        Bit {
            p,
            v,
            g: 0.0,
            drag: 0.0,
            age: 0.0,
            life,
            size,
            hue,
            kind,
            spin: 0.0,
            floor: f32::MAX,
            pull: None,
        }
    }

    fn g(mut self, g: f32) -> Bit {
        self.g = g;
        self
    }

    fn drag(mut self, d: f32) -> Bit {
        self.drag = d;
        self
    }

    fn floor(mut self, y: f32) -> Bit {
        self.floor = y;
        self
    }

    fn spin(mut self, s: f32) -> Bit {
        self.spin = s;
        self
    }

    fn pull(mut self, p: P2) -> Bit {
        self.pull = Some(p);
        self
    }

    fn wait(mut self, frames: f32) -> Bit {
        self.age = -frames;
        self
    }
}

/// Programma di un effetto: che cosa si disegna sulle caselle colpite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prog {
    /// Cerchio magico sotto chi lancia.
    Circle,
    Burst,
    Crystals,
    Bolts,
    Beam,
    Splash,
    Spikes,
    Tornado,
    Void,
    Nova,
    Heal,
    Buff,
    Debuff,
    Bubbles,
    Drain,
    Slash,
    Pierce,
    Blunt,
    Hit,
    Music,
    Clock,
    Cloud,
    Meteor,
    Quake,
    Blizzard,
    Storm,
    Sword,
    Wave,
    Star,
    Explosion,
    Revive,
    LevelUp,
    Loot,
    Ko,
    Crit,
    Combo,
    Claw,
    Chains,
    Shield,
    Roots,
    Eye,
    Spirit,
}

impl Prog {
    /// Passi dal lancio al colpo e durata totale.
    fn timing(self, tier: u8) -> (i32, i32) {
        let t = tier as i32;
        match self {
            Prog::Circle => (0, 24),
            Prog::Burst => (2, 34 + t * 4),
            Prog::Crystals => (4, 40),
            Prog::Bolts => (2, 24 + t * 6),
            Prog::Beam => (6, 36),
            Prog::Splash => (3, 36),
            Prog::Spikes => (3, 40),
            Prog::Tornado => (10, 40),
            Prog::Void => (13, 40),
            Prog::Nova => (3, 28),
            Prog::Heal | Prog::Buff | Prog::Debuff => (8, 34),
            Prog::Bubbles => (8, 36),
            Prog::Drain => (8, 40),
            Prog::Slash | Prog::Claw => (3, 16),
            Prog::Pierce => (3, 16),
            Prog::Blunt => (2, 20),
            Prog::Hit => (1, 14),
            Prog::Music => (10, 40),
            Prog::Clock => (14, 38),
            Prog::Cloud => (6, 44),
            Prog::Meteor => (15, 62),
            Prog::Quake => (6, 52),
            Prog::Blizzard => (14, 54),
            Prog::Storm => (14, 56),
            Prog::Sword => (12, 46),
            Prog::Wave => (12, 48),
            Prog::Star => (14, 48),
            Prog::Explosion => (2, 40),
            Prog::Revive => (14, 50),
            Prog::LevelUp => (0, 44),
            Prog::Loot => (0, 30),
            Prog::Ko => (0, 34),
            Prog::Crit => (0, 12),
            Prog::Combo => (0, 26),
            Prog::Chains => (8, 34),
            Prog::Shield => (6, 34),
            Prog::Roots => (6, 38),
            Prog::Eye => (12, 40),
            Prog::Spirit => (18, 62),
        }
    }
}

/// Proiettile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Missile {
    None,
    Arrow,
    Orb,
    Lance,
    Flask,
    Blade,
    Boulder,
    Note,
}

struct Shot {
    prog: Prog,
    hue: Hue,
    tier: u8,
    /// Passi dall'inizio (negativi: deve ancora partire).
    age: i32,
    life: i32,
    at: Vec<P2>,
    from: P2,
    /// Colpi ripetuti (tagli).
    n: i32,
    rng: Rand,
    seed: u32,
}

struct Fly {
    kind: Missile,
    hue: Hue,
    age: i32,
    dur: i32,
    a: P2,
    b: P2,
    arc: f32,
}

/// Effetto continuo su un punto (status, bottino a terra).
#[derive(Clone, Copy, PartialEq)]
pub struct Aura {
    pub kind: u8,
    pub hue: Hue,
    pub p: P2,
}

/// Clima di tutta la scena (il presagio della battaglia).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weather {
    None,
    Rain,
    Fog,
    Snow,
    Embers,
    Leaves,
    Wind,
    RedMoon,
    Witch,
    Gold,
    Light,
    Sparks,
    Rage,
}

impl Weather {
    pub fn from_omen(k: &str) -> Weather {
        match k {
            "fog" => Weather::Fog,
            "wildfire" => Weather::Embers,
            "rain" => Weather::Rain,
            "red_moon" => Weather::RedMoon,
            "gale" => Weather::Wind,
            "sanctity" => Weather::Light,
            "deep_frost" => Weather::Snow,
            "witch_hour" => Weather::Witch,
            "fortune" => Weather::Gold,
            "hot_blood" => Weather::Rage,
            "overgrowth" => Weather::Leaves,
            "static" => Weather::Sparks,
            _ => Weather::None,
        }
    }
}

#[derive(Clone, Copy)]
struct Flake {
    p: P2,
    v: P2,
    phase: f32,
}

pub struct Stage {
    pub cv: Canvas,
    fields: Vec<Option<Field>>,
    bits: Vec<Bit>,
    shots: Vec<Shot>,
    flies: Vec<Fly>,
    pub auras: Vec<Aura>,
    pub weather: Weather,
    flakes: Vec<Flake>,
    rng: Rand,
    tick: i32,
    /// Scossa dello schermo (pixel), velo scuro e lampo.
    pub shake: f32,
    dim: f32,
    dim_goal: f32,
    dim_frames: i32,
    flash: f32,
    flash_col: Rgb,
    /// Banchi di nebbia a blocchi 4x4, ricalcolati ogni tanto.
    fog: Vec<f32>,
    /// L'ultima immagine era vuota: non serve ridisegnare.
    blank: bool,
}

/// Mezzo corpo di un'unità: gli effetti colpiscono lì, non ai piedi.
const BODY: f32 = 15.0;

impl Stage {
    pub fn new(w: i32, h: i32) -> Stage {
        Stage {
            cv: Canvas::new(w, h),
            fields: (0..Hue::ALL.len()).map(|_| None).collect(),
            bits: Vec::new(),
            shots: Vec::new(),
            flies: Vec::new(),
            auras: Vec::new(),
            weather: Weather::None,
            flakes: Vec::new(),
            rng: Rand::new(7),
            tick: 0,
            shake: 0.0,
            dim: 0.0,
            dim_goal: 0.0,
            dim_frames: 0,
            flash: 0.0,
            flash_col: [255; 3],
            fog: Vec::new(),
            blank: true,
        }
    }

    pub fn resize(&mut self, w: i32, h: i32) {
        if (w, h) != (self.cv.w, self.cv.h) && w > 0 && h > 0 {
            self.cv = Canvas::new(w, h);
            self.fields = (0..Hue::ALL.len()).map(|_| None).collect();
            self.flakes.clear();
            self.fog.clear();
        }
    }

    pub fn is_busy(&self) -> bool {
        !self.shots.is_empty() || !self.flies.is_empty()
    }

    /// Sposta tutto quello che è in corso (la telecamera si è mossa).
    pub fn shift(&mut self, dx: f32, dy: f32) {
        for b in &mut self.bits {
            b.p = b.p.add(dx, dy);
            b.floor += dy;
            b.pull = b.pull.map(|p| p.add(dx, dy));
        }
        for s in &mut self.shots {
            s.from = s.from.add(dx, dy);
            for p in &mut s.at {
                *p = p.add(dx, dy);
            }
        }
        for f in &mut self.flies {
            f.a = f.a.add(dx, dy);
            f.b = f.b.add(dx, dy);
        }
    }

    /// Avvia un effetto fra `delay` secondi sulle caselle `at` (la prima è il
    /// centro). Restituisce i secondi fino al colpo.
    #[allow(clippy::too_many_arguments)]
    pub fn play(
        &mut self,
        prog: Prog,
        hue: Hue,
        tier: u8,
        at: Vec<P2>,
        from: P2,
        n: i32,
        delay: f32,
    ) -> f32 {
        if at.is_empty() {
            return delay;
        }
        let (hit, mut life) = prog.timing(tier);
        // Le aree si propagano dal centro: le caselle lontane partono dopo.
        life += (at.len() as i32).min(14) + (n - 1).max(0) * 5;
        let seed = self.rng.next();
        self.shots.push(Shot {
            prog,
            hue,
            tier,
            age: -((delay * FPS) as i32),
            life,
            at,
            from,
            n: n.max(1),
            rng: Rand::new(seed),
            seed,
        });
        delay + hit as f32 / FPS
    }

    /// Lancia un proiettile; restituisce i secondi del volo.
    pub fn throw(&mut self, kind: Missile, hue: Hue, a: P2, b: P2, delay: f32) -> f32 {
        if kind == Missile::None {
            return 0.0;
        }
        let d = a.dist(b);
        let (speed, arc) = match kind {
            Missile::Arrow => (15.0, 0.07),
            Missile::Lance | Missile::Blade => (13.0, 0.0),
            Missile::Flask | Missile::Boulder => (8.0, 0.42),
            _ => (9.5, 0.12),
        };
        let dur = ((d / speed) as i32).clamp(5, 22);
        self.flies.push(Fly {
            kind,
            hue,
            age: -((delay * FPS) as i32),
            dur,
            a,
            b,
            arc: d * arc,
        });
        dur as f32 / FPS
    }

    fn bit(&mut self, b: Bit) {
        if self.bits.len() < 6000 {
            self.bits.push(b);
        }
    }

    fn splat(&mut self, h: Hue, p: P2, r: f32, k: f32) {
        let (w, hh) = (self.cv.w, self.cv.h);
        let f = self.fields[h as usize].get_or_insert_with(|| Field {
            v: vec![0.0; (w * hh) as usize],
            dirty: EMPTY,
        });
        f.splat(w, hh, p, r, k);
    }

    fn shock(&mut self, k: f32) {
        self.shake = self.shake.max(k);
    }

    fn blink(&mut self, c: Rgb, k: f32) {
        if k > self.flash {
            self.flash = k;
            self.flash_col = c;
        }
    }

    fn darken(&mut self, k: f32, frames: i32) {
        self.dim_goal = self.dim_goal.max(k);
        self.dim_frames = self.dim_frames.max(frames);
    }

    /// Un passo di simulazione e disegno. Falso se non c'è niente da mostrare
    /// (e l'immagine non è cambiata).
    pub fn step(&mut self) -> bool {
        self.tick += 1;
        let idle = self.shots.is_empty()
            && self.flies.is_empty()
            && self.bits.is_empty()
            && self.auras.is_empty()
            && self.weather == Weather::None
            && self.dim < 0.01
            && self.flash < 0.01;
        if idle {
            self.shake = 0.0;
            if self.blank {
                return false;
            }
            self.cv.px.fill(0);
            self.blank = true;
            return true;
        }
        self.blank = false;
        self.dim_frames -= 1;
        if self.dim_frames <= 0 {
            self.dim_goal = 0.0;
        }
        self.dim += (self.dim_goal - self.dim).clamp(-0.05, 0.08);
        self.shake *= 0.82;
        if self.shake < 0.4 {
            self.shake = 0.0;
        }
        self.background();
        self.auras();
        let mut shots = std::mem::take(&mut self.shots);
        for s in &mut shots {
            if s.age >= 0 {
                self.run(s);
            }
            s.age += 1;
        }
        shots.retain(|s| s.age < s.life);
        shots.append(&mut self.shots);
        self.shots = shots;
        let mut flies = std::mem::take(&mut self.flies);
        for f in &mut flies {
            if f.age >= 0 {
                self.fly(f);
            }
            f.age += 1;
        }
        flies.retain(|f| f.age <= f.dur);
        self.flies = flies;
        self.bits_step();
        // La materia sta dietro alla luce.
        for pass in [true, false] {
            for h in Hue::ALL {
                if h.is_matter() == pass
                    && let Some(mut f) = self.fields[h as usize].take()
                {
                    f.draw(&mut self.cv, h);
                    self.fields[h as usize] = Some(f);
                }
            }
        }
        self.bits_draw();
        self.sky();
        if self.flash > 0.01 {
            let (c, k) = (self.flash_col, self.flash);
            for p in self.cv.px.as_chunks_mut::<4>().0 {
                for j in 0..3 {
                    p[j] = p[j].saturating_add((c[j] as f32 * k) as u8);
                }
            }
            self.flash = if self.flash > 0.12 {
                self.flash * 0.55
            } else {
                0.0
            };
        }
        true
    }

    /// Velo sotto agli effetti: buio delle grandi magie, tinta del presagio, nebbia.
    fn background(&mut self) {
        let (tint, k): (Rgb, f32) = match self.weather {
            Weather::RedMoon => ([110, 10, 24], 0.2),
            Weather::Witch => ([60, 16, 110], 0.18),
            Weather::Rain => ([14, 24, 56], 0.22),
            Weather::Fog => ([150, 158, 172], 0.1),
            Weather::Snow => ([120, 160, 210], 0.1),
            Weather::Rage => ([120, 30, 10], 0.1),
            Weather::Embers => ([110, 40, 8], 0.1),
            Weather::Gold => ([120, 84, 10], 0.07),
            Weather::Light => ([150, 130, 60], 0.08),
            Weather::Sparks => ([40, 40, 100], 0.14),
            _ => ([0; 3], 0.0),
        };
        let k2 = self.dim;
        // Il buio tende al blu della notte: un nero puro, passato dalla palette,
        // arrossa le pietre.
        let night = [6.0, 10.0, 40.0];
        let v = [
            (tint[0] as f32 * k * (1.0 - k2) + night[0] * k2) as u8,
            (tint[1] as f32 * k * (1.0 - k2) + night[1] * k2) as u8,
            (tint[2] as f32 * k * (1.0 - k2) + night[2] * k2) as u8,
            (((k + k2 - k * k2) * 255.0) as i32).clamp(0, 255) as u8,
        ];
        for p in self.cv.px.as_chunks_mut::<4>().0 {
            p.copy_from_slice(&v);
        }
        if self.weather == Weather::Fog {
            let t = self.tick as f32;
            let cols = (self.cv.w + 3) / 4;
            let rows = (self.cv.h + 3) / 4;
            if self.fog.is_empty() {
                self.fog = vec![0.0; (cols * rows) as usize];
            }
            // Un sesto delle righe a passo: i banchi si muovono piano.
            for row in 0..rows {
                if (row + self.tick) % 6 != 0 && self.tick > 6 {
                    continue;
                }
                for col in 0..cols {
                    let (fx, fy) = (col as f32 * 4.0, row as f32 * 4.0);
                    self.fog[(row * cols + col) as usize] =
                        noise(fx / 110.0 + t * 0.008, fy / 42.0, t * 0.006) * 0.65
                            + noise(fx / 44.0 - t * 0.012, fy / 20.0, t * 0.01) * 0.35;
                }
            }
            for y in (0..self.cv.h).step_by(4) {
                for x in (0..self.cv.w).step_by(4) {
                    let n = self.fog[(y / 4 * cols + x / 4) as usize];
                    let n = (n - 0.46) * 5.0 - 0.5;
                    if n < -1.0 {
                        continue;
                    }
                    for dy in 0..4 {
                        for dx in 0..4 {
                            let a = (n + bayer(x + dx, y + dy)).floor();
                            if a > 0.0 {
                                self.cv
                                    .mix(x + dx, y + dy, [196, 204, 214], 0.11 * a.min(3.0));
                            }
                        }
                    }
                }
            }
        }
    }

    /// Precipitazioni e particelle dell'aria, sopra a tutto.
    fn sky(&mut self) {
        let (n, kind) = match self.weather {
            Weather::None | Weather::Fog => return,
            Weather::Rain => (150, 0),
            Weather::Snow => (90, 1),
            Weather::Embers | Weather::Rage => (46, 2),
            Weather::Leaves => (26, 3),
            Weather::Wind => (40, 4),
            Weather::RedMoon | Weather::Witch => (34, 5),
            Weather::Gold | Weather::Light => (42, 6),
            Weather::Sparks => (24, 7),
        };
        let (w, h) = (self.cv.w as f32, self.cv.h as f32);
        while self.flakes.len() < n {
            let p = p2(self.rng.range(0.0, w), self.rng.range(0.0, h));
            let v = match kind {
                0 => p2(-3.2, self.rng.range(13.0, 17.0)),
                1 => p2(self.rng.range(-0.9, -0.2), self.rng.range(0.9, 2.2)),
                2 => p2(self.rng.range(-0.3, 0.9), self.rng.range(-2.2, -0.8)),
                3 => p2(self.rng.range(-1.8, -0.8), self.rng.range(0.5, 1.2)),
                4 => p2(self.rng.range(9.0, 15.0), self.rng.range(-0.5, 0.7)),
                _ => p2(self.rng.range(-0.3, 0.3), self.rng.range(-0.7, -0.2)),
            };
            let phase = self.rng.range(0.0, std::f32::consts::TAU);
            self.flakes.push(Flake { p, v, phase });
        }
        self.flakes.truncate(n);
        let hue = match self.weather {
            Weather::Rain => Hue::Water,
            Weather::Snow => Hue::Ice,
            Weather::Embers => Hue::Fire,
            Weather::Rage | Weather::RedMoon => Hue::Blood,
            Weather::Leaves => Hue::Life,
            Weather::Wind => Hue::Wind,
            Weather::Witch => Hue::Dark,
            Weather::Sparks => Hue::Thunder,
            _ => Hue::Gold,
        };
        let t = self.tick as f32;
        for f in &mut self.flakes {
            f.p = f.p.add(
                f.v.x + (t * 0.06 + f.phase).sin() * if kind == 0 { 0.0 } else { 0.5 },
                f.v.y,
            );
            f.p.x = f.p.x.rem_euclid(w);
            f.p.y = f.p.y.rem_euclid(h);
            let (x, y) = (f.p.x as i32, f.p.y as i32);
            let blink = (t * 0.15 + f.phase * 3.0).sin();
            match kind {
                0 => {
                    for i in 0..9 {
                        self.cv
                            .mix(x + i / 4, y - i, hue.col(4 + (i < 3) as usize), 0.5);
                    }
                }
                1 => {
                    self.cv.put(x, y, hue.col(6));
                    if f.phase > 3.6 {
                        self.cv.put(x + 1, y, hue.col(5));
                        self.cv.put(x, y + 1, hue.col(4));
                        self.cv.put(x + 1, y + 1, hue.col(5));
                    }
                }
                2 => {
                    let c = hue.col(if blink > 0.0 { 5 } else { 3 });
                    self.cv.put(x, y, c);
                    if f.phase > 4.0 {
                        self.cv.put(x + 1, y, hue.col(3));
                    }
                }
                3 => {
                    let flip = blink > 0.0;
                    let c = hue.col(2 + (f.phase as usize) % 3);
                    self.cv.put(x, y, c);
                    self.cv.put(x + 1, y + flip as i32, c);
                    self.cv.put(x + 2, y + flip as i32, hue.col(1));
                }
                4 => {
                    for i in 0..14 {
                        self.cv
                            .mix(x - i, y, hue.col(5), 0.42 * (1.0 - i as f32 / 14.0));
                    }
                }
                5 | 6 => {
                    if blink > -0.3 {
                        self.cv.put(x, y, hue.col(if blink > 0.5 { 6 } else { 4 }));
                        if blink > 0.8 {
                            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                                self.cv.put(x + dx, y + dy, hue.col(4));
                            }
                        }
                    }
                }
                _ => {
                    if blink > 0.86 {
                        let q =
                            f.p.add(9.0 * (f.phase * 7.0).cos(), 9.0 * (f.phase * 7.0).sin());
                        zigzag(&mut self.cv, f.p, q, 2.0, x as u32 + y as u32, hue, false);
                    }
                }
            }
        }
        // Lampo lontano di tanto in tanto.
        if self.weather == Weather::Sparks && self.tick % 170 == 0
            || self.weather == Weather::Rain && self.tick % 290 == 0
        {
            self.blink([150, 170, 255], 0.22);
        }
        if self.weather == Weather::Light {
            // Raggi obliqui.
            for i in 0..4 {
                let x0 = w * (0.12 + 0.25 * i as f32) + (t * 0.008 + i as f32).sin() * 30.0;
                let k = 0.05 + 0.035 * (t * 0.02 + i as f32 * 1.7).sin();
                for y in 0..self.cv.h {
                    let c = x0 - y as f32 * 0.35;
                    let half = 16.0 + y as f32 * 0.05;
                    for x in (c - half) as i32..(c + half) as i32 {
                        if bayer(x, y) > 0.35 {
                            self.cv.glow(x, y, [255, 226, 140], k);
                        }
                    }
                }
            }
        }
    }

    /// Aure continue: 0 = braci, 1 = bolle, 2 = brina, 3 = gocce, 4 = luci che
    /// salgono, 5 = ombre che scendono, 6 = scintille, 7 = Z, 8 = note... 10+ =
    /// colonna di luce del bottino (rarità 10-15).
    fn auras(&mut self) {
        let list = self.auras.clone();
        for (i, a) in list.iter().enumerate() {
            let body = a.p.add(0.0, -BODY);
            let turn = (self.tick + i as i32 * 5) as u32;
            let (dx, dy) = (self.rng.range(-8.0, 8.0), self.rng.range(-10.0, 12.0));
            match a.kind {
                0 if turn.is_multiple_of(3) => {
                    self.bit(
                        Bit::new(Kind::Dot, a.hue, body.add(dx, dy), p2(0.0, -0.9), 12.0, 2.0)
                            .g(-0.02),
                    );
                }
                1 if turn.is_multiple_of(12) => {
                    self.bit(Bit::new(
                        Kind::Glyph(G_BUBBLE),
                        a.hue,
                        body.add(dx, dy * 0.6),
                        p2(0.0, -0.6),
                        16.0,
                        1.0,
                    ));
                }
                2 if turn.is_multiple_of(7) => {
                    self.bit(Bit::new(
                        Kind::Star,
                        a.hue,
                        body.add(dx, dy),
                        p2(0.0, 0.1),
                        10.0,
                        2.0,
                    ));
                }
                3 if turn.is_multiple_of(6) => {
                    self.bit(
                        Bit::new(
                            Kind::Dot,
                            a.hue,
                            body.add(dx, -12.0),
                            p2(0.0, 0.8),
                            18.0,
                            2.0,
                        )
                        .g(0.12)
                        .floor(a.p.y),
                    );
                }
                4 if turn.is_multiple_of(5) => {
                    self.bit(Bit::new(
                        Kind::Dot,
                        a.hue,
                        a.p.add(dx, self.rng.clone().range(-4.0, 3.0)),
                        p2(0.0, -1.1),
                        24.0,
                        1.0,
                    ));
                }
                5 if turn.is_multiple_of(6) => {
                    self.bit(Bit::new(
                        Kind::Blob,
                        a.hue,
                        body.add(dx, -12.0),
                        p2(0.0, 0.7),
                        18.0,
                        3.0,
                    ));
                }
                6 if turn.is_multiple_of(9) => {
                    let q = body.add(dx, dy);
                    let seed = self.rng.next();
                    zigzag(&mut self.cv, q, q.add(7.0, -6.0), 2.0, seed, a.hue, false);
                }
                7 if turn.is_multiple_of(26) => {
                    self.bit(Bit::new(
                        Kind::Glyph(G_ZED),
                        a.hue,
                        body.add(7.0, -14.0),
                        p2(0.35, -0.6),
                        26.0,
                        1.0,
                    ));
                }
                10..=15 => self.loot_beam(a, turn),
                _ => {}
            }
        }
    }

    /// Colonna di luce sopra un oggetto a terra: più è raro, più è alta.
    fn loot_beam(&mut self, a: &Aura, turn: u32) {
        let r = (a.kind - 10) as f32;
        let tall = 14.0 + r * 17.0;
        let half = 1.0 + r * 0.6;
        let c = a.hue.col(4);
        let pulse = 0.75 + 0.25 * (turn as f32 * 0.16).sin();
        for i in 0..tall as i32 {
            let k = 1.0 - i as f32 / tall;
            let y = a.p.y as i32 - i;
            for x in -(half as i32) - 1..=half as i32 + 1 {
                let e = 1.0 - (x as f32).abs() / (half + 1.6);
                if bayer(a.p.x as i32 + x, y + (turn / 2) as i32) < k * e * 1.5 {
                    self.cv
                        .glow(a.p.x as i32 + x, y, c, (0.28 + 0.4 * e) * k * pulse);
                }
            }
        }
        self.cv.halo(a.p, 9.0 + r * 3.0, 0.5, c, 0.4 * pulse);
        if r >= 2.0 && turn.is_multiple_of(14 - (r as u32) * 2) {
            let x = self.rng.range(-7.0, 7.0);
            self.bit(Bit::new(
                Kind::Star,
                a.hue,
                a.p.add(x, -4.0),
                p2(0.0, -1.0),
                20.0,
                2.0,
            ));
        }
    }

    fn bits_step(&mut self) {
        let mut trail: Vec<Bit> = Vec::new();
        for b in &mut self.bits {
            b.age += 1.0;
            if b.age <= 0.0 {
                continue;
            }
            if let Some(t) = b.pull {
                let k = 0.02 + 0.12 * (b.age / b.life);
                b.v.x += (t.x - b.p.x) * k * 0.35;
                b.v.y += (t.y - b.p.y) * k * 0.35;
                b.v.x *= 0.86;
                b.v.y *= 0.86;
                if b.p.dist(t) < 4.0 {
                    b.age = b.life;
                }
            }
            b.v.y += b.g;
            b.v.x *= 1.0 - b.drag;
            b.v.y *= 1.0 - b.drag;
            b.p = b.p.add(b.v.x, b.v.y);
            if b.p.y > b.floor && b.v.y > 0.0 {
                b.p.y = b.floor;
                b.v.y *= -0.35;
                b.v.x *= 0.6;
            }
            if b.kind == Kind::Star && b.pull.is_some() {
                trail.push(Bit::new(Kind::Dot, b.hue, b.p, P2::default(), 7.0, 2.0));
            }
        }
        self.bits.append(&mut trail);
        self.bits.retain(|b| b.age < b.life);
        let bits = std::mem::take(&mut self.bits);
        for b in &bits {
            if b.kind == Kind::Blob && b.age > 0.0 {
                let k = b.age / b.life;
                let (r, i) = if b.hue.is_matter() {
                    // Si allarga e si dirada.
                    (b.size * (0.7 + 0.8 * k), (1.0 - k).sqrt() * 0.62)
                } else {
                    (b.size * (1.0 - 0.65 * k), (1.0 - k * k) * 0.62)
                };
                self.splat(b.hue, b.p, r, i);
            }
        }
        self.bits = bits;
    }

    fn bits_draw(&mut self) {
        let bits = std::mem::take(&mut self.bits);
        for b in &bits {
            if b.age <= 0.0 {
                continue;
            }
            let k = b.age / b.life;
            let (x, y) = (b.p.x.round() as i32, b.p.y.round() as i32);
            let bright = (6.0 - k * 4.5) as usize;
            match b.kind {
                Kind::Blob => {}
                Kind::Dot => {
                    let s = (b.size * (1.0 - k * 0.7)).ceil() as i32;
                    for dy in 0..s {
                        for dx in 0..s {
                            self.cv.put(x + dx, y + dy, b.hue.col(bright));
                        }
                    }
                }
                Kind::Streak => {
                    let len = b.size * (1.0 - k);
                    let q = b.p.add(-b.v.x * len, -b.v.y * len);
                    let h = b.hue;
                    self.cv.line(b.p, q, |cv, x, y, t| {
                        cv.put(x, y, h.col(6 - (t * 3.4 + k * 2.0) as usize));
                    });
                }
                Kind::Star => {
                    let r = (b.size * (1.0 - (2.0 * k - 1.0).abs()) + 0.6) as i32;
                    self.cv.put(x, y, b.hue.col(6));
                    for i in 1..=r {
                        let c = b.hue.col(if i == r { 3 } else { 5 });
                        for (dx, dy) in [(i, 0), (-i, 0), (0, i), (0, -i)] {
                            self.cv.put(x + dx, y + dy, c);
                        }
                    }
                }
                Kind::Shard => {
                    let a = b.age * b.spin;
                    let r = b.size * (1.0 - k * 0.5);
                    let v = |t: f32, l: f32| b.p.add((a + t).cos() * l, (a + t).sin() * l * 0.9);
                    let (n, s, e, w) = (
                        v(0.0, r * 1.5),
                        v(std::f32::consts::PI, r * 1.2),
                        v(std::f32::consts::FRAC_PI_2, r * 0.8),
                        v(-std::f32::consts::FRAC_PI_2, r * 0.8),
                    );
                    self.cv
                        .poly(&[n, e, s], b.hue.col(2 + (a.sin() > 0.0) as usize));
                    self.cv
                        .poly(&[n, w, s], b.hue.col(4 + (a.cos() > 0.0) as usize));
                }
                Kind::Glyph(g) => {
                    let show = if k > 0.7 { (1.0 - k) / 0.3 } else { 1.0 };
                    self.cv.glyph(g, b.p, b.hue, show);
                }
            }
        }
        self.bits = bits;
    }

    fn fly(&mut self, f: &Fly) {
        let k = f.age as f32 / f.dur as f32;
        let at = |k: f32| {
            f.a.lerp(f.b, k)
                .add(0.0, -(std::f32::consts::PI * k).sin() * f.arc)
        };
        let p = at(k);
        let q = at((k + 0.04).min(1.04));
        let d = p.dist(q).max(0.01);
        let dir = p2((q.x - p.x) / d, (q.y - p.y) / d);
        let h = f.hue;
        let t = f.age as f32;
        match f.kind {
            Missile::None => {}
            Missile::Arrow | Missile::Lance => {
                let len = if f.kind == Missile::Arrow { 14.0 } else { 22.0 };
                let tail = p.add(-dir.x * len, -dir.y * len);
                let trail = p.add(-dir.x * len * 2.6, -dir.y * len * 2.6);
                self.cv.line(tail, trail, |cv, x, y, t| {
                    cv.mix(x, y, h.col(5), 0.6 * (1.0 - t));
                });
                if f.kind == Missile::Lance {
                    self.cv.halo(p, 16.0, 1.0, h.col(3), 0.5);
                    let side = p2(-dir.y, dir.x);
                    self.cv
                        .poly(&[p, tail.add(side.x * 4.0, side.y * 4.0), tail], h.col(3));
                    self.cv
                        .poly(&[p, tail.add(-side.x * 4.0, -side.y * 4.0), tail], h.col(5));
                    self.cv.line(p, tail, |cv, x, y, _| cv.put(x, y, h.col(6)));
                    let r = p2(self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0));
                    self.bit(Bit::new(Kind::Dot, h, p, r, 12.0, 2.0));
                } else {
                    self.cv.line(p, tail, |cv, x, y, _| {
                        cv.put(x, y, Hue::Earth.col(4));
                        cv.put(x, y + 1, Hue::Earth.col(1));
                    });
                    self.cv.poly(
                        &[
                            p.add(dir.x * 3.0, dir.y * 3.0),
                            p.add(-dir.y * 2.0, dir.x * 2.0),
                            p.add(dir.y * 2.0, -dir.x * 2.0),
                        ],
                        Hue::Steel.col(5),
                    );
                    self.cv.put(tail.x as i32, tail.y as i32 - 1, h.col(5));
                    self.cv.put(tail.x as i32, tail.y as i32 + 1, h.col(5));
                    if h != Hue::Steel {
                        self.bit(Bit::new(Kind::Blob, h, p, p2(0.0, -0.3), 10.0, 4.0));
                    }
                }
            }
            Missile::Orb => {
                self.cv.halo(p, 24.0, 1.0, h.col(3), 0.55);
                for _ in 0..3 {
                    let r = p2(self.rng.range(-3.0, 3.0), self.rng.range(-3.0, 3.0));
                    self.bit(
                        Bit::new(
                            Kind::Blob,
                            h,
                            p.add(r.x, r.y),
                            p2(-dir.x * 1.2, -dir.y * 1.2 - 0.3),
                            12.0,
                            6.5,
                        )
                        .drag(0.05),
                    );
                }
                if self.rng.chance(0.6) {
                    let r = p2(self.rng.range(-1.4, 1.4), self.rng.range(-1.6, 0.8));
                    self.bit(Bit::new(Kind::Dot, h, p, r, 14.0, 2.0));
                }
                self.splat(h, p, 9.0, 1.3);
            }
            Missile::Flask => {
                let a = t * 0.7;
                let up = p2(a.sin(), -a.cos());
                self.splat(h, p, 5.5, 1.6);
                self.cv.line(
                    p.add(up.x * 4.0, up.y * 4.0),
                    p.add(up.x * 8.0, up.y * 8.0),
                    |cv, x, y, t| {
                        cv.put(
                            x,
                            y,
                            if t > 0.7 {
                                Hue::Earth.col(4)
                            } else {
                                Hue::Steel.col(5)
                            },
                        );
                        cv.put(x + 1, y, Hue::Steel.col(3));
                    },
                );
                self.bit(Bit::new(Kind::Dot, h, p, p2(0.0, 0.3), 9.0, 1.0));
            }
            Missile::Blade => {
                for i in 0..16 {
                    let u = i as f32 / 15.0 * 2.0 - 1.0;
                    let back = u * u * 9.0;
                    let c = p.add(
                        -dir.x * back - dir.y * u * 11.0,
                        -dir.y * back + dir.x * u * 11.0,
                    );
                    let wide = ((1.0 - u * u) * 5.0) as i32 + 1;
                    for j in 0..wide {
                        let q = c.add(-dir.x * j as f32, -dir.y * j as f32);
                        self.cv
                            .put(q.x as i32, q.y as i32, h.col((6 - j).max(2) as usize));
                    }
                }
                let r = self.rng.range(-8.0, 8.0);
                self.bit(Bit::new(
                    Kind::Streak,
                    h,
                    p.add(-dir.y * r, dir.x * r),
                    p2(dir.x * 3.0, dir.y * 3.0),
                    8.0,
                    3.0,
                ));
            }
            Missile::Boulder => {
                rock(&mut self.cv, p, 8.0, t * 0.3, h);
                self.bit(Bit::new(Kind::Dot, Hue::Dust, p, p2(0.0, 0.5), 12.0, 2.0).g(0.1));
            }
            Missile::Note => {
                let wob = (t * 0.8).sin() * 5.0;
                self.cv.halo(p.add(0.0, wob), 13.0, 1.0, h.col(3), 0.5);
                self.cv.glyph(G_NOTE, p.add(0.0, wob), h, 1.0);
                self.bit(Bit::new(
                    Kind::Star,
                    h,
                    p.add(0.0, wob),
                    P2::default(),
                    9.0,
                    2.0,
                ));
            }
        }
    }

    // ------------------------------------------------------------ programmi

    fn run(&mut self, s: &mut Shot) {
        let c = s.at[0];
        let t = s.age;
        let tier = s.tier as f32;
        let h = s.hue;
        // Le caselle dell'area partono una dopo l'altra, dal centro in fuori.
        let tiles: Vec<(P2, i32)> =
            s.at.iter()
                .enumerate()
                .map(|(i, p)| (*p, t - if i == 0 { 0 } else { 2 + (i as i32 - 1) / 2 }))
                .collect();
        match s.prog {
            Prog::Circle => self.circle(c, t, s.life, h, 20.0 + tier * 7.0, &mut s.rng),
            Prog::Burst => {
                if t == 0 && s.tier >= 2 {
                    self.shock(1.5 + tier);
                    self.darken(0.12 * tier, 24);
                }
                for (p, t) in tiles {
                    self.burst(p, t, h, tier, &mut s.rng);
                }
            }
            Prog::Explosion => {
                if t == 0 {
                    self.shock(3.0 + tier);
                    self.blink(h.col(5), 0.18);
                    self.cv.halo(c, 60.0, 0.8, h.col(4), 1.0);
                }
                for (p, t) in tiles {
                    self.burst(p, t, h, tier + 0.6, &mut s.rng);
                }
                self.wave_ring(c, t, 10.0, 7.0, h);
            }
            Prog::Crystals => {
                for (i, (p, t)) in tiles.into_iter().enumerate() {
                    self.crystals(
                        p,
                        t,
                        h,
                        s.tier,
                        s.seed.wrapping_add(i as u32 * 77),
                        &mut s.rng,
                    );
                }
            }
            Prog::Bolts => {
                if s.tier >= 2 {
                    self.darken(0.14 * tier, 18);
                }
                for (i, (p, t)) in tiles.into_iter().enumerate() {
                    self.bolt(
                        p,
                        t,
                        h,
                        tier,
                        s.seed.wrapping_add(i as u32 * 131),
                        &mut s.rng,
                    );
                    if s.tier >= 2 && i == 0 {
                        self.bolt(p, t - 7, h, tier, s.seed ^ 0x55aa, &mut s.rng);
                    }
                }
            }
            Prog::Beam => {
                if s.tier >= 2 {
                    self.darken(0.13 * tier, 26);
                }
                for (i, (p, t)) in tiles.into_iter().enumerate() {
                    let wide = if i == 0 { 7.0 + tier * 4.0 } else { 7.0 };
                    self.beam(p, t, 30, wide, h, &mut s.rng);
                }
                self.wave_ring(c, t - 6, 8.0, 5.0, h);
            }
            Prog::Splash => {
                for (p, t) in tiles {
                    self.splash(p, t, h, tier, &mut s.rng);
                }
            }
            Prog::Spikes => {
                if t == 2 {
                    self.shock(1.5 + tier);
                }
                for (i, (p, t)) in tiles.into_iter().enumerate() {
                    self.spikes(
                        p,
                        t,
                        h,
                        s.tier,
                        s.seed.wrapping_add(i as u32 * 91),
                        &mut s.rng,
                    );
                }
            }
            Prog::Tornado => {
                let wide = if s.at.len() > 1 { 1.5 } else { 1.0 } + tier * 0.15;
                self.tornado(c, t, s.life, h, wide, &mut s.rng);
            }
            Prog::Void => {
                self.darken(0.12 + 0.1 * tier, 26);
                for (i, (p, t)) in tiles.into_iter().enumerate() {
                    let k = if i == 0 { 1.0 + 0.25 * tier } else { 0.6 };
                    self.void(p, t, h, k, &mut s.rng);
                }
                if s.tier >= 2 && t == 14 {
                    self.bit(Bit::new(
                        Kind::Glyph(G_SKULL),
                        h,
                        c.add(0.0, -30.0),
                        p2(0.0, -0.9),
                        24.0,
                        1.0,
                    ));
                }
            }
            Prog::Nova => {
                for (p, t) in tiles {
                    let b = p.add(0.0, -BODY);
                    if t == 0 {
                        for i in 0..10 + s.tier as i32 * 5 {
                            let a = i as f32 * 0.61;
                            let v = s.rng.range(1.5, 4.0);
                            self.bit(
                                Bit::new(
                                    Kind::Streak,
                                    h,
                                    b,
                                    p2(a.cos() * v, a.sin() * v * 0.8),
                                    s.rng.range(10.0, 20.0),
                                    2.5,
                                )
                                .drag(0.07),
                            );
                        }
                        for _ in 0..6 {
                            let v = p2(s.rng.range(-1.6, 1.6), s.rng.range(-1.6, 1.0));
                            self.bit(Bit::new(Kind::Blob, h, b, v, 13.0, 8.0 + tier));
                        }
                    }
                    if (0..8).contains(&t) {
                        flare(
                            &mut self.cv,
                            b,
                            20.0 * (1.0 - t as f32 / 8.0) + tier * 3.0,
                            h,
                        );
                    }
                    self.wave_ring(p, t, 6.0, 3.0, h);
                }
            }
            Prog::Heal => {
                for (p, t) in tiles {
                    self.heal(p, t, h, &mut s.rng);
                }
            }
            Prog::Buff | Prog::Debuff => {
                let up = s.prog == Prog::Buff;
                for (p, t) in tiles {
                    self.boost(p, t, h, up, &mut s.rng);
                }
            }
            Prog::Bubbles => {
                for (p, t) in tiles {
                    if (0..20).contains(&t) {
                        let x = s.rng.range(-13.0, 13.0);
                        let y = s.rng.range(-6.0, 5.0);
                        self.bit(Bit::new(
                            Kind::Blob,
                            h,
                            p.add(x, y),
                            p2(0.0, -s.rng.range(0.4, 1.0)),
                            20.0,
                            7.0,
                        ));
                        if t % 2 == 0 {
                            self.bit(Bit::new(
                                Kind::Glyph(G_BUBBLE),
                                h,
                                p.add(x, y),
                                p2(s.rng.range(-0.3, 0.3), -s.rng.range(0.8, 1.6)),
                                s.rng.range(12.0, 24.0),
                                1.0,
                            ));
                        }
                    }
                }
            }
            Prog::Drain => {
                let to = s.from.add(0.0, -BODY);
                for (p, t) in tiles {
                    if (0..16).contains(&t) {
                        for _ in 0..2 {
                            let a = s.rng.range(0.0, std::f32::consts::TAU);
                            self.bit(
                                Bit::new(
                                    Kind::Star,
                                    h,
                                    p.add(a.cos() * 6.0, -BODY + a.sin() * 8.0),
                                    p2(a.cos() * 3.4, a.sin() * 3.0 - 1.0),
                                    30.0,
                                    2.0,
                                )
                                .pull(to),
                            );
                        }
                    }
                }
                if t > 18 && t < 34 {
                    self.cv.halo(to, 18.0, 1.1, h.col(3), 0.5);
                }
            }
            Prog::Slash => {
                for i in 0..s.n {
                    let t = t - i * 5;
                    for p in &s.at {
                        self.slash(*p, t, h, tier, i, s.from, &mut s.rng);
                    }
                }
            }
            Prog::Claw => {
                for i in 0..3 {
                    let b = c.add(-9.0 + i as f32 * 9.0, -BODY);
                    let k = ((t - i) as f32 / 5.0).clamp(0.0, 1.0);
                    let out = ((t - i - 6) as f32 / 6.0).clamp(0.0, 1.0);
                    let (a, z) = (b.add(6.0, -16.0), b.add(-5.0, 15.0));
                    if t >= i && out < 1.0 {
                        let (a, z) = (a.lerp(z, out), a.lerp(z, k));
                        for w in 0..3 {
                            self.cv.line(a.add(w as f32, 0.0), z, |cv, x, y, _| {
                                cv.put(x, y, h.col(6 - w * 2));
                            });
                        }
                    }
                }
                if t == 4 {
                    self.sparks(c.add(0.0, -BODY), h, 12, 3.5, &mut s.rng);
                }
            }
            Prog::Pierce => self.pierce(c, t, h, tier, s.from, &mut s.rng),
            Prog::Blunt => {
                for (p, t) in tiles {
                    let b = p.add(0.0, -BODY);
                    if t == 0 {
                        self.shock(1.0 + tier);
                        self.sparks(b, h, 10 + s.tier as i32 * 4, 4.0, &mut s.rng);
                        self.dust(p, 6 + s.tier as i32 * 3, &mut s.rng);
                    }
                    if (0..7).contains(&t) {
                        spiky(
                            &mut self.cv,
                            b,
                            9.0 + tier * 4.0 - t as f32,
                            t as f32 * 0.12,
                            h,
                        );
                    }
                    self.wave_ring(p, t - 1, 6.0, 4.0, Hue::Dust);
                }
            }
            Prog::Hit => {
                let b = c.add(0.0, -BODY);
                if t == 0 {
                    self.sparks(b, h, 9, 3.6, &mut s.rng);
                }
                if t < 5 {
                    flare(&mut self.cv, b, 11.0 - t as f32 * 2.0, h);
                }
            }
            Prog::Music => {
                for r in 0..3 {
                    self.wave_ring(s.from, t - r * 7, 8.0, 3.2, h);
                }
                if t < 26 && t % 2 == 0 {
                    let a = t as f32 * 0.55;
                    let r = 10.0 + t as f32 * 1.1;
                    let hue = [h, Hue::Gold, Hue::Arcane][(t / 2 % 3) as usize];
                    self.bit(
                        Bit::new(
                            Kind::Glyph(G_NOTE),
                            hue,
                            s.from.add(a.cos() * r, a.sin() * r * 0.5 - 8.0),
                            p2(a.cos() * 0.8, -1.2),
                            22.0,
                            1.0,
                        )
                        .drag(0.02),
                    );
                }
                for (p, t) in tiles {
                    if t > 6 && t < 24 && t % 4 == 0 {
                        let x = s.rng.range(-9.0, 9.0);
                        self.bit(Bit::new(
                            Kind::Star,
                            h,
                            p.add(x, -4.0),
                            p2(0.0, -1.2),
                            18.0,
                            3.0,
                        ));
                    }
                }
            }
            Prog::Clock => {
                self.darken(0.18, 22);
                for (p, t) in tiles {
                    self.clock(p, t, h, &mut s.rng);
                }
            }
            Prog::Cloud => {
                for (p, t) in tiles {
                    if (0..16).contains(&t) {
                        for _ in 0..2 {
                            let v = p2(s.rng.range(-0.9, 0.9), s.rng.range(-0.7, 0.1));
                            let q = p.add(s.rng.range(-12.0, 12.0), s.rng.range(-14.0, 3.0));
                            self.bit(
                                Bit::new(Kind::Blob, h, q, v, s.rng.range(18.0, 30.0), 9.0)
                                    .drag(0.03),
                            );
                        }
                    }
                }
            }
            Prog::Meteor => {
                self.darken(0.4, 40);
                let from = c.add(170.0, -260.0);
                if t < 15 {
                    let k = t as f32 / 14.0;
                    let p = from.lerp(c.add(0.0, -6.0), k * k);
                    self.cv.halo(p, 46.0, 1.0, Hue::Fire.col(3), 0.7);
                    for _ in 0..7 {
                        let v = p2(s.rng.range(0.6, 2.6), s.rng.range(-3.4, -1.0));
                        let q = p.add(s.rng.range(-9.0, 9.0), s.rng.range(-9.0, 9.0));
                        self.bit(Bit::new(Kind::Blob, Hue::Fire, q, v, 16.0, 11.0));
                    }
                    rock(&mut self.cv, p, 15.0, t as f32 * 0.25, Hue::Earth);
                }
                if t == 15 {
                    self.shock(9.0);
                    self.blink([255, 220, 150], 0.55);
                    self.debris(c, Hue::Earth, 22, 6.5, &mut s.rng);
                    self.sparks(c, Hue::Fire, 26, 7.0, &mut s.rng);
                    self.dust(c, 22, &mut s.rng);
                }
                self.wave_ring(c, t - 15, 12.0, 9.0, Hue::Fire);
                self.wave_ring(c, t - 19, 10.0, 7.0, Hue::Dust);
                for (p, t) in tiles {
                    self.burst(p, t - 15, Hue::Fire, 3.0, &mut s.rng);
                }
            }
            Prog::Quake => {
                if t % 3 == 0 && t < 30 {
                    self.shock(5.0 - t as f32 * 0.1);
                }
                for (i, (p, t)) in tiles.into_iter().enumerate() {
                    self.crack(p, t, s.seed.wrapping_add(i as u32 * 7), h);
                    self.spikes(
                        p,
                        t - 4,
                        h,
                        if i == 0 { 3 } else { 1 },
                        s.seed.wrapping_add(i as u32 * 91),
                        &mut s.rng,
                    );
                }
            }
            Prog::Blizzard => {
                self.darken(0.22, 40);
                if t < 34 {
                    for _ in 0..9 {
                        let q = c.add(s.rng.range(-20.0, 130.0), s.rng.range(-120.0, -50.0));
                        self.bit(
                            Bit::new(
                                Kind::Streak,
                                h,
                                q,
                                p2(s.rng.range(-7.0, -5.0), s.rng.range(5.0, 8.0)),
                                s.rng.range(10.0, 18.0),
                                2.4,
                            )
                            .floor(c.y + 18.0),
                        );
                    }
                    if t % 2 == 0 {
                        let q = c.add(s.rng.range(-50.0, 60.0), s.rng.range(-70.0, -10.0));
                        self.bit(Bit::new(
                            Kind::Glyph(G_FLAKE),
                            h,
                            q,
                            p2(-2.0, 2.2),
                            16.0,
                            1.0,
                        ));
                    }
                }
                for (i, (p, t)) in tiles.into_iter().enumerate() {
                    self.crystals(
                        p,
                        t - 12,
                        h,
                        2,
                        s.seed.wrapping_add(i as u32 * 77),
                        &mut s.rng,
                    );
                }
            }
            Prog::Storm => {
                self.darken(0.42, 42);
                let top = c.add(0.0, -140.0);
                if t < 40 {
                    for _ in 0..3 {
                        let q = top.add(s.rng.range(-70.0, 70.0), s.rng.range(-12.0, 12.0));
                        self.bit(Bit::new(
                            Kind::Blob,
                            Hue::Smoke,
                            q,
                            p2(s.rng.range(-0.8, 0.8), 0.0),
                            20.0,
                            17.0,
                        ));
                    }
                }
                let n = tiles.len();
                for (i, (p, _)) in tiles.into_iter().enumerate() {
                    let at = 12 + (i as i32 * 5) % 17;
                    let tall = 150.0;
                    self.bolt_from(
                        p,
                        p.add((i as f32 - n as f32 / 2.0) * 3.0, -tall),
                        t - at,
                        h,
                        tier,
                        s.seed.wrapping_add(i as u32 * 131),
                        &mut s.rng,
                    );
                }
            }
            Prog::Sword => {
                self.darken(0.3, 32);
                if t < 30 {
                    let k = ((t - 3) as f32 / 8.0).clamp(0.0, 1.0);
                    let tip = c.add(0.0, -150.0 * (1.0 - k * k));
                    let fade = if t > 20 {
                        1.0 - (t - 20) as f32 / 10.0
                    } else {
                        1.0
                    };
                    self.cv
                        .halo(tip.add(0.0, -34.0), 40.0, 1.4, h.col(3), 0.6 * fade);
                    great_sword(&mut self.cv, tip, h, fade);
                }
                if t == 12 {
                    self.shock(6.0);
                    self.blink(h.col(5), 0.45);
                    self.sparks(c, h, 28, 6.0, &mut s.rng);
                    self.dust(c, 10, &mut s.rng);
                }
                self.wave_ring(c, t - 12, 10.0, 8.0, h);
                for (p, t) in tiles {
                    self.beam(p, t - 12, 22, 8.0, h, &mut s.rng);
                }
            }
            Prog::Wave => {
                // Un'onda che attraversa l'area nella direzione del lancio.
                let d = s.from.dist(c).max(1.0);
                let dir = p2((c.x - s.from.x) / d, (c.y - s.from.y) / d);
                let run = 30.0 + 18.0 * tier;
                if t < 26 {
                    let k = t as f32 / 25.0;
                    let mid = c.add(
                        dir.x * run * (k * 2.0 - 1.0),
                        dir.y * run * (k * 2.0 - 1.0) + 4.0,
                    );
                    let tall = (std::f32::consts::PI * k.min(0.94)).sin().sqrt();
                    for i in -13..=13i32 {
                        let w = i as f32 * 3.4;
                        let edge = 1.0 - (w / 48.0).powi(2);
                        // Cresta irregolare, che si arriccia in avanti.
                        let bump = noise(w / 11.0, t as f32 * 0.16, 2.0);
                        let up = tall * edge * (17.0 + 17.0 * bump);
                        let p = mid.add(-dir.y * w, dir.x * w * 0.62);
                        for j in 0..5 {
                            let u = j as f32 / 4.0;
                            let curl = u * u * 9.0 - (1.0 - u) * 7.0;
                            let q = p.add(dir.x * curl, dir.y * curl * 0.6 - up * u);
                            self.splat(h, q, 6.0 + 2.5 * (1.0 - u), 0.5);
                        }
                        let crest = p.add(dir.x * 9.0, -up - 2.0);
                        if s.rng.chance(0.75) {
                            let v = p2(
                                dir.x * 1.6 + s.rng.range(-0.8, 0.8),
                                s.rng.range(-2.6, -0.6),
                            );
                            self.bit(Bit::new(Kind::Dot, Hue::Ice, crest, v, 14.0, 2.6).g(0.28));
                        }
                        if s.rng.chance(0.2) {
                            // Scia di schiuma e risacca.
                            let q = p.add(s.rng.range(-7.0, 7.0), s.rng.range(-4.0, 4.0));
                            let life = s.rng.range(5.0, 13.0);
                            let hue = if s.rng.chance(0.4) { Hue::Ice } else { h };
                            self.bit(
                                Bit::new(Kind::Blob, hue, q, p2(-dir.x * 0.4, 0.1), life, 4.0)
                                    .drag(0.05),
                            );
                        }
                    }
                }
                for (p, t) in tiles {
                    self.wave_ring(p, t - 14, 5.0, 2.6, h);
                }
            }
            Prog::Star => {
                self.darken(0.4, 34);
                let from = c.add(-150.0, -250.0);
                if t < 14 {
                    let k = t as f32 / 13.0;
                    let p = from.lerp(c.add(0.0, -8.0), k * k);
                    self.cv.halo(p, 40.0, 1.0, h.col(3), 0.8);
                    flare(&mut self.cv, p, 17.0, h);
                    for _ in 0..4 {
                        let r = p2(s.rng.range(-5.0, 5.0), s.rng.range(-5.0, 5.0));
                        let v = p2(s.rng.range(-3.0, -1.0), s.rng.range(-4.0, -1.5));
                        self.bit(Bit::new(Kind::Star, h, p.add(r.x, r.y), v, 20.0, 3.0));
                    }
                }
                if t == 14 {
                    self.shock(5.0);
                    self.blink(h.col(5), 0.4);
                    self.sparks(c.add(0.0, -8.0), h, 30, 6.5, &mut s.rng);
                }
                self.wave_ring(c, t - 14, 12.0, 8.0, h);
                self.wave_ring(c, t - 18, 9.0, 6.0, Hue::Arcane);
                for (p, t) in tiles {
                    self.beam(p, t - 13, 18, 8.0, h, &mut s.rng);
                }
            }
            Prog::Revive => {
                self.darken(0.25, 34);
                self.beam(c, t, 44, 15.0, h, &mut s.rng);
                if t < 34 && t % 3 == 0 {
                    let x = s.rng.range(-22.0, 22.0);
                    self.bit(Bit::new(
                        Kind::Glyph(G_FEATHER),
                        h,
                        c.add(x, -70.0),
                        p2((t as f32).sin() * 0.7, 1.7),
                        36.0,
                        1.0,
                    ));
                }
                self.circle(c, t, 44, h, 24.0, &mut s.rng);
            }
            Prog::LevelUp => {
                self.beam(c, t, 34, 9.0, h, &mut s.rng);
                self.wave_ring(c, t, 6.0, 4.0, h);
                if t < 24 {
                    let a = t as f32 * 0.7;
                    for o in [0.0, std::f32::consts::PI] {
                        self.bit(Bit::new(
                            Kind::Star,
                            h,
                            c.add((a + o).cos() * 15.0, (a + o).sin() * 6.0 - t as f32 * 1.6),
                            p2(0.0, -0.4),
                            14.0,
                            4.0,
                        ));
                    }
                }
                if t == 4 {
                    self.bit(Bit::new(
                        Kind::Glyph(G_UP),
                        h,
                        c.add(0.0, -44.0),
                        p2(0.0, -0.5),
                        30.0,
                        1.0,
                    ));
                }
            }
            Prog::Loot => {
                if t == 0 {
                    for _ in 0..8 + s.tier as i32 * 5 {
                        let v = p2(s.rng.range(-2.2, 2.2), s.rng.range(-4.5, -2.0));
                        self.bit(
                            Bit::new(
                                if s.rng.chance(0.4) {
                                    Kind::Star
                                } else {
                                    Kind::Dot
                                },
                                h,
                                c.add(0.0, -6.0),
                                v,
                                s.rng.range(16.0, 28.0),
                                2.6,
                            )
                            .g(0.22)
                            .floor(c.y + 2.0),
                        );
                    }
                }
                self.wave_ring(c, t, 4.0, 2.4 + tier * 0.7, h);
                if s.tier >= 3 {
                    self.beam(c, t, 28, 5.0 + tier, h, &mut s.rng);
                }
                if s.tier >= 4 && t == 0 {
                    self.shock(3.0);
                    self.blink(h.col(4), 0.25);
                }
            }
            Prog::Ko => {
                if t < 12 {
                    let q = c.add(s.rng.range(-9.0, 9.0), s.rng.range(-20.0, 0.0));
                    self.bit(Bit::new(
                        Kind::Blob,
                        Hue::Smoke,
                        q,
                        p2(0.0, -0.6),
                        22.0,
                        8.0,
                    ));
                }
                if t == 6 {
                    for i in 0..3 {
                        self.bit(
                            Bit::new(
                                Kind::Star,
                                Hue::Ice,
                                c.add(-6.0 + i as f32 * 6.0, -12.0),
                                p2(0.0, -1.3),
                                26.0,
                                3.0,
                            )
                            .wait(i as f32 * 3.0),
                        );
                    }
                }
            }
            Prog::Crit => {
                let b = c.add(0.0, -BODY);
                if t == 0 {
                    self.shock(5.0);
                    self.blink([255, 250, 230], 0.28);
                    self.sparks(b, Hue::Gold, 18, 6.0, &mut s.rng);
                }
                if t < 8 {
                    spiky(&mut self.cv, b, 25.0 - t as f32 * 2.4, 0.3, Hue::Gold);
                    spiky(&mut self.cv, b, 15.0 - t as f32 * 1.6, 0.7, Hue::Fire);
                }
            }
            Prog::Combo => {
                let b = c.add(0.0, -BODY);
                if t == 0 {
                    self.shock(3.0);
                    self.blink(h.col(5), 0.2);
                    self.sparks(b, h, 16, 5.0, &mut s.rng);
                    self.sparks(b, Hue::Arcane, 10, 4.0, &mut s.rng);
                }
                for (i, hue) in [h, Hue::Arcane, Hue::Gold].into_iter().enumerate() {
                    let t = t - i as i32 * 3;
                    if (0..14).contains(&t) {
                        let k = t as f32 / 14.0;
                        self.cv.ring(b, 5.0 + 24.0 * k, 0.95, 2.0, hue.col(5), |a| {
                            if ((a * 6.0 / std::f32::consts::PI) as i32 + t / 2) % 2 == 0 {
                                1.4 - k
                            } else {
                                0.6 - k
                            }
                        });
                    }
                }
            }
            Prog::Chains => {
                for (p, t) in tiles {
                    self.chains(p, t, h, &mut s.rng);
                }
            }
            Prog::Shield => {
                for (p, t) in tiles {
                    self.shield(p, t, h, &mut s.rng);
                }
            }
            Prog::Roots => {
                for (i, (p, t)) in tiles.into_iter().enumerate() {
                    self.roots(p, t, h, s.seed.wrapping_add(i as u32 * 17), &mut s.rng);
                }
            }
            Prog::Eye => {
                self.darken(0.3, 28);
                self.eye(c.add(0.0, -46.0), t, h);
                for (p, t) in tiles {
                    if (10..26).contains(&t) && t % 2 == 0 {
                        let a = t as f32 * 0.8;
                        self.bit(
                            Bit::new(
                                Kind::Dot,
                                h,
                                p.add(a.cos() * 24.0, a.sin() * 12.0 - 40.0),
                                p2(0.0, 1.0),
                                18.0,
                                2.0,
                            )
                            .pull(p.add(0.0, -BODY)),
                        );
                    }
                    self.wave_ring(p, t - 12, 5.0, 3.0, h);
                }
            }
            Prog::Spirit => {
                self.darken(0.42, 46);
                self.circle(c, t, 50, h, 44.0, &mut s.rng);
                self.spirit(c, t, h, &mut s.rng);
                if t == 18 {
                    self.shock(5.0);
                    self.blink(h.col(4), 0.3);
                }
                for (i, (p, t)) in tiles.into_iter().enumerate() {
                    let seed = s.seed.wrapping_add(i as u32 * 77);
                    let t = t - 18;
                    match h {
                        Hue::Ice => self.crystals(p, t, h, 2, seed, &mut s.rng),
                        Hue::Thunder => self.bolt(p, t, h, 2.0, seed, &mut s.rng),
                        Hue::Holy | Hue::Life => self.heal(p, t, h, &mut s.rng),
                        Hue::Water => self.splash(p, t, h, 2.0, &mut s.rng),
                        Hue::Dark => self.void(p, t, h, 0.7, &mut s.rng),
                        _ => self.burst(p, t, h, 2.5, &mut s.rng),
                    }
                }
            }
        }
    }

    // ------------------------------------------------------------ mattoni

    /// Scintille in tutte le direzioni, che cadono.
    fn sparks(&mut self, p: P2, h: Hue, n: i32, speed: f32, rng: &mut Rand) {
        for _ in 0..n {
            let a = rng.range(0.0, std::f32::consts::TAU);
            let v = rng.range(speed * 0.35, speed);
            self.bit(
                Bit::new(
                    Kind::Streak,
                    h,
                    p,
                    p2(a.cos() * v, a.sin() * v * 0.8 - 0.6),
                    rng.range(9.0, 19.0),
                    2.0,
                )
                .g(0.18)
                .drag(0.04)
                .floor(p.y + BODY + 3.0),
            );
        }
    }

    /// Schegge pesanti che rimbalzano.
    fn debris(&mut self, p: P2, h: Hue, n: i32, speed: f32, rng: &mut Rand) {
        for _ in 0..n {
            let v = p2(
                rng.range(-speed * 0.6, speed * 0.6),
                rng.range(-speed, -speed * 0.35),
            );
            let floor = p.y + rng.range(-3.0, 9.0);
            let spin = rng.range(-0.6, 0.6);
            let size = rng.range(1.6, 3.8);
            self.bit(
                Bit::new(
                    Kind::Shard,
                    h,
                    p.add(0.0, -4.0),
                    v,
                    rng.range(20.0, 36.0),
                    size,
                )
                .g(0.36)
                .floor(floor)
                .spin(spin),
            );
        }
    }

    fn dust(&mut self, p: P2, n: i32, rng: &mut Rand) {
        for _ in 0..n {
            let a = rng.range(0.0, std::f32::consts::TAU);
            let v = rng.range(0.6, 2.0);
            self.bit(
                Bit::new(
                    Kind::Blob,
                    Hue::Dust,
                    p.add(a.cos() * 6.0, a.sin() * 3.0),
                    p2(a.cos() * v, a.sin() * v * 0.5 - 0.3),
                    rng.range(12.0, 24.0),
                    rng.range(4.0, 7.5),
                )
                .drag(0.07),
            );
        }
    }

    /// Anello d'urto sul terreno.
    fn wave_ring(&mut self, p: P2, t: i32, life: f32, speed: f32, h: Hue) {
        if t < 0 || t as f32 >= life * 1.6 {
            return;
        }
        let k = t as f32 / (life * 1.6);
        let r = 5.0 + speed * t as f32 * (1.0 - k * 0.35);
        self.cv
            .ring(p, r, 0.5, 3.0 * (1.0 - k) + 1.0, h.col(5), |_| {
                1.5 - k * 1.5
            });
        self.cv.ring(p, r + 1.0, 0.5, 1.0, h.col(3), |_| 1.2 - k);
    }

    fn circle(&mut self, p: P2, t: i32, life: i32, h: Hue, r: f32, rng: &mut Rand) {
        let open = ease(t as f32 / 8.0);
        let shut = ((life - t) as f32 / 7.0).clamp(0.0, 1.0);
        let k = open.min(shut);
        if k <= 0.0 {
            return;
        }
        let spin = t as f32 * 0.05;
        self.cv.halo(p, r * 1.35, 0.5, h.col(2), 0.55 * k);
        let rr = r * open;
        self.cv.ring(p, rr, 0.5, 2.0, h.col(5), |_| k * 1.2);
        self.cv.ring(p, rr * 0.8, 0.5, 1.0, h.col(4), |a| {
            if ((a + spin) * 8.0).sin() > -0.2 {
                k
            } else {
                0.0
            }
        });
        // Stella a sei punte, due triangoli che girano.
        for tri in 0..2 {
            let v = |i: i32| {
                let a = spin + tri as f32 * 1.047 + i as f32 * 2.094;
                p2(p.x + a.cos() * rr * 0.78, p.y + a.sin() * rr * 0.39)
            };
            for i in 0..3 {
                self.cv.line(v(i), v(i + 1), |cv, x, y, _| {
                    if bayer(x, y) < k * 1.1 {
                        cv.put(x, y, h.col(4));
                    }
                });
            }
        }
        // Rune sul bordo, dritte verso chi guarda.
        for i in 0..6 {
            let a = -spin * 1.4 + i as f32 * 1.047;
            let q = p.add(a.cos() * rr * 0.92, a.sin() * rr * 0.46);
            self.cv
                .glyph(if i % 2 == 0 { G_RUNE } else { G_RUNE2 }, q, h, k);
        }
        if t < life - 8 {
            let a = rng.range(0.0, std::f32::consts::TAU);
            let q = p.add(a.cos() * rr * 0.9, a.sin() * rr * 0.45);
            self.bit(Bit::new(
                Kind::Streak,
                h,
                q,
                p2(0.0, -rng.range(1.2, 2.8)),
                18.0,
                3.0,
            ));
        }
    }

    fn burst(&mut self, p: P2, t: i32, h: Hue, tier: f32, rng: &mut Rand) {
        if t < 0 {
            return;
        }
        if t == 0 {
            self.sparks(
                p.add(0.0, -8.0),
                h,
                5 + (tier * 4.0) as i32,
                4.0 + tier,
                rng,
            );
            for _ in 0..4 + (tier * 2.0) as i32 {
                let a = rng.range(0.0, std::f32::consts::TAU);
                let v = p2(a.cos() * 1.7, a.sin() * 0.9 - 0.8);
                self.bit(
                    Bit::new(Kind::Blob, h, p.add(0.0, -7.0), v, 12.0, 9.0 + tier * 1.6).drag(0.06),
                );
            }
        }
        let flame = 13 + (tier * 4.0) as i32;
        if t < flame {
            let k = 1.0 - t as f32 / flame as f32;
            self.cv.halo(p, 24.0 + tier * 4.0, 0.6, h.col(3), 0.55 * k);
            for _ in 0..2 + tier as i32 {
                let x = rng.range(-12.0, 12.0);
                let y = rng.range(-3.0, 4.0) - x.abs() * 0.1;
                let v = p2(-x * 0.05, -rng.range(1.2, 2.2 + tier * 0.5));
                self.bit(
                    Bit::new(
                        Kind::Blob,
                        h,
                        p.add(x, y),
                        v,
                        rng.range(9.0, 15.0 + tier * 2.0),
                        rng.range(4.5, 7.5 + tier) * (0.6 + 0.4 * k),
                    )
                    .g(-0.05),
                );
            }
            if rng.chance(0.7) {
                let v = p2(rng.range(-0.9, 0.9), -rng.range(1.8, 3.6));
                let x = rng.range(-11.0, 11.0);
                self.bit(
                    Bit::new(Kind::Dot, h, p.add(x, -6.0), v, rng.range(16.0, 30.0), 2.0)
                        .drag(0.02),
                );
            }
        }
        if h == Hue::Fire && t > 6 && t < flame + 6 && t % 2 == 0 {
            let x = rng.range(-9.0, 9.0);
            self.bit(
                Bit::new(
                    Kind::Blob,
                    Hue::Smoke,
                    p.add(x, -18.0),
                    p2(rng.range(-0.3, 0.5), -1.1),
                    rng.range(16.0, 26.0),
                    6.0 + tier,
                )
                .drag(0.01),
            );
        }
    }

    fn crystals(&mut self, p: P2, t: i32, h: Hue, tier: u8, seed: u32, rng: &mut Rand) {
        if !(0..=40).contains(&t) {
            return;
        }
        const BREAK: i32 = 18;
        if t == 1 {
            self.cv.halo(p, 26.0, 0.6, h.col(4), 0.8);
            self.sparks(p, h, 6, 3.4, rng);
        }
        if t < BREAK {
            self.cv.halo(p, 22.0, 0.55, h.col(2), 0.5);
            self.cv
                .ring(p, 15.0 * ease(t as f32 / 6.0), 0.5, 2.0, h.col(5), |a| {
                    0.4 + 0.5 * (a * 5.0).sin()
                });
            let mut r = Rand::new(seed);
            let n = 5 + tier as i32;
            let mut v: Vec<(P2, f32, f32, f32, i32)> = (0..n)
                .map(|i| {
                    let a = i as f32 / n as f32 * std::f32::consts::TAU + r.range(-0.3, 0.3);
                    let d = if i == 0 { 0.0 } else { r.range(6.0, 12.5) };
                    let tall = if i == 0 {
                        24.0 + tier as f32 * 5.0
                    } else {
                        r.range(9.0, 19.0)
                    };
                    (
                        p.add(a.cos() * d, a.sin() * d * 0.5),
                        tall,
                        if i == 0 { 5.5 } else { r.range(2.6, 4.2) },
                        a.cos() * d * 0.45,
                        i % 3,
                    )
                })
                .collect();
            v.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
            for (q, tall, half, lean, wait) in v {
                let g = back_out(((t - wait) as f32 / 5.0).clamp(0.0, 1.0));
                if g > 0.0 {
                    crystal(&mut self.cv, q, tall * g, half * g.min(1.0), lean * g, h);
                }
            }
            if t % 3 == 0 {
                let q = p.add(rng.range(-12.0, 12.0), rng.range(-26.0, 0.0));
                self.bit(Bit::new(Kind::Star, h, q, P2::default(), 9.0, 3.0));
            }
        }
        if t == BREAK {
            self.debris(p.add(0.0, -9.0), h, 9 + tier as i32 * 3, 4.6, rng);
            for _ in 0..6 {
                let v = p2(rng.range(-1.2, 1.2), rng.range(-1.2, 0.0));
                self.bit(Bit::new(Kind::Blob, h, p.add(0.0, -10.0), v, 12.0, 7.0).drag(0.05));
            }
        }
    }

    fn bolt(&mut self, p: P2, t: i32, h: Hue, tier: f32, seed: u32, rng: &mut Rand) {
        let top = p2(p.x + 26.0, p.y - 250.0);
        self.bolt_from(p, top, t, h, tier, seed, rng);
    }

    #[allow(clippy::too_many_arguments)]
    fn bolt_from(&mut self, p: P2, top: P2, t: i32, h: Hue, tier: f32, seed: u32, rng: &mut Rand) {
        if !(0..18).contains(&t) {
            return;
        }
        if t == 0 {
            self.blink([190, 205, 255], 0.1 + 0.07 * tier);
            self.shock(1.0 + tier);
            self.sparks(p, h, 8 + (tier * 4.0) as i32, 5.0, rng);
            for _ in 0..5 {
                let v = p2(rng.range(-1.6, 1.6), rng.range(-1.2, 0.2));
                self.bit(Bit::new(Kind::Blob, h, p.add(0.0, -3.0), v, 9.0, 7.0));
            }
        }
        if t < 9 && t != 4 {
            let s = seed.wrapping_add((t / 2) as u32 * 977);
            zigzag(&mut self.cv, top, p, 26.0, s, h, true);
            self.cv
                .halo(p, 32.0 * (1.0 - t as f32 / 12.0), 0.6, h.col(3), 0.9);
        }
        if t >= 3 {
            // Archi che corrono sul terreno.
            let mut r = Rand::new(seed.wrapping_add((t / 2) as u32 * 31));
            for _ in 0..2 {
                let a = r.range(0.0, std::f32::consts::TAU);
                let d = r.range(6.0, 15.0);
                let q = p.add(a.cos() * d, a.sin() * d * 0.5);
                let z = q.add(r.range(-9.0, 9.0), r.range(-9.0, 2.0));
                zigzag(&mut self.cv, q, z, 3.0, r.next(), h, false);
            }
        }
    }

    fn beam(&mut self, p: P2, t: i32, life: i32, half: f32, h: Hue, rng: &mut Rand) {
        if t < 0 || t >= life {
            return;
        }
        let k = ease(t as f32 / 6.0).min(((life - t) as f32 / 9.0).clamp(0.0, 1.0));
        let half = half * k;
        let top = (p.y - 270.0).max(-20.0) as i32;
        for y in top..=(p.y + half * 0.5) as i32 {
            // Fondo tondo, cima che sfuma.
            let dy = y as f32 - p.y;
            let hw = if dy > 0.0 {
                half * (1.0 - (dy / (half * 0.5 + 0.1)).powi(2)).max(0.0).sqrt()
            } else {
                half
            };
            let up = 1.0 - ((p.y - y as f32) / 270.0).clamp(0.0, 1.0);
            for x in (p.x - hw) as i32..=(p.x + hw) as i32 {
                let e = ((x as f32 - p.x) / half.max(0.5)).abs();
                let run = noise(x as f32 / 5.0, (y as f32 + t as f32 * 7.0) / 34.0, 0.0);
                let v = (1.0 - e) * 1.25 * up.sqrt() * k + (run - 0.5) * 0.5;
                let i = v * 4.6 + (bayer(x, y) - 0.5) * 0.9;
                if i > 2.6 {
                    self.cv.put(x, y, h.col((i as usize + 2).min(6)));
                } else if i > 0.3 {
                    self.cv.glow(x, y, h.col(3), 0.22 + 0.15 * i);
                }
            }
        }
        self.cv.halo(p, half * 2.6 + 6.0, 0.5, h.col(4), 0.7 * k);
        self.cv.ring(p, half * 1.5 + 2.0, 0.5, 1.0, h.col(6), |_| k);
        if t < life - 10 {
            for _ in 0..2 {
                let x = rng.range(-half - 5.0, half + 5.0);
                self.bit(Bit::new(
                    if rng.chance(0.3) {
                        Kind::Star
                    } else {
                        Kind::Dot
                    },
                    h,
                    p.add(x, rng.clone().range(-6.0, 4.0)),
                    p2(0.0, -rng.range(1.0, 3.2)),
                    rng.range(14.0, 26.0),
                    2.0,
                ));
            }
        }
    }

    fn splash(&mut self, p: P2, t: i32, h: Hue, tier: f32, rng: &mut Rand) {
        if t < 0 {
            return;
        }
        if t < 9 {
            let k = 1.0 - t as f32 / 9.0;
            for _ in 0..5 + tier as i32 {
                let a = rng.range(0.0, std::f32::consts::TAU);
                let d = rng.range(0.0, 7.0);
                let v = p2(
                    a.cos() * rng.range(0.2, 1.6),
                    -rng.range(2.6, 4.4 + tier * 0.7) * (0.5 + 0.5 * k),
                );
                self.bit(
                    Bit::new(
                        Kind::Blob,
                        h,
                        p.add(a.cos() * d, a.sin() * d * 0.5),
                        v,
                        rng.range(12.0, 20.0),
                        rng.range(4.0, 7.0),
                    )
                    .g(0.32),
                );
            }
            for _ in 0..3 {
                let v = p2(rng.range(-2.6, 2.6), -rng.range(2.4, 5.6));
                self.bit(
                    Bit::new(Kind::Dot, h, p.add(0.0, -4.0), v, 26.0, 2.0)
                        .g(0.3)
                        .floor(p.y + rng.range(-4.0, 6.0)),
                );
            }
        }
        for r in 0..3 {
            self.wave_ring(p, t - 4 - r * 6, 8.0, 2.1, h);
        }
    }

    fn spikes(&mut self, p: P2, t: i32, h: Hue, tier: u8, seed: u32, rng: &mut Rand) {
        if t < 0 {
            return;
        }
        const FALL: i32 = 20;
        if t == 0 {
            self.dust(p, 5 + tier as i32 * 2, rng);
            self.debris(p, h, 5 + tier as i32 * 2, 4.4, rng);
        }
        if t < FALL {
            let mut r = Rand::new(seed);
            let n = 3 + tier as i32 * 2;
            let mut v: Vec<(P2, f32, f32, f32, i32)> = (0..n)
                .map(|i| {
                    let a = i as f32 / n as f32 * std::f32::consts::TAU + r.range(-0.4, 0.4);
                    let d = if i == 0 { 0.0 } else { r.range(5.0, 11.0) };
                    (
                        p.add(a.cos() * d, a.sin() * d * 0.5),
                        if i == 0 {
                            19.0 + tier as f32 * 7.0
                        } else {
                            r.range(8.0, 15.0 + tier as f32 * 2.0)
                        },
                        if i == 0 { 7.5 } else { r.range(3.5, 5.5) },
                        a.cos() * d * 0.6,
                        i % 3,
                    )
                })
                .collect();
            v.sort_by(|a, b| a.0.y.total_cmp(&b.0.y));
            for (q, tall, half, lean, wait) in v {
                let g = back_out(((t - wait) as f32 / 4.0).clamp(0.0, 1.0))
                    * ((FALL - t) as f32 / 4.0).clamp(0.0, 1.0);
                if g > 0.05 {
                    stone(&mut self.cv, q, tall * g, half, lean * g, h);
                }
            }
        }
        if t == FALL - 3 {
            self.dust(p, 6, rng);
            self.debris(p.add(0.0, -8.0), h, 6, 2.6, rng);
        }
    }

    fn crack(&mut self, p: P2, t: i32, seed: u32, _h: Hue) {
        if !(0..44).contains(&t) {
            return;
        }
        let k = ease(t as f32 / 6.0);
        let fade = ((44 - t) as f32 / 14.0).clamp(0.0, 1.0);
        let mut r = Rand::new(seed);
        for _ in 0..3 {
            let a = r.range(0.0, std::f32::consts::TAU);
            let (mut q, mut a) = (p, a);
            for _ in 0..4 {
                let d = r.range(4.0, 7.0) * k;
                let z = q.add(a.cos() * d, a.sin() * d * 0.5);
                self.cv.line(q, z, |cv, x, y, _| {
                    if bayer(x, y) < fade {
                        cv.put(x, y, [24, 14, 16]);
                        cv.put(x, y + 1, Hue::Fire.col(if t < 20 { 3 } else { 1 }));
                    }
                });
                q = z;
                a += r.range(-0.9, 0.9);
            }
        }
    }

    fn tornado(&mut self, p: P2, t: i32, life: i32, h: Hue, wide: f32, rng: &mut Rand) {
        let k = ease(t as f32 / 8.0).min(((life - t) as f32 / 10.0).clamp(0.0, 1.0));
        if k <= 0.0 {
            return;
        }
        let layers = 21;
        for i in 0..layers {
            let u = i as f32 / layers as f32;
            let y = p.y - u * 66.0 * wide.sqrt() * k;
            let r = (4.0 + u * 21.0) * wide * (0.4 + 0.6 * k);
            let cx = p.x + (t as f32 * 0.23 + u * 4.0).sin() * 4.0 * u;
            let spin = t as f32 * (0.85 - u * 0.25) + u * 7.0;
            // Dietro scuro, davanti chiaro: si legge come un cono che gira.
            for (off, c) in [(0.0, 5), (2.1, 4), (4.2, 6)] {
                let n = (r * 2.2) as i32 + 4;
                for j in 0..n {
                    let a = spin + off + j as f32 / n as f32 * 1.5;
                    let front = a.sin() > 0.0;
                    let x = (cx + a.cos() * r) as i32;
                    let yy = (y + a.sin() * r * 0.34) as i32;
                    let e = 1.0 - j as f32 / n as f32;
                    if bayer(x, yy) < (0.35 + 0.8 * e) * k {
                        self.cv.put(x, yy, h.col(if front { c } else { c - 3 }));
                    }
                }
            }
        }
        if t % 2 == 0 && t < life - 12 {
            let a = rng.range(0.0, std::f32::consts::TAU);
            self.bit(
                Bit::new(
                    if h == Hue::Wind {
                        Kind::Glyph(G_LEAF)
                    } else {
                        Kind::Shard
                    },
                    if h == Hue::Wind { Hue::Life } else { h },
                    p.add(a.cos() * 18.0 * wide, a.sin() * 8.0),
                    p2(-a.sin() * 3.2, -rng.range(1.4, 2.6)),
                    20.0,
                    3.0,
                )
                .spin(0.5),
            );
            self.dust(p, 1, rng);
        }
    }

    fn void(&mut self, p: P2, t: i32, h: Hue, size: f32, rng: &mut Rand) {
        if t < 0 {
            return;
        }
        let b = p.add(0.0, -BODY);
        const POP: i32 = 14;
        if t < POP - 2 {
            for _ in 0..3 {
                let a = rng.range(0.0, std::f32::consts::TAU);
                let r = rng.range(24.0, 40.0) * size;
                let q = b.add(a.cos() * r, a.sin() * r * 0.8);
                self.bit(
                    Bit::new(
                        Kind::Streak,
                        h,
                        q,
                        p2(-a.sin() * 3.0, a.cos() * 2.4),
                        20.0,
                        2.0,
                    )
                    .pull(b),
                );
            }
        }
        if t < POP {
            let grow = ease(t as f32 / 10.0);
            let r = (4.0 + 12.0 * grow) * size * if t > POP - 3 { 0.6 } else { 1.0 };
            self.cv.halo(b, r * 2.4, 1.0, h.col(3), 0.7);
            let n = r as i32 + 2;
            for y in -n..=n {
                for x in -n..=n {
                    let d = ((x * x + y * y) as f32).sqrt();
                    let a = (y as f32).atan2(x as f32);
                    let e = r + (a * 5.0 + t as f32 * 0.6).sin() * 1.6;
                    if d < e - 2.4 {
                        self.cv.put(b.x as i32 + x, b.y as i32 + y, [6, 3, 14]);
                    } else if d < e {
                        let c = h.col(if d > e - 1.2 { 5 } else { 3 });
                        self.cv.put(b.x as i32 + x, b.y as i32 + y, c);
                    }
                }
            }
        }
        if t == POP {
            self.shock(2.5 * size);
            self.sparks(b, h, (14.0 * size) as i32, 5.4, rng);
            for _ in 0..10 {
                let a = rng.range(0.0, std::f32::consts::TAU);
                let v = rng.range(0.8, 2.8);
                self.bit(
                    Bit::new(
                        Kind::Blob,
                        h,
                        b,
                        p2(a.cos() * v, a.sin() * v),
                        16.0,
                        8.0 * size + 2.0,
                    )
                    .drag(0.06),
                );
            }
        }
        // Viticci d'ombra che salgono dal terreno.
        if (POP..POP + 18).contains(&t) {
            let k = 1.0 - (t - POP) as f32 / 18.0;
            for i in 0..5 {
                let x0 = p.x - 12.0 + i as f32 * 6.0;
                let tall = (26.0 + (i * 7 % 11) as f32) * (1.0 - k * k * 0.6);
                for j in 0..tall as i32 {
                    let u = j as f32 / tall;
                    let x = x0 + (u * 5.0 + t as f32 * 0.35 + i as f32).sin() * 4.0 * u;
                    let y = p.y - j as f32 + (i % 2) as f32 * 3.0;
                    let w = ((1.0 - u) * 3.0 * k.sqrt()).ceil() as i32;
                    for dx in 0..w {
                        self.cv
                            .put(x as i32 + dx, y as i32, h.col(if dx == 0 { 3 } else { 1 }));
                    }
                }
            }
        }
        self.wave_ring(p, t - POP, 8.0, 4.5 * size, h);
    }

    fn heal(&mut self, p: P2, t: i32, h: Hue, rng: &mut Rand) {
        if !(0..34).contains(&t) {
            return;
        }
        let k = ease(t as f32 / 7.0).min(((34 - t) as f32 / 10.0).clamp(0.0, 1.0));
        self.cv
            .halo(p.add(0.0, -14.0), 24.0, 1.3, h.col(3), 0.45 * k);
        self.cv.halo(p, 20.0, 0.5, h.col(4), 0.6 * k);
        self.cv.ring(p, 15.0, 0.5, 1.0, h.col(5), |a| {
            k * (0.6 + 0.6 * (a * 4.0 + t as f32 * 0.4).sin())
        });
        // Due nastri a spirale attorno al corpo.
        for o in [0.0f32, std::f32::consts::PI] {
            for j in 0..26 {
                let u = j as f32 / 26.0;
                let head = t as f32 * 0.055;
                if u > head || u < head - 0.55 {
                    continue;
                }
                let a = u * 9.0 + o + t as f32 * 0.08;
                let q = p.add(a.cos() * 14.0, a.sin() * 5.0 - u * 40.0);
                let c = if a.sin() > 0.0 { 6 } else { 2 };
                self.cv.put(q.x as i32, q.y as i32, h.col(c));
                self.cv.put(q.x as i32 + 1, q.y as i32, h.col(c));
                self.cv.put(
                    q.x as i32,
                    q.y as i32 + 1,
                    h.col(if c == 6 { 4 } else { 1 }),
                );
            }
        }
        if t < 24 {
            if t % 3 == 0 {
                let x = rng.range(-13.0, 13.0);
                let kind = if rng.chance(0.4) {
                    Kind::Glyph(G_CROSS)
                } else {
                    Kind::Star
                };
                self.bit(Bit::new(
                    kind,
                    h,
                    p.add(x, rng.clone().range(-16.0, 2.0)),
                    p2(0.0, -rng.range(0.9, 1.7)),
                    22.0,
                    3.0,
                ));
            }
            let x = rng.range(-14.0, 14.0);
            self.bit(Bit::new(
                Kind::Dot,
                h,
                p.add(x, 0.0),
                p2(0.0, -rng.range(1.0, 2.4)),
                24.0,
                2.0,
            ));
        }
    }

    fn boost(&mut self, p: P2, t: i32, h: Hue, up: bool, rng: &mut Rand) {
        if !(0..32).contains(&t) {
            return;
        }
        for i in 0..3 {
            let t = t - i * 6;
            if !(0..13).contains(&t) {
                continue;
            }
            let u = t as f32 / 12.0;
            let y = if up { u } else { 1.0 - u } * 38.0;
            let k = 1.3 - u;
            let q = p.add(0.0, -y);
            // Metà dietro scura, metà davanti chiara.
            self.cv.ring(q, 15.0, 0.42, 2.0, h.col(2), |a| {
                if a > std::f32::consts::PI { k } else { 0.0 }
            });
            self.cv.ring(q, 15.0, 0.42, 2.0, h.col(5), |a| {
                if a < std::f32::consts::PI { k } else { 0.0 }
            });
        }
        self.cv.halo(
            p.add(0.0, -14.0),
            22.0,
            1.2,
            h.col(2),
            0.4 * (1.0 - t as f32 / 32.0),
        );
        if t < 20 && t % 4 == 0 {
            let x = rng.range(-13.0, 13.0);
            let (g, y, v) = if up {
                (G_UP, -6.0, -1.7)
            } else {
                (G_DOWN, -40.0, 1.5)
            };
            self.bit(Bit::new(
                Kind::Glyph(g),
                h,
                p.add(x, y),
                p2(0.0, v),
                18.0,
                1.0,
            ));
        }
        if t < 22 {
            let x = rng.range(-14.0, 14.0);
            let (y, v) = if up { (2.0, -2.2) } else { (-42.0, 1.8) };
            self.bit(Bit::new(
                Kind::Streak,
                h,
                p.add(x, y),
                p2(0.0, v),
                18.0,
                2.4,
            ));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn slash(&mut self, p: P2, t: i32, h: Hue, tier: f32, i: i32, from: P2, rng: &mut Rand) {
        if !(0..12).contains(&t) {
            return;
        }
        let b = p.add(0.0, -BODY);
        let side = if (from.x <= p.x) == (i % 2 == 0) {
            1.0
        } else {
            -1.0
        };
        let r = 19.0 + tier * 4.0;
        let head = ease(t as f32 / 4.0);
        let tail = ((t - 3) as f32 / 7.0).clamp(0.0, 1.0);
        let tilt = -0.5 + (i % 3) as f32 * 0.6;
        let steps = (r * 5.0) as i32;
        for j in 0..steps {
            let u = j as f32 / steps as f32;
            if u > head || u < tail {
                continue;
            }
            let a = -2.5 + u * 3.5;
            // Falce: spessa al centro, a punta agli estremi.
            let v = ((u - tail) / (1.0 - tail).max(0.05)).clamp(0.0, 1.0);
            let thick = (std::f32::consts::PI * v).sin().powf(0.8)
                * (5.0 + tier * 2.0)
                * (1.0 - tail * 0.6);
            let mut w = 0.0;
            while w < thick {
                let rr = r - w;
                let (x, y) = (a.cos() * rr * side, a.sin() * rr * 0.72);
                let q = b.add(
                    x * tilt.cos() - y * tilt.sin() * side,
                    x * tilt.sin() * side + y * tilt.cos(),
                );
                let c = 6.0 - w / thick * 4.2;
                self.cv.put(q.x as i32, q.y as i32, h.col(c as usize));
                w += 0.7;
            }
        }
        if t == 3 {
            self.sparks(b, h, 7 + (tier * 4.0) as i32, 4.6, rng);
            self.shock(tier * 0.9);
            if h != Hue::Steel {
                for _ in 0..5 {
                    let v = p2(rng.range(-1.4, 1.4), rng.range(-1.8, 0.4));
                    self.bit(Bit::new(Kind::Blob, h, b, v, 14.0, 8.0));
                }
            }
        }
        if (3..6).contains(&t) {
            flare(&mut self.cv, b, 8.0 + tier * 2.0 - (t - 3) as f32 * 3.0, h);
        }
    }

    fn pierce(&mut self, p: P2, t: i32, h: Hue, tier: f32, from: P2, rng: &mut Rand) {
        let b = p.add(0.0, -BODY);
        let a = from.add(0.0, -BODY);
        let d = a.dist(b).max(1.0);
        let dir = p2((b.x - a.x) / d, (b.y - a.y) / d);
        let head = ease(t as f32 / 3.0);
        let tail = ((t - 2) as f32 / 7.0).clamp(0.0, 1.0);
        let (s, e) = (-26.0, 24.0 + tier * 5.0);
        if tail < 1.0 {
            let (u0, u1) = (s + (e - s) * tail, s + (e - s) * head);
            let mut u = u0;
            while u < u1 {
                let k = (u - s) / (e - s);
                let w = ((1.0 - k) * k * 4.0 * (3.0 + tier)).max(0.6);
                let mut j = -w;
                while j <= w {
                    let q = b.add(dir.x * u - dir.y * j, dir.y * u + dir.x * j);
                    let c = 6.0 - (j.abs() / w) * 3.4;
                    self.cv.put(q.x as i32, q.y as i32, h.col(c as usize));
                    j += 0.8;
                }
                u += 0.7;
            }
        }
        if t == 2 {
            self.sparks(b, h, 9 + (tier * 3.0) as i32, 4.8, rng);
            self.shock(tier);
        }
        if (2..7).contains(&t) {
            flare(&mut self.cv, b, 16.0 - (t - 2) as f32 * 3.0, h);
        }
    }

    fn clock(&mut self, p: P2, t: i32, h: Hue, rng: &mut Rand) {
        if !(0..36).contains(&t) {
            return;
        }
        let k = ease(t as f32 / 7.0).min(((36 - t) as f32 / 8.0).clamp(0.0, 1.0));
        let c = p.add(0.0, -22.0);
        let r = 21.0 * k;
        self.cv.halo(c, r * 1.8, 1.0, h.col(2), 0.6 * k);
        self.cv.ring(c, r, 1.0, 2.0, h.col(4), |_| k * 1.2);
        self.cv.ring(c, r - 3.0, 1.0, 1.0, h.col(2), |_| k);
        for i in 0..12 {
            let a = i as f32 * std::f32::consts::FRAC_PI_6;
            let l = if i % 3 == 0 { 5.0 } else { 2.5 };
            self.cv.line(
                c.add(a.cos() * (r - 5.0), a.sin() * (r - 5.0)),
                c.add(a.cos() * (r - 5.0 - l), a.sin() * (r - 5.0 - l)),
                |cv, x, y, _| cv.put(x, y, h.col(6)),
            );
        }
        // Le lancette corrono e poi si fermano di colpo.
        let run = if t < 14 {
            t as f32 * 0.62
        } else {
            14.0 * 0.62 + (t - 14) as f32 * 0.02
        };
        for (sp, l, col) in [(1.0, 0.72, 6), (0.12, 0.48, 5)] {
            let a = run * sp - std::f32::consts::FRAC_PI_2;
            self.cv
                .line(c, c.add(a.cos() * r * l, a.sin() * r * l), |cv, x, y, _| {
                    cv.put(x, y, h.col(col));
                    cv.put(x + 1, y, h.col(col - 1));
                });
        }
        if t == 14 {
            self.sparks(c, h, 14, 4.0, rng);
            self.blink(h.col(4), 0.14);
        }
        if t < 24 && t % 4 == 0 {
            let a = rng.range(0.0, std::f32::consts::TAU);
            self.bit(Bit::new(
                Kind::Glyph(G_GLASS),
                h,
                c.add(a.cos() * 26.0, a.sin() * 18.0),
                p2(0.0, -0.8),
                18.0,
                1.0,
            ));
        }
        self.wave_ring(p, t - 14, 8.0, 3.4, h);
    }

    fn chains(&mut self, p: P2, t: i32, h: Hue, rng: &mut Rand) {
        if !(0..32).contains(&t) {
            return;
        }
        let k = ease(t as f32 / 8.0);
        let fade = ((32 - t) as f32 / 8.0).clamp(0.0, 1.0);
        let b = p.add(0.0, -BODY);
        for (i, (dx, dy)) in [(-30.0, 14.0), (30.0, 14.0), (-26.0, -22.0), (26.0, -22.0)]
            .into_iter()
            .enumerate()
        {
            let a = b.add(dx, dy);
            let z = b.add(-dx * 0.28, -dy * 0.2);
            let n = 11;
            for j in 0..n {
                let u = j as f32 / n as f32;
                if u > k {
                    break;
                }
                let q = a.lerp(z, u);
                let y = q.y + (u * std::f32::consts::PI).sin() * 3.0;
                // Anelli alternati, di piatto e di taglio.
                let (rx, ry) = if (j + i) % 2 == 0 {
                    (2.6, 1.7)
                } else {
                    (1.2, 1.0)
                };
                if bayer(q.x as i32, y as i32) < fade {
                    self.cv.ring(p2(q.x, y), rx, ry / rx, 1.0, h.col(5), |a| {
                        if a > std::f32::consts::PI { 1.0 } else { 0.0 }
                    });
                    self.cv.ring(p2(q.x, y), rx, ry / rx, 1.0, h.col(2), |a| {
                        if a <= std::f32::consts::PI { 1.0 } else { 0.0 }
                    });
                }
            }
        }
        if t == 8 {
            self.shock(1.6);
            self.sparks(b, h, 12, 3.6, rng);
        }
    }

    fn shield(&mut self, p: P2, t: i32, h: Hue, rng: &mut Rand) {
        if !(0..32).contains(&t) {
            return;
        }
        let k = ease(t as f32 / 6.0).min(((32 - t) as f32 / 8.0).clamp(0.0, 1.0));
        let b = p.add(0.0, -BODY);
        let r = 20.0 * k;
        self.cv.halo(b, r * 1.4, 1.0, h.col(2), 0.4 * k);
        // Cupola a esagoni: si accendono al passare di una fascia di luce.
        let band = t as f32 * 2.6 - 24.0;
        let n = r as i32;
        for y in -n..=n {
            for x in -n..=n {
                let d = ((x * x + y * y) as f32).sqrt();
                if d > r {
                    continue;
                }
                let (hx, hy) = (x as f32 / 7.0, y as f32 / 6.0);
                let row = hy.floor();
                let col = hx + if row as i32 % 2 == 0 { 0.5 } else { 0.0 };
                let edge = (col - col.floor()) < 0.15 || (hy - row) < 0.17;
                let near = 1.0 - ((y as f32 + x as f32 * 0.5) - band).abs() / 9.0;
                let (px, py) = (b.x as i32 + x, b.y as i32 + y);
                if d > r - 1.5 {
                    self.cv.put(px, py, h.col(if y < 0 { 6 } else { 4 }));
                } else if edge && near > 0.0 {
                    self.cv.put(px, py, h.col(5));
                } else if edge || near > 0.2 {
                    self.cv.glow(px, py, h.col(3), 0.4 + near.max(0.0) * 0.3);
                }
            }
        }
        if t < 16 && t % 3 == 0 {
            let a = rng.range(0.0, std::f32::consts::TAU);
            let q = b.add(a.cos() * r, a.sin() * r);
            self.bit(Bit::new(Kind::Star, h, q, P2::default(), 10.0, 3.0));
        }
    }

    fn roots(&mut self, p: P2, t: i32, h: Hue, seed: u32, rng: &mut Rand) {
        if !(0..36).contains(&t) {
            return;
        }
        let k = ease(t as f32 / 10.0);
        let fade = ((36 - t) as f32 / 8.0).clamp(0.0, 1.0);
        let mut r = Rand::new(seed);
        if t == 0 {
            self.dust(p, 5, rng);
        }
        for i in 0..6 {
            let a0 = i as f32 * 1.047 + r.range(-0.2, 0.2);
            let turns = r.range(3.2, 4.6);
            let tall = r.range(18.0, 32.0);
            for j in 0..(tall * 2.2 * k) as i32 {
                let u = j as f32 / (tall * 2.2);
                let a = a0 + u * turns;
                let rad = 14.0 - u * 6.0;
                let q = p.add(a.cos() * rad, a.sin() * rad * 0.5 - u * tall);
                let w = if u < 0.7 { 2 } else { 1 };
                let front = a.sin() > -0.2;
                if bayer(q.x as i32, q.y as i32) >= fade {
                    continue;
                }
                for d in 0..=w {
                    let c = if front { 4 - d } else { 1 };
                    self.cv
                        .put(q.x as i32 + d, q.y as i32, h.col(c.max(0) as usize));
                }
                // Spine.
                if front && j % 7 == 3 {
                    self.cv.put(q.x as i32 - 1, q.y as i32 - 1, h.col(5));
                    self.cv.put(q.x as i32 - 2, q.y as i32 - 2, h.col(6));
                }
            }
        }
        if t > 4 && t < 20 && t % 5 == 0 {
            let x = rng.range(-12.0, 12.0);
            self.bit(
                Bit::new(
                    Kind::Glyph(G_LEAF),
                    h,
                    p.add(x, -20.0),
                    p2(rng.range(-0.8, 0.8), 0.5),
                    20.0,
                    1.0,
                )
                .g(0.03),
            );
        }
    }

    fn eye(&mut self, c: P2, t: i32, h: Hue) {
        let open = ease((t - 2) as f32 / 8.0).min(((36 - t) as f32 / 7.0).clamp(0.0, 1.0));
        if open <= 0.0 {
            return;
        }
        self.cv.halo(c, 38.0, 0.7, h.col(2), 0.7 * open);
        for x in -24i32..=24 {
            let e = (1.0 - (x as f32 / 24.0).powi(2)).max(0.0);
            let half = (e * 12.0 * open) as i32;
            for y in -half..=half {
                let d = ((x * x + y * y) as f32).sqrt();
                let c0 = if y.abs() == half {
                    h.col(0)
                } else if d < 3.0 {
                    [8, 4, 16]
                } else if d < 7.5 {
                    let a = (y as f32).atan2(x as f32);
                    h.col(if (a * 7.0).sin() > 0.0 { 4 } else { 3 })
                } else if d < 8.8 {
                    h.col(1)
                } else {
                    h.col(6)
                };
                self.cv.put(c.x as i32 + x, c.y as i32 + y, c0);
            }
            self.cv.put(c.x as i32 + x, c.y as i32 - half - 1, h.col(4));
        }
        self.cv.put(c.x as i32 - 2, c.y as i32 - 2, [255; 3]);
        for i in 0..9 {
            let a = -3.0 + i as f32 * 0.356;
            let r0 = p2(a.cos() * 27.0, a.sin() * 15.0 * open - 2.0);
            self.cv.line(
                c.add(r0.x, r0.y),
                c.add(r0.x * 1.3, r0.y * 1.5),
                |cv, x, y, _| cv.put(x, y, h.col(5)),
            );
        }
    }

    /// Lo spirito evocato: una creatura di luce che si alza dal cerchio,
    /// spiega le ali e si dissolve nel colpo.
    fn spirit(&mut self, p: P2, t: i32, h: Hue, rng: &mut Rand) {
        if t > 40 {
            return;
        }
        let rise = ease(t as f32 / 14.0);
        let fade = ((40 - t) as f32 / 12.0).clamp(0.0, 1.0);
        let c = p.add(0.0, -18.0 - 44.0 * rise);
        let flap = (t as f32 * 0.42).sin();
        self.cv.halo(c, 60.0, 0.9, h.col(2), 0.7 * fade);
        let put = |s: &mut Stage, x: f32, y: f32, r: f32, k: f32| {
            s.splat(h, c.add(x, y), r, k * fade);
        };
        // Ali: tre file di penne che si aprono.
        for side in [-1.0f32, 1.0] {
            for row in 0..3 {
                for j in 0..20 {
                    let u = j as f32 / 19.0;
                    let span = (56.0 - row as f32 * 13.0) * rise;
                    let x = side * u * span;
                    let y = -u * (26.0 - row as f32 * 9.0) * (0.7 + 0.5 * flap)
                        + u * u * 16.0
                        + row as f32 * 5.0;
                    put(self, x, y, 8.0 - u * 5.0, 0.42);
                    // Penne che pendono dal bordo dell'ala.
                    if j % 3 == 1 {
                        for f in 1..5 {
                            let d = f as f32 * 3.2;
                            put(self, x + side * d * 0.35, y + d, 3.6 - f as f32 * 0.5, 0.5);
                        }
                    }
                }
            }
        }
        // Corpo, testa, coda.
        for j in 0..7 {
            let u = j as f32 / 6.0;
            put(
                self,
                0.0,
                -14.0 + u * 30.0,
                9.0 - (u - 0.35).abs() * 7.0,
                0.9,
            );
        }
        put(self, 0.0, -21.0, 7.0, 1.3);
        for j in 0..10 {
            let u = j as f32 / 9.0;
            let x = (u * 4.0 + t as f32 * 0.3).sin() * 9.0 * u;
            put(self, x, 16.0 + u * 34.0, 6.5 - u * 4.5, 0.8);
        }
        // Occhi, dopo i volumi: si disegnano come scintille.
        if t > 8 && fade > 0.5 {
            for x in [-3.0, 3.0] {
                self.bit(Bit::new(
                    Kind::Star,
                    Hue::Gold,
                    c.add(x, -22.0),
                    P2::default(),
                    2.0,
                    1.6,
                ));
            }
        }
        if t < 34 {
            let v = p2(rng.range(-1.0, 1.0), rng.range(-0.4, 1.6));
            let q = c.add(rng.range(-40.0, 40.0), rng.range(-20.0, 24.0));
            self.bit(Bit::new(Kind::Star, h, q, v, 20.0, 3.0));
        }
    }
}

// ------------------------------------------------------------------ forme

fn ease(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    1.0 - (1.0 - k).powi(3)
}

fn back_out(k: f32) -> f32 {
    if k <= 0.0 {
        return 0.0;
    }
    let c = 1.9;
    1.0 + (c + 1.0) * (k - 1.0).powi(3) + c * (k - 1.0).powi(2)
}

/// Saetta a zig-zag. `big`: alone largo e rami.
fn zigzag(cv: &mut Canvas, a: P2, b: P2, jag: f32, seed: u32, h: Hue, big: bool) {
    let mut r = Rand::new(seed);
    let mut pts = vec![a, b];
    let mut j = jag;
    for _ in 0..if big { 6 } else { 3 } {
        let mut out = Vec::with_capacity(pts.len() * 2);
        for w in pts.windows(2) {
            out.push(w[0]);
            let m = w[0].lerp(w[1], r.range(0.4, 0.6));
            out.push(m.add(r.range(-j, j), r.range(-j, j) * 0.35));
        }
        out.push(b);
        pts = out;
        j *= 0.52;
    }
    if big {
        for w in pts.windows(2) {
            cv.line(w[0], w[1], |cv, x, y, _| {
                for d in 2..7i32 {
                    if bayer(x + d, y) < 1.1 - d as f32 * 0.15 {
                        cv.glow(x + d, y, h.col(2), 0.5);
                        cv.glow(x - d, y, h.col(2), 0.5);
                    }
                }
            });
        }
    }
    for w in pts.windows(2) {
        cv.line(w[0], w[1], |cv, x, y, _| {
            if big {
                cv.put(x - 1, y, h.col(3));
                cv.put(x + 2, y, h.col(3));
                cv.put(x + 1, y, h.col(6));
            }
            cv.put(x, y, h.col(if big { 6 } else { 5 }));
        });
    }
    if big {
        for _ in 0..3 {
            let i = r.below(pts.len() as u32 - 4) as usize + 2;
            let q = pts[i];
            let z = q.add(r.range(-40.0, 40.0), r.range(18.0, 46.0));
            zigzag(cv, q, z, 9.0, r.next(), h, false);
        }
    }
}

/// Lampo a quattro punte lunghe e quattro corte.
fn flare(cv: &mut Canvas, c: P2, r: f32, h: Hue) {
    if r < 1.0 {
        return;
    }
    cv.halo(c, r * 1.5, 1.0, h.col(3), 0.7);
    let (cx, cy) = (c.x as i32, c.y as i32);
    let n = r as i32;
    for i in 0..=n {
        let w = ((1.0 - i as f32 / r) * r * 0.17).ceil() as i32;
        for d in -w..=w {
            let col = h.col(if d == 0 || i < n / 2 { 6 } else { 4 });
            for (x, y) in [(i, d), (-i, d), (d, i), (d, -i)] {
                cv.put(cx + x, cy + y, col);
            }
        }
        if i < n / 2 {
            for (x, y) in [(i, i), (-i, i), (i, -i), (-i, -i)] {
                cv.put(cx + x, cy + y, h.col(5));
            }
        }
    }
}

/// Stella d'urto da fumetto, con contorno.
fn spiky(cv: &mut Canvas, c: P2, r: f32, turn: f32, h: Hue) {
    if r < 3.0 {
        return;
    }
    for (k, i) in [(1.18, 1), (1.0, 4), (0.62, 6)] {
        let n = (r * k * 1.1) as i32 + 1;
        for y in -n..=n {
            for x in -n..=n {
                let d = ((x * x + y * y) as f32).sqrt();
                let a = (y as f32).atan2(x as f32) + turn;
                // Otto punte: raggio fra 45% e 100%.
                let w = ((a * 4.0 / std::f32::consts::PI).rem_euclid(1.0) - 0.5).abs() * 2.0;
                if d < r * k * (0.42 + 0.58 * w) {
                    cv.put(c.x as i32 + x, c.y as i32 + y, h.col(i));
                }
            }
        }
    }
}

/// Cristallo a due facce con spigolo chiaro e contorno.
fn crystal(cv: &mut Canvas, p: P2, tall: f32, half: f32, lean: f32, h: Hue) {
    if tall < 2.0 {
        return;
    }
    let tip = p.add(lean, -tall);
    let (l, r) = (p.add(-half, -1.0), p.add(half, 1.0));
    let (lu, ru) = (
        p.add(-half * 0.9 + lean * 0.62, -tall * 0.66),
        p.add(half * 0.9 + lean * 0.62, -tall * 0.6),
    );
    let mid = p.add(half * 0.2, 1.5);
    let mu = p.add(half * 0.15 + lean * 0.62, -tall * 0.58);
    let g = |q: P2, s: f32| {
        let c = p.add(lean * 0.5, -tall * 0.5);
        p2(
            q.x + (q.x - c.x).signum() * s,
            q.y + (q.y - c.y).signum() * s,
        )
    };
    cv.poly(
        &[g(l, 1.0), g(lu, 1.0), g(tip, 1.0), g(ru, 1.0), g(r, 1.0)],
        h.col(1),
    );
    cv.poly(&[l, lu, tip, mu, mid], h.col(5));
    cv.poly(&[mid, mu, tip, ru, r], h.col(3));
    cv.poly(&[lu, tip, mu], h.col(6));
    cv.poly(&[mu, tip, ru], h.col(4));
    cv.line(mid, mu, |cv, x, y, _| cv.put(x, y, h.col(6)));
}

/// Spuntone di roccia: tre facce sfaccettate con crepe.
fn stone(cv: &mut Canvas, p: P2, tall: f32, half: f32, lean: f32, h: Hue) {
    if tall < 2.0 {
        return;
    }
    let tip = p.add(lean, -tall);
    let (l, r) = (p.add(-half, 0.0), p.add(half, 0.0));
    let base = p.add(-half * 0.15, half * 0.45);
    let k = p.add(lean * 0.55 + half * 0.1, -tall * 0.5);
    cv.poly(
        &[
            l.add(-1.0, 1.0),
            tip.add(0.0, -2.0),
            r.add(1.0, 1.0),
            base.add(0.0, 1.5),
        ],
        h.col(0),
    );
    cv.poly(&[l, tip, k, base], h.col(4));
    cv.poly(&[base, k, tip, r], h.col(2));
    cv.poly(&[l.lerp(tip, 0.45), tip, k], h.col(5));
    cv.line(k, base, |cv, x, y, _| cv.put(x, y, h.col(1)));
    cv.line(k.lerp(r, 0.3), r.lerp(base, 0.4), |cv, x, y, _| {
        cv.put(x, y, h.col(1));
    });
}

/// Masso tondo con luce, ombra e crateri.
fn rock(cv: &mut Canvas, p: P2, r: f32, turn: f32, h: Hue) {
    let n = r as i32 + 1;
    for y in -n..=n {
        for x in -n..=n {
            let (fx, fy) = (x as f32, y as f32);
            let a = fy.atan2(fx) + turn;
            let e = r * (0.88 + 0.12 * (a * 3.0).sin() * (a * 5.0 + 1.0).cos());
            let d = (fx * fx + fy * fy).sqrt();
            if d > e {
                continue;
            }
            let c = if d > e - 1.3 {
                0
            } else {
                let (rx, ry) = (
                    fx * turn.cos() + fy * turn.sin(),
                    fy * turn.cos() - fx * turn.sin(),
                );
                let pit = noise(rx / 3.4 + 9.0, ry / 3.4 + 5.0, 0.0);
                let l = (-fx - fy * 1.2) / r * 1.7 + 2.8 + (pit - 0.5) * 2.6;
                l.clamp(1.0, 5.0) as usize
            };
            cv.put(p.x as i32 + x, p.y as i32 + y, h.col(c));
        }
    }
}

/// Spadone di luce con la punta in `p`.
fn great_sword(cv: &mut Canvas, p: P2, h: Hue, k: f32) {
    let (px, py) = (p.x as i32, p.y as i32);
    let mut put = |x: i32, y: i32, i: usize| {
        if bayer(px + x, py + y) < k {
            cv.put(px + x, py + y, h.col(i));
        }
    };
    for y in 0..62 {
        let half = (y / 2).min(5);
        for x in -half..=half {
            put(
                x,
                -y,
                if x.abs() == half {
                    2
                } else if x < 0 {
                    6
                } else if x == 0 {
                    3
                } else {
                    5
                },
            );
        }
    }
    for y in 62..67 {
        for x in -15i32..=15 {
            let c = if y == 62 || y == 66 || x.abs() == 15 {
                1
            } else {
                4
            };
            put(x, -y + (x.abs() / 6), c);
        }
    }
    for y in 67..82 {
        for x in -2..=2i32 {
            put(
                x,
                -y,
                if x.abs() == 2 {
                    0
                } else {
                    2 + (y as usize / 2) % 2
                },
            );
        }
    }
    for y in 82..90 {
        for x in -4..=4i32 {
            if x * x + (y - 86) * (y - 86) <= 17 {
                put(x, -y, if x < 0 { 6 } else { 3 });
            }
        }
    }
}

// ------------------------------------------------------------------ campi

/// Lato del disegno dei campi e fotogrammi per ciascuno.
pub const FIELD_FRAMES: i32 = 8;
pub const FIELD_W: i32 = 32;
/// Parte in piedi (24 pixel) sopra il rombo del suolo (16).
pub const FIELD_H: i32 = 40;

/// Atlante animato dei campi sulle caselle: una riga per tipo (fiamme,
/// ghiaccio, bruma, miasma, suolo sacro, rovi), in RGBA normale. Le prime
/// otto colonne sono il suolo, le altre otto quello che sta in piedi.
pub fn field_atlas() -> (i32, i32, Vec<u8>) {
    let (w, h) = (FIELD_W * FIELD_FRAMES * 2, FIELD_H * 6);
    let mut cv = Canvas::new(w, h);
    for kind in 0..6 {
        for f in 0..FIELD_FRAMES {
            for part in 0..2 {
                let ox = (f + part * FIELD_FRAMES) * FIELD_W;
                field_cell(&mut cv, ox, kind * FIELD_H, kind, f, part == 1);
            }
        }
    }
    (w, h, cv.px)
}

fn field_cell(cv: &mut Canvas, ox: i32, oy: i32, kind: i32, f: i32, standing: bool) {
    let c = p2(ox as f32 + 15.5, oy as f32 + 31.5);
    let tau = std::f32::consts::TAU;
    let ph = f as f32 / FIELD_FRAMES as f32 * tau;
    // Rumore che si ripete ogni giro di fotogrammi.
    let loop_noise = |x: f32, y: f32| noise(x + ph.cos() * 1.2, y + ph.sin() * 1.2, 3.0);
    let mut cell = Canvas::new(FIELD_W, FIELD_H);
    let ground = |cell: &mut Canvas, pick: &dyn Fn(i32, i32, f32) -> Option<(Rgb, f32)>| {
        for y in 24..40 {
            for x in 0..32 {
                let (a, b) = ((x as f32 - 15.5) / 16.0, (y as f32 - 31.5) / 8.0);
                let e = 1.0 - a.abs() - b.abs();
                if e >= 0.0
                    && let Some((c, al)) = pick(x, y, e)
                {
                    let i = ((y * FIELD_W + x) * 4) as usize;
                    cell.px[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], (al * 255.0) as u8]);
                }
            }
        }
    };
    let c0 = p2(c.x - ox as f32, c.y - oy as f32);
    let _ = oy;
    match (kind, standing) {
        (0, false) => ground(&mut cell, &|x, y, e| {
            let n = loop_noise(x as f32 / 4.0, y as f32 / 2.5);
            let v = n * 0.8 + e * 0.9 + (bayer(x, y) - 0.5) * 0.25;
            (v > 0.62).then(|| {
                let i = ((v - 0.62) * 7.0) as usize;
                (Hue::Fire.col(i.min(4)), if i == 0 { 0.7 } else { 0.92 })
            })
        }),
        (0, true) => {
            // Cinque lingue di fuoco che ondeggiano, ognuna con la sua fase.
            let mut v = vec![0.0f32; (FIELD_W * FIELD_H) as usize];
            for (i, (dx, dy, tall)) in [
                (-9.0, 0.0, 13.0),
                (-3.5, -3.5, 17.0),
                (2.5, 2.0, 21.0),
                (8.5, -1.0, 15.0),
                (-5.0, 4.5, 11.0),
            ]
            .into_iter()
            .enumerate()
            {
                let o = i as f32 * 1.9;
                let tall: f32 = tall * (0.82 + 0.2 * (ph + o).sin());
                for j in 0..tall as i32 {
                    let u = j as f32 / tall;
                    let x = c0.x + dx + (ph + o + u * 3.4).sin() * 2.6 * u;
                    let y = c0.y + dy - j as f32;
                    let r = 4.4 * (1.0 - u) + 0.9;
                    for yy in (y - r) as i32..=(y + r) as i32 {
                        for xx in (x - r) as i32..=(x + r) as i32 {
                            if (0..FIELD_W).contains(&xx) && (0..FIELD_H).contains(&yy) {
                                let d =
                                    ((xx as f32 - x).powi(2) + (yy as f32 - y).powi(2)) / (r * r);
                                if d < 1.0 {
                                    v[(yy * FIELD_W + xx) as usize] += (1.0 - d) * 0.3;
                                }
                            }
                        }
                    }
                }
            }
            for y in 0..FIELD_H {
                for x in 0..FIELD_W {
                    let i = v[(y * FIELD_W + x) as usize] * 4.4 + (bayer(x, y) - 0.5) * 0.7;
                    if i > 0.9 {
                        cell.put(x, y, Hue::Fire.col((i as usize).min(6)));
                    }
                }
            }
        }
        (1, false) => ground(&mut cell, &|x, y, e| {
            // Lastra: vene fisse, riflesso che scorre in diagonale.
            let vein = noise(x as f32 / 3.0, y as f32 / 1.6, 1.0);
            let shine = ((x + y * 2 - f * 8).rem_euclid(64)) < 5;
            let i = if e < 0.07 {
                5
            } else if shine || (vein - 0.5).abs() < 0.035 {
                6
            } else {
                3 + (vein > 0.55) as usize
            };
            Some((Hue::Ice.col(i), if shine { 0.95 } else { 0.82 }))
        }),
        (2, _) | (3, _) => {
            let h = if kind == 2 { Hue::Smoke } else { Hue::Poison };
            // Banchi bassi: un campo di gocce che gira su sé stesso.
            let mut v = vec![0.0f32; (FIELD_W * FIELD_H) as usize];
            let n = if standing { 5 } else { 7 };
            for i in 0..n {
                let a = i as f32 / n as f32 * tau + ph / if standing { 1.0 } else { -1.0 };
                let r = 6.0 + (i % 3) as f32 * 1.6;
                let up = if standing {
                    5.0 + (i % 3) as f32 * 4.0 + (ph + i as f32).sin()
                } else {
                    0.0
                };
                let q = c0.add(a.cos() * r, a.sin() * r * 0.45 - up);
                let rad = if standing { 6.5 } else { 7.5 };
                for y in 0..FIELD_H {
                    for x in 0..FIELD_W {
                        let d = ((x as f32 - q.x).powi(2) + ((y as f32 - q.y) * 1.5).powi(2))
                            / (rad * rad);
                        if d < 1.0 {
                            v[(y * FIELD_W + x) as usize] += (1.0 - d).powi(2) * 0.7;
                        }
                    }
                }
            }
            for y in 1..FIELD_H - 1 {
                for x in 1..FIELD_W - 1 {
                    let i = (y * FIELD_W + x) as usize;
                    // Metà dei pixel: si vede l'unità che c'è dentro.
                    let keep = if standing { 0.5 } else { 0.85 };
                    if v[i] > 0.25 + bayer(x, y) * 0.35 && bayer(x + 1, y + 2) < keep {
                        let slope = v[i + FIELD_W as usize + 1] - v[i - FIELD_W as usize - 1];
                        let base = if kind == 2 { 4.6 } else { 2.6 };
                        cell.put(x, y, h.col((base + slope * 7.0).clamp(1.0, 6.0) as usize));
                    }
                }
            }
            if kind == 3 && standing {
                for i in 0..3 {
                    let k = (f as f32 / FIELD_FRAMES as f32 + i as f32 / 3.0).fract();
                    let q = c0.add(-8.0 + i as f32 * 8.0, -3.0 - k * 18.0);
                    cell.ring(q, 2.0, 1.0, 1.0, h.col(if k < 0.8 { 5 } else { 2 }), |_| {
                        1.0
                    });
                }
            }
        }
        (4, false) => {
            ground(&mut cell, &|x, y, e| {
                let ring = (e - 0.42).abs() < 0.06 || e < 0.08;
                let ray = {
                    let a = (y as f32 - 31.5).atan2((x as f32 - 15.5) * 0.5);
                    (a * 4.0 + ph).sin() > 0.72 && e > 0.44
                };
                if ring {
                    Some((Hue::Holy.col(5), 0.95))
                } else if ray {
                    Some((Hue::Holy.col(4), 0.8))
                } else {
                    (bayer(x, y) < 0.42).then_some((Hue::Holy.col(3), 0.55))
                }
            });
        }
        (4, true) => {
            for i in 0..7 {
                let k = (f as f32 / FIELD_FRAMES as f32 + i as f32 * 0.37).fract();
                let q = c0.add(
                    ((i * 53) % 25) as f32 - 12.0,
                    ((i * 31) % 7) as f32 - 3.0 - k * 24.0,
                );
                let (x, y) = (q.x as i32, q.y as i32);
                let ic = if k < 0.3 {
                    6
                } else if k < 0.7 {
                    5
                } else {
                    3
                };
                cell.put(x, y, Hue::Holy.col(ic));
                if (0.2..0.6).contains(&k) {
                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                        cell.put(x + dx, y + dy, Hue::Holy.col(3));
                    }
                }
            }
        }
        (5, false) => ground(&mut cell, &|x, y, e| {
            let n = noise(x as f32 / 3.2, y as f32 / 1.8, 8.0);
            (n > 0.52 && e > 0.04).then(|| {
                let i = 1 + ((n - 0.52) * 9.0) as usize;
                (Hue::Life.col(i.min(3)), 0.95)
            })
        }),
        (5, true) => {
            // Sarmenti spinosi che si incrociano, mossi appena dal vento.
            for i in 0..6 {
                let x0 = -12.0 + i as f32 * 4.6;
                let y0 = ((i * 5) % 9) as f32 - 4.0;
                let bend = if i % 2 == 0 { 1.0 } else { -1.0 };
                let tall = 11.0 + ((i * 7) % 6) as f32;
                for j in 0..(tall * 2.0) as i32 {
                    let u = j as f32 / (tall * 2.0);
                    let sway = (ph + i as f32).sin() * 0.7 * u;
                    let x = c0.x + x0 + bend * (u * 3.4).sin() * 5.0 + sway;
                    let y = c0.y + y0 - u * tall;
                    let (x, y) = (x as i32, y as i32);
                    cell.put(x, y, Hue::Life.col(2));
                    cell.put(x + 1, y, Hue::Life.col(1));
                    if j % 6 == 2 {
                        cell.put(x - 1, y - 1, Hue::Life.col(4));
                    }
                    if j % 6 == 5 {
                        cell.put(x + 2, y - 1, Hue::Blood.col(4));
                    }
                }
            }
        }
        _ => {}
    }
    for y in 0..FIELD_H {
        for x in 0..FIELD_W {
            let s = ((y * FIELD_W + x) * 4) as usize;
            let d = (((oy + y) * cv.w + ox + x) * 4) as usize;
            cv.px[d..d + 4].copy_from_slice(&cell.px[s..s + 4]);
        }
    }
}
