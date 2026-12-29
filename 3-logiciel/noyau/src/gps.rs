//! GPS u-blox M10 : trames UBX NAV-PVT, et configuration envoyée au démarrage.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fix {
    pub ok: bool,
    pub sats: u8,
    /// 1e-7 degré
    pub lat: i32,
    pub lon: i32,
    /// précisions (m, m/s)
    pub prec: f32,
    pub prec_v: f32,
    pub vn: f32,
    pub ve: f32,
    pub vb: f32,
}
/// Position locale (m) par rapport au point de départ.
#[derive(Clone, Copy, Debug, Default)]
pub struct Local {
    pub n: f32,
    pub e: f32,
    pub vn: f32,
    pub ve: f32,
    pub prec: f32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Depart {
    lat: i32,
    lon: i32,
    cos: f32,
    pub pris: bool,
}
impl Depart {
    pub fn prend(&mut self, f: &Fix) {
        *self =
            Depart { lat: f.lat, lon: f.lon, cos: libm::cosf(f.lat as f32 * 1e-7 * core::f32::consts::PI / 180.0), pris: true }
    }
    pub fn local(&self, f: &Fix) -> Local {
        const M: f32 = 0.011_131_95;
        Local {
            n: f.lat.wrapping_sub(self.lat) as f32 * M,
            e: f.lon.wrapping_sub(self.lon) as f32 * M * self.cos,
            vn: f.vn,
            ve: f.ve,
            prec: f.prec,
        }
    }
}
fn somme(d: &[u8]) -> (u8, u8) {
    let (mut a, mut b) = (0u8, 0u8);
    for o in d {
        a = a.wrapping_add(*o);
        b = b.wrapping_add(a)
    }
    (a, b)
}
pub struct Lecteur {
    t: [u8; 104],
    n: usize,
}
impl Default for Lecteur {
    fn default() -> Self {
        Lecteur { t: [0; 104], n: 0 }
    }
}
impl Lecteur {
    pub fn octet(&mut self, b: u8) -> Option<Fix> {
        if (self.n == 0 && b != 0xB5) || (self.n == 1 && b != 0x62) {
            self.n = (b == 0xB5) as usize;
            self.t[0] = 0xB5;
            return None;
        }
        self.t[self.n] = b;
        self.n += 1;
        if self.n < 6 {
            return None;
        }
        let l = u16::from_le_bytes([self.t[4], self.t[5]]) as usize;
        if l > 96 {
            self.n = 0;
            return None;
        }
        if self.n < l + 8 {
            return None;
        }
        self.n = 0;
        let (a, c) = somme(&self.t[2..6 + l]);
        if a != self.t[6 + l] || c != self.t[7 + l] || self.t[2] != 0x01 || self.t[3] != 0x07 || l != 92 {
            return None;
        }
        let p = &self.t[6..98];
        let i = |k: usize| i32::from_le_bytes([p[k], p[k + 1], p[k + 2], p[k + 3]]);
        Some(Fix {
            ok: p[20] == 3 && p[21] & 1 == 1,
            sats: p[23],
            lon: i(24),
            lat: i(28),
            prec: i(40) as f32 * 1e-3,
            vn: i(48) as f32 * 1e-3,
            ve: i(52) as f32 * 1e-3,
            vb: i(56) as f32 * 1e-3,
            prec_v: i(68) as f32 * 1e-3,
        })
    }
}
/// Trame UBX complète ; rend sa longueur.
pub fn trame(classe: u8, id: u8, charge: &[u8], o: &mut [u8]) -> usize {
    let l = charge.len();
    o[0] = 0xB5;
    o[1] = 0x62;
    o[2] = classe;
    o[3] = id;
    o[4] = l as u8;
    o[5] = (l >> 8) as u8;
    o[6..6 + l].copy_from_slice(charge);
    let (a, b) = somme(&o[2..6 + l]);
    o[6 + l] = a;
    o[7 + l] = b;
    l + 8
}
/// CFG-VALSET : NAV-PVT seul, 10 fois par seconde, modèle « avion », 115200 bauds.
pub fn configuration(o: &mut [u8]) -> usize {
    #[rustfmt::skip]
    const C: [u8; 40] = [0, 1, 0, 0, 0x01, 0x00, 0x21, 0x30, 100, 0, 0x07, 0x00, 0x91, 0x20, 1, 0x01, 0x00, 0x74, 0x10, 1, 0x02, 0x00, 0x74, 0x10, 0, 0x21, 0x00, 0x11, 0x20, 8, 0x01, 0x00, 0x52, 0x40, 0x00, 0xC2, 0x01, 0x00, 0, 0];
    trame(0x06, 0x8A, &C[..38], o)
}
#[cfg(test)]
mod essais {
    use super::*;
    #[test]
    fn lit_une_position() {
        let mut p = [0u8; 92];
        p[20] = 3;
        p[21] = 1;
        p[23] = 14;
        p[24..28].copy_from_slice(&61_000_000i32.to_le_bytes());
        p[28..32].copy_from_slice(&489_000_000i32.to_le_bytes());
        p[40..44].copy_from_slice(&1200u32.to_le_bytes());
        p[48..52].copy_from_slice(&(-2500i32).to_le_bytes());
        let mut t = [0u8; 110];
        let n = trame(1, 7, &p, &mut t);
        let mut l = Lecteur::default();
        let mut f = None;
        for b in [0xB5, 0x00, 0xB5].iter().chain(&t[..n]) {
            if let Some(x) = l.octet(*b) {
                f = Some(x)
            }
        }
        let f = f.unwrap();
        assert!(f.ok && f.sats == 14 && f.lat == 489_000_000 && (f.vn + 2.5).abs() < 1e-6 && (f.prec - 1.2).abs() < 1e-6);
        t[30] ^= 1;
        assert!(t[..n].iter().all(|b| l.octet(*b).is_none()));
    }
    #[test]
    fn metres_autour_du_depart() {
        let a = Fix { lat: 489_000_000, lon: 61_000_000, ..Default::default() };
        let mut d = Depart::default();
        d.prend(&a);
        let l = d.local(&Fix { lat: 489_001_000, lon: 61_001_000, ..a });
        assert!((l.n - 11.13).abs() < 0.02 && (l.e - 7.32).abs() < 0.02, "{l:?}")
    }
    #[test]
    fn configuration_coherente() {
        let mut o = [0u8; 64];
        let n = configuration(&mut o);
        assert_eq!(n, 46);
        assert_eq!((o[2], o[3], o[4]), (0x06, 0x8A, 38));
        assert_eq!(u32::from_le_bytes([o[40], o[41], o[42], o[43]]), 115_200)
    }
}
