//! Vecteurs, quaternions et petites fonctions, sans allocation.
use core::ops::{Add, AddAssign, Mul, Neg, Sub};
pub const G: f32 = 9.806_65;
pub const RHO: f32 = 1.225;
#[inline]
pub fn rad(d: f32) -> f32 {
    d * (core::f32::consts::PI / 180.0)
}
#[inline]
pub fn deg(r: f32) -> f32 {
    r * (180.0 / core::f32::consts::PI)
}
/// Borne x ; une valeur non finie (capteur fou) rend la borne basse, jamais un NaN.
#[inline]
pub fn borne(x: f32, a: f32, b: f32) -> f32 {
    if x > a {
        if x < b {
            x
        } else {
            b
        }
    } else {
        a
    }
}
/// Avance `x` vers `cible` sans dépasser `pas`.
#[inline]
pub fn rampe(x: f32, cible: f32, pas: f32) -> f32 {
    x + borne(cible - x, -pas, pas)
}
/// Ramène un angle dans ]-pi, pi].
pub fn enroule(a: f32) -> f32 {
    use core::f32::consts::PI;
    let mut r = libm::fmodf(a + PI, 2.0 * PI);
    if r < 0.0 {
        r += 2.0 * PI
    }
    r - PI
}
/// Coefficient d'un filtre passe-bas du premier ordre.
#[inline]
pub fn alpha(freq: f32, dt: f32) -> f32 {
    let w = 2.0 * core::f32::consts::PI * freq * dt;
    w / (1.0 + w)
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
pub const fn v3(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}
impl V3 {
    pub fn point(self, o: V3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn vect(self, o: V3) -> V3 {
        v3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }
    pub fn norme(self) -> f32 {
        libm::sqrtf(self.point(self))
    }
    pub fn fois(self, o: V3) -> V3 {
        v3(self.x * o.x, self.y * o.y, self.z * o.z)
    }
    pub fn fini(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }
}
impl Add for V3 {
    type Output = V3;
    fn add(self, o: V3) -> V3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl Sub for V3 {
    type Output = V3;
    fn sub(self, o: V3) -> V3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Mul<f32> for V3 {
    type Output = V3;
    fn mul(self, k: f32) -> V3 {
        v3(self.x * k, self.y * k, self.z * k)
    }
}
impl Neg for V3 {
    type Output = V3;
    fn neg(self) -> V3 {
        self * -1.0
    }
}
impl AddAssign for V3 {
    fn add_assign(&mut self, o: V3) {
        *self = *self + o
    }
}

/// Rotation avion -> monde (nord, est, bas).
#[derive(Clone, Copy, Debug)]
pub struct Quat {
    pub w: f32,
    pub v: V3,
}
impl Default for Quat {
    fn default() -> Self {
        Quat { w: 1.0, v: V3::default() }
    }
}
impl Quat {
    pub fn euler(r: f32, t: f32, l: f32) -> Quat {
        let (sr, cr) = libm::sincosf(r / 2.0);
        let (st, ct) = libm::sincosf(t / 2.0);
        let (sl, cl) = libm::sincosf(l / 2.0);
        Quat {
            w: cr * ct * cl + sr * st * sl,
            v: v3(sr * ct * cl - cr * st * sl, cr * st * cl + sr * ct * sl, cr * ct * sl - sr * st * cl),
        }
    }
    pub fn tourne(self, a: V3) -> V3 {
        let t = self.v.vect(a) * 2.0;
        a + t * self.w + self.v.vect(t)
    }
    pub fn fois(self, o: Quat) -> Quat {
        Quat { w: self.w * o.w - self.v.point(o.v), v: o.v * self.w + self.v * o.w + self.v.vect(o.v) }
    }
    /// Tourne l'estimation autour de la verticale (recalage de cap) sans toucher à l'horizon.
    pub fn pivote(self, a: f32) -> Quat {
        let (s, c) = libm::sincosf(a / 2.0);
        Quat { w: c, v: v3(0.0, 0.0, s) }.fois(self)
    }
    pub fn inverse(self) -> Quat {
        Quat { w: self.w, v: -self.v }
    }
    /// Rotation d'un vecteur angle (rad), et l'inverse : exactes, donc sans fuite quand on les répète 1000 fois par seconde.
    pub fn rotation(e: V3) -> Quat {
        let n = e.norme();
        let (s, c) = libm::sincosf(n / 2.0);
        Quat { w: c, v: e * if n > 1e-4 { s / n } else { 0.5 } }
    }
    pub fn angles(self) -> V3 {
        let (w, v) = if self.w < 0.0 { (-self.w, -self.v) } else { (self.w, self.v) };
        let n = v.norme();
        v * if n > 1e-4 { 2.0 * libm::atan2f(n, w) / n } else { 2.0 }
    }
    /// Intègre une vitesse de rotation exprimée dans le repère avion.
    pub fn avance(self, w: V3, dt: f32) -> Quat {
        let h = w * (dt * 0.5);
        let q = Quat { w: self.w - self.v.point(h), v: self.v + h * self.w + self.v.vect(h) };
        let n = libm::sqrtf(q.w * q.w + q.v.point(q.v));
        if n > 0.5 && n.is_finite() {
            Quat { w: q.w / n, v: q.v * (1.0 / n) }
        } else {
            Quat::default()
        }
    }
    pub fn roulis(self) -> f32 {
        libm::atan2f(2.0 * (self.w * self.v.x + self.v.y * self.v.z), 1.0 - 2.0 * (self.v.x * self.v.x + self.v.y * self.v.y))
    }
    pub fn tangage(self) -> f32 {
        libm::asinf(borne(2.0 * (self.w * self.v.y - self.v.z * self.v.x), -1.0, 1.0))
    }
    pub fn lacet(self) -> f32 {
        libm::atan2f(2.0 * (self.w * self.v.z + self.v.x * self.v.y), 1.0 - 2.0 * (self.v.y * self.v.y + self.v.z * self.v.z))
    }
}
#[cfg(test)]
mod essais {
    use super::*;
    #[test]
    fn aller_retour_euler() {
        let q = Quat::euler(0.3, -0.4, 2.1);
        assert!((q.roulis() - 0.3).abs() < 1e-5 && (q.tangage() + 0.4).abs() < 1e-5 && (q.lacet() - 2.1).abs() < 1e-5)
    }
    #[test]
    fn rotation_inverse() {
        let q = Quat::euler(0.3, -0.4, 2.1);
        let a = v3(1.0, 2.0, 3.0);
        assert!((q.inverse().tourne(q.tourne(a)) - a).norme() < 1e-5)
    }
    #[test]
    fn vecteur_angle_aller_retour() {
        for e in [v3(0.3, -0.2, 0.1), v3(0.0, 0.0, 0.0), v3(1e-5, 0.0, 0.0), v3(2.0, 1.0, -1.5)] {
            assert!((Quat::rotation(e).angles() - e).norme() < 1e-5)
        }
    }
    #[test]
    fn borne_refuse_nan() {
        assert_eq!(borne(f32::NAN, -1.0, 1.0), -1.0)
    }
    #[test]
    fn pivoter_ne_change_que_le_cap() {
        let q = Quat::euler(0.3, -0.2, 1.0).pivote(0.5);
        assert!((q.roulis() - 0.3).abs() < 1e-5 && (q.tangage() + 0.2).abs() < 1e-5 && (q.lacet() - 1.5).abs() < 1e-5)
    }
    #[test]
    fn cabrer_leve_le_nez() {
        let v = Quat::euler(0.0, 0.2, 0.0).tourne(v3(1.0, 0.0, 0.0));
        assert!(v.z < 0.0)
    }
}
