//! Conversion des octets bruts des capteurs en grandeurs physiques (formules des fiches techniques).
use crate::maths::*;
/// Centrale inertielle ICM-42688-P : 12 octets (accéléro puis gyro), gammes ±16 g et ±2000 °/s.
/// Puce posée à plat, repère X vers le nez : on passe de (avant, gauche, haut) à (avant, droite, bas).
pub fn icm42688(b: &[u8; 12]) -> (V3, V3) {
    let m = |i: usize| i16::from_be_bytes([b[2 * i], b[2 * i + 1]]) as f32;
    let (ka, kg) = (G / 2048.0, rad(1.0 / 16.4));
    (v3(m(0), -m(1), -m(2)) * ka, v3(m(3), -m(4), -m(5)) * kg)
}
/// Coefficients d'usine du baromètre BMP280.
#[derive(Clone, Copy, Default)]
pub struct Bmp280 {
    t: [i32; 3],
    p: [i64; 9],
}
impl Bmp280 {
    pub fn lit(c: &[u8; 24]) -> Self {
        let u = |i: usize| u16::from_le_bytes([c[2 * i], c[2 * i + 1]]);
        let s = |i: usize| u(i) as i16;
        let mut p = [0i64; 9];
        p[0] = u(3) as i64;
        for i in 1..9 {
            p[i] = s(3 + i) as i64
        }
        Bmp280 { t: [u(0) as i32, s(1) as i32, s(2) as i32], p }
    }
    /// Mesures brutes 20 bits -> (température °C, pression Pa).
    pub fn convertit(&self, adc_t: i32, adc_p: i32) -> (f32, f32) {
        let v1 = (((adc_t >> 3) - (self.t[0] << 1)) * self.t[1]) >> 11;
        let d = (adc_t >> 4) - self.t[0];
        let v2 = (((d * d) >> 12) * self.t[2]) >> 14;
        let tf = v1 + v2;
        let p = &self.p;
        let mut a = tf as i64 - 128_000;
        let mut b = a * a * p[5];
        b += (a * p[4]) << 17;
        b += p[3] << 35;
        a = ((a * a * p[2]) >> 8) + ((a * p[1]) << 12);
        a = (((1i64 << 47) + a) * p[0]) >> 33;
        let t = ((tf * 5 + 128) >> 8) as f32 / 100.0;
        if a == 0 {
            return (t, 0.0);
        }
        let mut q = 1_048_576 - adc_p as i64;
        q = (((q << 31) - b) * 3125) / a;
        let x = (p[8] * (q >> 13) * (q >> 13)) >> 25;
        let y = (p[7] * q) >> 19;
        (t, (((q + x + y) >> 8) + (p[6] << 4)) as f32 / 256.0)
    }
}
/// Pression (Pa) -> altitude (m) au-dessus du niveau de référence `p0`.
pub fn altitude(p: f32, p0: f32) -> f32 {
    44_330.0 * (1.0 - libm::powf(p / p0, 0.190_295))
}
/// Capteur de vitesse MS4525DO (±1 psi) : 4 octets -> pression différentielle (Pa) ; None si la mesure est périmée ou en défaut.
pub fn ms4525(b: &[u8; 4]) -> Option<f32> {
    if b[0] >> 6 != 0 {
        return None;
    }
    let c = ((b[0] as u16 & 0x3F) << 8 | b[1] as u16) as f32;
    let psi = (c - 0.1 * 16383.0) * 2.0 / (0.8 * 16383.0) - 1.0;
    if psi.abs() > 1.05 {
        None
    } else {
        Some(psi * 6894.757)
    }
}
/// Pression dynamique (Pa) -> vitesse air (m/s).
pub fn vitesse(q: f32) -> f32 {
    if q > 0.0 {
        libm::sqrtf(2.0 * q / RHO)
    } else {
        0.0
    }
}
#[cfg(test)]
mod essais {
    use super::*;
    #[test]
    fn bmp280_exemple_de_la_fiche_technique() {
        let c: [i32; 12] = [27504, 26435, -1000, 36477, -10685, 3024, 2855, 140, -7, 15500, -14600, 6000];
        let mut b = [0u8; 24];
        for (i, v) in c.iter().enumerate() {
            b[2 * i..2 * i + 2].copy_from_slice(&(*v as u16).to_le_bytes())
        }
        let (t, p) = Bmp280::lit(&b).convertit(519_888, 415_148);
        assert!((t - 25.08).abs() < 0.01 && (p - 100_653.27).abs() < 1.0, "{t} {p}");
    }
    #[test]
    fn pitot_au_repos() {
        let c = 8192u16;
        let p = ms4525(&[(c >> 8) as u8, c as u8, 0, 0]).unwrap();
        assert!(p.abs() < 1.0, "{p}");
        assert_eq!(ms4525(&[0x80, 0, 0, 0]), None)
    }
    #[test]
    fn icm_a_plat() {
        let mut b = [0u8; 12];
        b[4..6].copy_from_slice(&2048i16.to_be_bytes());
        let (a, g) = icm42688(&b);
        assert!((a.z + G).abs() < 1e-3 && g.norme() == 0.0)
    }
    #[test]
    fn altitude_plausible() {
        assert!((altitude(100_129.0, 101_325.0) - 100.0).abs() < 1.0)
    }
}
