//! Capteur optique + laser MicoAir MTF-01P (protocole Micolink, 115200 bauds, 100 Hz) : il voit le sol défiler et mesure la hauteur.
use crate::maths::*;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Brut {
    /// hauteur mesurée (m)
    pub h: Option<f32>,
    /// défilement brut (rad/s), axes du capteur
    pub f: Option<(f32, f32)>,
}
/// Défilement remis dans les axes de l'avion : x = avancer, y = aller à droite. La rotation de l'avion y est encore mêlée.
#[derive(Clone, Copy, Debug, Default)]
pub struct Flux {
    pub h: Option<f32>,
    pub f: Option<(f32, f32)>,
}
pub struct Lecteur {
    t: [u8; 72],
    n: usize,
}
impl Default for Lecteur {
    fn default() -> Self {
        Lecteur { t: [0; 72], n: 0 }
    }
}
impl Lecteur {
    pub fn octet(&mut self, b: u8) -> Option<Brut> {
        if self.n == 0 && b != 0xEF {
            return None;
        }
        self.t[self.n] = b;
        self.n += 1;
        if self.n < 6 {
            return None;
        }
        let l = self.t[5] as usize;
        if l > 64 {
            self.n = 0;
            return None;
        }
        if self.n < l + 7 {
            return None;
        }
        self.n = 0;
        let s = self.t[..l + 6].iter().fold(0u8, |a, x| a.wrapping_add(*x));
        if s != self.t[l + 6] || self.t[3] != 0x51 || l != 20 {
            return None;
        }
        let p = &self.t[6..26];
        let d = u32::from_le_bytes([p[4], p[5], p[6], p[7]]) as f32 * 1e-3;
        let i = |k: usize| i16::from_le_bytes([p[k], p[k + 1]]) as f32 * 0.01;
        Some(Brut {
            h: if p[10] == 1 && (0.01..12.5).contains(&d) { Some(d) } else { None },
            f: if p[17] == 1 && p[16] >= 40 { Some((i(12), i(14))) } else { None },
        })
    }
}
pub fn pose(n: u8, a: (f32, f32)) -> (f32, f32) {
    let (x, y) = if n & 1 == 0 { a } else { (a.1, a.0) };
    (if n & 2 == 0 { x } else { -x }, if n & 4 == 0 { y } else { -y })
}
/// Trouve tout seul dans quel sens le capteur est monté : on balance l'avion à la main au-dessus du sol pendant 10 s.
#[derive(Default)]
pub struct Etalonnage {
    e: [f32; 8],
    tot: f32,
    pub n: u32,
}
impl Etalonnage {
    pub fn ajoute(&mut self, f: (f32, f32), taux: V3) {
        let vrai = (taux.y, -taux.x);
        let p = vrai.0 * vrai.0 + vrai.1 * vrai.1;
        if p < 0.09 {
            return;
        }
        self.n += 1;
        self.tot += p;
        for k in 0..8u8 {
            let g = pose(k, f);
            let (a, b) = (g.0 - vrai.0, g.1 - vrai.1);
            self.e[k as usize] += a * a + b * b
        }
    }
    pub fn calcule(&self) -> Option<u8> {
        if self.n < 100 {
            return None;
        }
        let mut m = 0;
        for k in 1..8 {
            if self.e[k] < self.e[m] {
                m = k
            }
        }
        if self.e[m] < 0.4 * self.tot && self.e.iter().enumerate().all(|(k, x)| k == m || *x > 1.8 * self.e[m]) {
            Some(m as u8)
        } else {
            None
        }
    }
}
#[cfg(test)]
mod essais {
    use super::*;
    #[test]
    fn lit_une_trame() {
        let mut t = [0u8; 27];
        t[0] = 0xEF;
        t[1] = 0x0F;
        t[3] = 0x51;
        t[5] = 20;
        t[10..14].copy_from_slice(&1530u32.to_le_bytes());
        t[16] = 1;
        t[18..20].copy_from_slice(&(-42i16).to_le_bytes());
        t[20..22].copy_from_slice(&17i16.to_le_bytes());
        t[22] = 180;
        t[23] = 1;
        t[26] = t[..26].iter().fold(0u8, |a, x| a.wrapping_add(*x));
        let mut l = Lecteur::default();
        let mut r = None;
        for b in t {
            if let Some(x) = l.octet(b) {
                r = Some(x)
            }
        }
        let r = r.unwrap();
        assert!(
            (r.h.unwrap() - 1.53).abs() < 1e-6 && (r.f.unwrap().0 + 0.42).abs() < 1e-6 && (r.f.unwrap().1 - 0.17).abs() < 1e-6
        );
        t[12] ^= 4;
        assert!(t.iter().all(|b| l.octet(*b).is_none()));
    }
    #[test]
    fn retrouve_son_sens_de_montage() {
        for vrai in 0..8u8 {
            let mut e = Etalonnage::default();
            for i in 0..600 {
                let t = i as f32 * 0.02;
                let w = v3(libm::sinf(t * 2.0), 0.8 * libm::sinf(t * 1.3), 0.0);
                let v = (w.y, -w.x);
                let mut b = (0.0, 0.0);
                for k in 0..8 {
                    let c = pose(k, v);
                    if {
                        let r = pose(vrai, c);
                        (r.0 - v.0).abs() + (r.1 - v.1).abs() < 1e-6
                    } {
                        b = c
                    }
                }
                e.ajoute((b.0 + 0.1 * libm::sinf(t * 31.0), b.1), w)
            }
            assert_eq!(e.calcule(), Some(vrai))
        }
    }
}
