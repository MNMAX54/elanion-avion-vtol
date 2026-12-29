//! Où est l'avion, à quelle vitesse : accéléromètre (rapide) + capteur optique (très précis près du sol) + GPS (partout).
use crate::{flux::Flux, gps::Local, maths::*};
const HIST: usize = 8;
#[derive(Clone, Copy, Default)]
pub struct Position {
    /// position (m) et vitesse (m/s), nord et est, depuis le point de départ
    pub p: [f32; 2],
    pub v: [f32; 2],
    /// défaut de l'accéléromètre, dans les axes avion à plat
    b: [f32; 2],
    /// écart entre la position tenue à l'optique et celle du GPS : absorbe les errements du GPS sans faire bouger l'avion
    dec: [f32; 2],
    hist: [[f32; 4]; HIST],
    i: usize,
    t_h: f32,
    pub age_flux: f32,
    pub age_gps: f32,
    pub cap_ok: bool,
    rejets: u32,
    h: f32,
    /// secondes pendant lesquelles la vitesse du GPS contredit l'optique (eau, herbe qui bouge)
    doute: f32,
}
impl Position {
    pub fn neuve() -> Self {
        Position { age_flux: 9.0, age_gps: 9.0, ..Default::default() }
    }
    pub fn depart(&mut self) {
        self.p = [0.0; 2];
        self.v = [0.0; 2];
        self.dec = [0.0; 2];
        self.hist = [[0.0; 4]; HIST]
    }
    pub fn optique(&self) -> bool {
        self.age_flux < 0.3
    }
    pub fn gps(&self) -> bool {
        self.age_gps < 0.6 && self.cap_ok
    }
    pub fn ok(&self) -> bool {
        self.optique() || self.gps()
    }
    pub fn distance(&self) -> f32 {
        libm::sqrtf(self.p[0] * self.p[0] + self.p[1] * self.p[1])
    }
    pub fn avance(&mut self, q: Quat, acc: V3, dt: f32) {
        let a = q.tourne(acc);
        let (s, c) = libm::sincosf(q.lacet());
        let b = [c * self.b[0] - s * self.b[1], s * self.b[0] + c * self.b[1]];
        for (i, x) in [a.x, a.y].iter().enumerate() {
            let x = borne(x - b[i], -25.0, 25.0);
            self.p[i] += self.v[i] * dt;
            self.v[i] += x * dt;
            if !self.ok() {
                self.v[i] *= 1.0 - 0.3 * dt
            }
        }
        self.age_flux += dt;
        self.age_gps += dt;
        self.t_h += dt;
        if self.t_h >= 0.02 {
            self.t_h = 0.0;
            self.i = (self.i + 1) % HIST;
            self.hist[self.i] = [self.p[0], self.p[1], self.v[0], self.v[1]]
        }
    }
    fn corrige_v(&mut self, e: [f32; 2], k: f32, kb: f32, cap: f32) {
        let (s, c) = libm::sincosf(cap);
        for i in 0..2 {
            self.v[i] += k * e[i]
        }
        self.b[0] = borne(self.b[0] - kb * (c * e[0] + s * e[1]), -0.8, 0.8);
        self.b[1] = borne(self.b[1] - kb * (-s * e[0] + c * e[1]), -0.8, 0.8)
    }
    /// `taux` : vitesse angulaire de l'avion, à retirer du défilement.
    pub fn flux(&mut self, f: &Flux, taux: V3, q: Quat) {
        let (Some(h), Some((fx, fy))) = (f.h, f.f) else { return };
        if !(0.08..11.0).contains(&h) || taux.norme() > 2.5 {
            return;
        }
        let w = q.tourne(v3(h * (fx - taux.y), h * (fy + taux.x), 0.0));
        let dt = self.age_flux.min(0.05);
        let e = [w.x - self.v[0], w.y - self.v[1]];
        if self.doute > 2.0 && self.gps() {
            // on ne la croit plus, jusqu'à ce qu'elle redise la même vitesse que le GPS pendant 1 s
            self.doute = if e[0].abs() + e[1].abs() < 0.4 { self.doute - 0.01 } else { 3.0 };
            return;
        }
        if e[0].abs() + e[1].abs() > 2.5 && self.optique() && self.rejets < 25 {
            self.rejets += 1;
            return;
        }
        self.rejets = 0;
        self.age_flux = 0.0;
        self.h = h;
        // plus on est haut, plus une rotation mal retirée ressemble à un déplacement : on fait moins confiance à l'optique
        let conf = 1.0 / (1.0 + (h / 4.5) * (h / 4.5)) / (1.0 + 0.5 * h * libm::sqrtf(taux.x * taux.x + taux.y * taux.y));
        self.corrige_v(e, 1.0 - libm::expf(-8.5 * conf * dt), 1.1 * conf * dt, q.lacet())
    }
    /// Rend le saut du GPS, s'il y en a un : le point à tenir doit se déplacer d'autant.
    pub fn recale_gps(&mut self, g: &Local, cap: f32) -> [f32; 2] {
        let mut saut = [0.0; 2];
        if !(g.prec < 5.0) || !self.cap_ok {
            return saut;
        }
        let dt = 0.1;
        self.age_gps = 0.0;
        let h = self.hist[(self.i + HIST - 5) % HIST];
        let (dn, de) = (g.vn - h[2], g.ve - h[3]);
        if self.optique() {
            self.doute =
                borne(self.doute + if dn * dn + de * de > 0.5 + 0.04 * (g.vn * g.vn + g.ve * g.ve) { dt } else { -dt }, 0.0, 3.0)
        } else if self.age_flux > 3.0 && self.doute <= 2.0 {
            self.doute = 0.0
        }
        let optique = self.optique(); // le GPS a environ 0,1 s de retard
        for (i, x) in [g.n, g.e].iter().enumerate() {
            let e = x - self.dec[i] - h[i];
            if optique {
                self.dec[i] += borne(e, -3.0, 3.0) * 0.10 * dt
            } else if e.abs() > 8.0 {
                self.p[i] += e;
                saut[i] = e;
                self.hist.iter_mut().for_each(|k| k[i] += e)
            } else {
                self.p[i] += e * 0.55 * dt
            }
        }
        // près du sol l'optique suffit ; au-dessus de 4 m, la vitesse du GPS prend peu à peu le relais
        let part = if optique { borne((self.h - 4.0) / 4.0, 0.0, 1.0) } else { 1.0 };
        if part > 0.0 {
            self.corrige_v([g.vn - h[2], g.ve - h[3]], 1.6 * dt * part, 0.18 * dt * part, cap)
        }
        saut
    }
}
#[cfg(test)]
mod essais {
    use super::*;
    #[test]
    fn l_optique_absorbe_un_mauvais_horizon() {
        // accéléromètre faux de 0,2 m/s², avion immobile à 2 m : la position ne doit presque pas bouger
        let mut p = Position::neuve();
        let q = Quat::euler(0.0, 0.0, 0.7);
        for i in 0..60_000 {
            p.avance(q, v3(0.2, -0.1, -G), 0.001);
            if i % 10 == 0 {
                p.flux(&Flux { h: Some(2.0), f: Some((0.0, 0.0)) }, V3::default(), q)
            }
        }
        assert!(p.v[0].abs() + p.v[1].abs() < 0.01, "{:?}", p.v);
        let a = p.p;
        for i in 0..30_000 {
            p.avance(q, v3(0.2, -0.1, -G), 0.001);
            if i % 10 == 0 {
                p.flux(&Flux { h: Some(2.0), f: Some((0.0, 0.0)) }, V3::default(), q)
            }
        }
        assert!((p.p[0] - a[0]).abs() < 0.05 && (p.p[1] - a[1]).abs() < 0.05);
    }
    #[test]
    fn tourner_sur_place_n_est_pas_avancer() {
        let mut p = Position::neuve();
        let w = v3(0.4, -0.3, 0.0);
        for _ in 0..200 {
            p.flux(&Flux { h: Some(3.0), f: Some((w.y, -w.x)) }, w, Quat::default());
            p.age_flux = 0.01
        }
        assert!(p.v[0].abs() < 1e-3 && p.v[1].abs() < 1e-3)
    }
}
