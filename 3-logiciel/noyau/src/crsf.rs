//! CRSF : liaison avec le récepteur radio ExpressLRS (voies de commande et télémétrie).
pub fn crc8(d: &[u8]) -> u8 {
    let mut c = 0u8;
    for b in d {
        c ^= *b;
        for _ in 0..8 {
            c = if c & 0x80 != 0 { (c << 1) ^ 0xD5 } else { c << 1 }
        }
    }
    c
}
pub struct Lecteur {
    t: [u8; 64],
    n: usize,
}
impl Default for Lecteur {
    fn default() -> Self {
        Lecteur { t: [0; 64], n: 0 }
    }
}
impl Lecteur {
    /// Ajoute un octet ; rend les 16 voies (0..2047) quand une trame complète et valide est arrivée.
    pub fn octet(&mut self, b: u8) -> Option<[u16; 16]> {
        if self.n == 0 && b != 0xC8 {
            return None;
        }
        self.t[self.n] = b;
        self.n += 1;
        if self.n == 2 && !(2..=62).contains(&b) {
            self.n = 0;
            return None;
        }
        if self.n < 2 || self.n < self.t[1] as usize + 2 {
            return None;
        }
        let fin = self.n;
        self.n = 0;
        if crc8(&self.t[2..fin - 1]) != self.t[fin - 1] || self.t[2] != 0x16 || fin != 26 {
            return None;
        }
        let mut v = [0u16; 16];
        let (mut acc, mut nb, mut i) = (0u32, 0, 0);
        for o in &self.t[3..25] {
            acc |= (*o as u32) << nb;
            nb += 8;
            if nb >= 11 {
                v[i] = (acc & 0x7FF) as u16;
                acc >>= 11;
                nb -= 11;
                i += 1
            }
        }
        Some(v)
    }
}
/// Voie brute (172..1811, milieu 992) -> -1..+1.
pub fn normalise(v: u16) -> f32 {
    crate::maths::borne((v as f32 - 992.0) / 819.5, -1.0, 1.0)
}
/// Fabrique une trame de télémétrie ; rend sa longueur.
pub fn trame(genre: u8, charge: &[u8], out: &mut [u8; 64]) -> usize {
    let n = charge.len().min(60);
    out[0] = 0xC8;
    out[1] = n as u8 + 2;
    out[2] = genre;
    out[3..3 + n].copy_from_slice(&charge[..n]);
    out[3 + n] = crc8(&out[2..3 + n]);
    n + 4
}
/// Télémétrie batterie : tension (V), courant (A), consommé (mAh), reste (%).
pub fn batterie(v: f32, a: f32, mah: u32, reste: u8, out: &mut [u8; 64]) -> usize {
    let (v, a) = ((v * 10.0) as u16, (a * 10.0) as u16);
    trame(0x08, &[(v >> 8) as u8, v as u8, (a >> 8) as u8, a as u8, (mah >> 16) as u8, (mah >> 8) as u8, mah as u8, reste], out)
}
#[cfg(test)]
mod essais {
    use super::*;
    #[test]
    fn crc_de_reference() {
        assert_eq!(crc8(b"123456789"), 0xBC)
    }
    #[test]
    fn lit_ses_seize_voies_malgre_le_bruit() {
        let v: [u16; 16] = core::array::from_fn(|i| 172 + 100 * i as u16);
        let mut p = [0u8; 22];
        let mut bit = 0;
        for x in v {
            for k in 0..11 {
                if x >> k & 1 == 1 {
                    p[bit / 8] |= 1 << (bit % 8)
                }
                bit += 1
            }
        }
        let mut t = [0u8; 64];
        let n = trame(0x16, &p, &mut t);
        let mut l = Lecteur::default();
        let mut lu = None;
        for b in [0x12, 0xC8, 0x01, 0x55].iter().chain(&t[..n]) {
            if let Some(x) = l.octet(*b) {
                lu = Some(x)
            }
        }
        assert_eq!(lu, Some(v));
        t[7] ^= 0x10;
        for b in &t[..n] {
            assert_eq!(l.octet(*b), None)
        }
    }
}
