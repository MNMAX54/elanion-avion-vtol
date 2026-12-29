//! Courant et réserve estimés à partir des commandes moteur (à recaler avec le chargeur : `Reglages::conso`).
use crate::{maths::borne, reglages::Reglages};
#[derive(Clone, Copy, Default)]
pub struct Batterie {
    pub courant: f32,
    pub mah: f32,
    /// tension à vide estimée : la vraie jauge, insensible à l'appel de courant
    pub vide: f32,
    reste: f32,
}
impl Batterie {
    pub fn avance(&mut self, vents: &[f32; 4], prop: f32, u: f32, r: &Reglages, dt: f32) {
        if u < 5.0 {
            return;
        }
        let kv = u / r.tension_ref;
        let mut p = 6.0;
        for v in vents {
            let t = r.poussee_vent * v * v * kv * kv;
            p += t * libm::sqrtf(t) / 0.0881
        }
        let c = prop * kv;
        p += 430.0 * c * c * c;
        self.courant = r.conso * p / u;
        // une milliseconde ajoute 0,001 mAh : directement sur 5000, un f32 l'arrondit de travers et la jauge dérive de 10 à 30 %
        self.reste += self.courant * dt / 3.6;
        if self.reste > 0.5 {
            self.mah += self.reste;
            self.reste = 0.0
        }
        let v = u + r.r_pack * self.courant;
        self.vide += (v - self.vide) * if self.vide < 1.0 { 1.0 } else { borne(dt / 2.5, 0.0, 1.0) }
    }
}
