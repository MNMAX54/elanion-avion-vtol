//! Boussole : étalonnage automatique (centre et sens de pose) et cap compensé en inclinaison.
use crate::maths::*;
/// Les 24 façons de poser une puce à angle droit : on choisit celle qui colle aux mouvements mesurés par le gyro.
pub fn pose(n: u8, v: V3) -> V3 {
    let a = match n / 4 {
        0 => v,
        1 => v3(v.x, -v.y, -v.z),
        2 => v3(v.z, v.y, -v.x),
        3 => v3(-v.z, v.y, v.x),
        4 => v3(v.x, v.z, -v.y),
        _ => v3(v.x, -v.z, v.y),
    };
    match n % 4 {
        0 => a,
        1 => v3(-a.y, a.x, a.z),
        2 => v3(-a.x, -a.y, a.z),
        _ => v3(a.y, -a.x, a.z),
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Boussole {
    pub centre: V3,
    pub pose: u8,
    pub faite: bool,
}
impl Boussole {
    pub fn corrige(&self, brut: V3) -> V3 {
        pose(self.pose, brut - self.centre)
    }
    /// Cap magnétique (rad) à partir du champ dans le repère avion.
    pub fn cap(q: Quat, m: V3) -> Option<f32> {
        let h = Quat::euler(q.roulis(), q.tangage(), 0.0).tourne(m);
        if h.x * h.x + h.y * h.y > 1e-6 && h.fini() {
            Some(libm::atan2f(-h.y, h.x))
        } else {
            None
        }
    }
}
pub const NB: usize = 160;
/// On fait tourner l'avion dans tous les sens pendant 30 à 40 s ; les points sont gardés quand il a assez bougé.
pub struct Etalonnage {
    pts: [(V3, Quat); NB],
    pub n: usize,
}
impl Default for Etalonnage {
    fn default() -> Self {
        Etalonnage { pts: [(V3::default(), Quat::default()); NB], n: 0 }
    }
}
impl Etalonnage {
    pub fn ajoute(&mut self, brut: V3, q: Quat) {
        if self.n >= NB || !brut.fini() {
            return;
        }
        if self.n > 0 {
            let d = self.pts[self.n - 1].1;
            let c = (d.w * q.w + d.v.point(q.v)).abs();
            if c > 0.996 {
                return;
            }
        } // moins de 10° de rotation
        self.pts[self.n] = (brut, q);
        self.n += 1
    }
    pub fn calcule(&self) -> Option<Boussole> {
        if self.n < 60 {
            return None;
        }
        let p = &self.pts[..self.n];
        let k = 1.0 / self.n as f32;
        let mut moy = V3::default();
        for (b, _) in p {
            moy += *b * k
        }
        let mut ech = 0.0;
        for (b, _) in p {
            ech += (*b - moy).norme() * k
        }
        if ech < 1e-3 {
            return None;
        }
        // sphère aux moindres carrés : 2 c.x + d = |x|²
        let mut m = [[0f32; 5]; 4];
        for (b, _) in p {
            let x = (*b - moy) * (1.0 / ech);
            let l = [2.0 * x.x, 2.0 * x.y, 2.0 * x.z, 1.0];
            let r = x.point(x);
            for i in 0..4 {
                for j in 0..4 {
                    m[i][j] += l[i] * l[j]
                }
                m[i][4] += l[i] * r
            }
        }
        for c in 0..4 {
            let mut q = c;
            for l in c + 1..4 {
                if m[l][c].abs() > m[q][c].abs() {
                    q = l
                }
            }
            m.swap(c, q);
            if m[c][c].abs() < 1e-3 {
                return None;
            }
            let d = m[c][c];
            for v in m[c].iter_mut() {
                *v /= d
            }
            for l in 0..4 {
                if l != c {
                    let f = m[l][c];
                    for j in 0..5 {
                        m[l][j] -= f * m[c][j]
                    }
                }
            }
        }
        let centre = moy + v3(m[0][4], m[1][4], m[2][4]) * ech;
        let mut ray = 0.0;
        for (b, _) in p {
            ray += (*b - centre).norme() * k
        }
        let mut err = 0.0;
        for (b, _) in p {
            let e = (*b - centre).norme() / ray - 1.0;
            err += e * e * k
        }
        if libm::sqrtf(err) > 0.15 {
            return None;
        }
        // bonne pose = celle où le champ terrestre reste fixe dans le monde pendant que l'avion tourne
        let (mut m1, mut m2, mut i1) = (f32::MAX, f32::MAX, 0u8);
        for n in 0..24u8 {
            let mut s = V3::default();
            for (b, q) in p {
                s += q.tourne(pose(n, *b - centre)) * (k / ray)
            }
            let var = 1.0 - s.point(s);
            if var < m1 {
                m2 = m1;
                m1 = var;
                i1 = n
            } else if var < m2 {
                m2 = var
            }
        }
        if m1 < 0.12 && m2 > 2.0 * m1 {
            Some(Boussole { centre, pose: i1, faite: true })
        } else {
            None
        }
    }
}
#[cfg(test)]
mod essais {
    use super::*;
    #[test]
    fn retrouve_centre_et_pose() {
        for vraie in [0u8, 5, 11, 18, 23] {
            let champ = v3(0.21, 0.0, 0.43);
            let centre = v3(0.3, -0.2, 0.12);
            let mut e = Etalonnage::default();
            // inverse de la pose : on cherche par essais le vecteur brut qui, une fois posé, donne le champ avion
            let inv = |v: V3| {
                let c = [pose(vraie, v3(1.0, 0.0, 0.0)), pose(vraie, v3(0.0, 1.0, 0.0)), pose(vraie, v3(0.0, 0.0, 1.0))];
                v3(c[0].point(v), c[1].point(v), c[2].point(v))
            };
            for i in 0..400 {
                let t = i as f32 * 0.1;
                let q = Quat::euler(1.4 * libm::sinf(t * 0.9), 1.2 * libm::sinf(t * 0.53), t * 0.7);
                let b = inv(q.inverse().tourne(champ))
                    + centre
                    + v3(libm::sinf(t * 91.0), libm::cosf(t * 77.0), libm::sinf(t * 63.0)) * 0.006;
                e.ajoute(b, q)
            }
            let r = e.calcule().expect("étalonnage");
            assert_eq!(r.pose, vraie);
            assert!((r.centre - centre).norme() < 0.02);
        }
    }
    #[test]
    fn refuse_si_on_n_a_pas_tourne() {
        let mut e = Etalonnage::default();
        for i in 0..400 {
            let q = Quat::euler(0.0, 0.0, i as f32 * 0.2);
            e.ajoute(q.inverse().tourne(v3(0.2, 0.0, 0.4)), q)
        }
        assert!(e.calcule().is_none())
    }
    #[test]
    fn cap_malgre_l_inclinaison() {
        let q = Quat::euler(0.3, -0.2, 1.1);
        let c = Boussole::cap(q, q.inverse().tourne(v3(0.2, 0.0, 0.43))).unwrap();
        assert!((c - 1.1).abs() < 1e-3)
    }
    #[test]
    fn les_24_poses_sont_des_rotations_differentes() {
        for a in 0..24u8 {
            let f = |n| [pose(n, v3(1.0, 0.0, 0.0)), pose(n, v3(0.0, 1.0, 0.0)), pose(n, v3(0.0, 0.0, 1.0))];
            let c = f(a);
            assert!((c[0].vect(c[1]) - c[2]).norme() < 1e-6, "pose {a} en miroir");
            for b in 0..a {
                assert!(f(b) != c)
            }
        }
    }
}
