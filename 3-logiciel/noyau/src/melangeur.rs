//! Répartit une poussée et trois moments sur les quatre hélices, en respectant leurs limites.
use crate::geometrie::VENTS;
/// Sens du couple de réaction sur la cellule : +1 = lacet à droite (hélice anti-horaire vue de dessus).
pub const SENS: [f32; 4] = [1.0, 1.0, -1.0, -1.0];
pub struct Melangeur {
    inv: [[f32; 4]; 4],
}
impl Melangeur {
    pub fn neuf(k_couple: f32) -> Self {
        let mut m = [[0f32; 8]; 4];
        for i in 0..4 {
            let (x, y) = VENTS[i];
            m[0][i] = 1.0;
            m[1][i] = -y;
            m[2][i] = x;
            m[3][i] = SENS[i] * k_couple;
            m[i][4 + i] = 1.0;
        }
        for c in 0..4 {
            // Gauss-Jordan avec pivot
            let mut p = c;
            for l in c + 1..4 {
                if m[l][c].abs() > m[p][c].abs() {
                    p = l
                }
            }
            m.swap(c, p);
            let d = m[c][c];
            for v in m[c].iter_mut() {
                *v /= d
            }
            for l in 0..4 {
                if l != c {
                    let f = m[l][c];
                    for k in 0..8 {
                        m[l][k] -= f * m[c][k]
                    }
                }
            }
        }
        let mut inv = [[0f32; 4]; 4];
        for i in 0..4 {
            for j in 0..4 {
                inv[i][j] = m[i][4 + j]
            }
        }
        Melangeur { inv }
    }
    /// force (N), moments (N.m) -> poussées (N) dans [mini, maxi]. Priorité : roulis/tangage, puis poussée, puis lacet.
    pub fn repartit(&self, force: f32, m: [f32; 3], mini: f32, maxi: f32) -> [f32; 4] {
        let c = |i: usize, j: usize, v: f32| self.inv[i][j] * v;
        let mut rt = [0f32; 4];
        for i in 0..4 {
            rt[i] = c(i, 1, m[0]) + c(i, 2, m[1])
        }
        let (hi, lo) = etendue(&rt);
        let place = maxi - mini;
        if hi - lo > place {
            for v in rt.iter_mut() {
                *v *= place / (hi - lo)
            }
        }
        // le lacet prend ce qui reste : il ne doit jamais faire descendre l'avion (on lui garde quand même 15 %)
        let mut kl = 1.0f32;
        let mut t = [0f32; 4];
        for _ in 0..8 {
            for i in 0..4 {
                t[i] = rt[i] + c(i, 0, force) + kl * c(i, 3, m[2])
            }
            let (h, l) = etendue(&t);
            if (h <= maxi && l >= mini) || kl <= 0.15 {
                break;
            }
            kl = (kl * 0.75).max(0.15)
        }
        // s'il manque encore de la place, on décale la poussée moyenne plutôt que de perdre l'équilibre
        let (hi, lo) = etendue(&t);
        let d = if hi > maxi {
            maxi - hi
        } else if lo < mini {
            (mini - lo).min(maxi - hi)
        } else {
            0.0
        };
        for v in t.iter_mut() {
            *v = crate::maths::borne(*v + d, mini, maxi)
        }
        t
    }
}
fn etendue(v: &[f32; 4]) -> (f32, f32) {
    let mut h = v[0];
    let mut l = v[0];
    for x in v {
        if *x > h {
            h = *x
        }
        if *x < l {
            l = *x
        }
    }
    (h, l)
}
#[cfg(test)]
mod essais {
    use super::*;
    fn effet(t: [f32; 4]) -> [f32; 4] {
        let mut r = [0f32; 4];
        for i in 0..4 {
            let (x, y) = VENTS[i];
            r[0] += t[i];
            r[1] -= y * t[i];
            r[2] += x * t[i];
            r[3] += SENS[i] * 0.014 * t[i]
        }
        r
    }
    #[test]
    fn rend_exactement_ce_qu_on_demande() {
        let m = Melangeur::neuf(0.014);
        let r = effet(m.repartit(18.0, [0.2, -0.15, 0.02], 0.0, 10.0));
        for (a, b) in r.iter().zip([18.0, 0.2, -0.15, 0.02]) {
            assert!((a - b).abs() < 1e-4, "{r:?}")
        }
    }
    #[test]
    fn sature_sans_perdre_le_roulis() {
        let m = Melangeur::neuf(0.014);
        let t = m.repartit(40.0, [0.8, 0.0, 0.0], 0.3, 10.0);
        let r = effet(t);
        assert!((r[1] - 0.8).abs() < 0.02 && t.iter().all(|v| *v <= 10.0 && *v >= 0.3), "{t:?} {r:?}");
    }
    #[test]
    fn cabrer_pousse_devant() {
        let t = Melangeur::neuf(0.014).repartit(18.0, [0.0, 0.3, 0.0], 0.0, 10.0);
        assert!(t[0] > t[1] && t[2] > t[3])
    }
}
