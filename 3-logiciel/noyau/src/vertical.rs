//! Altitude et vitesse verticale : accéléromètre (rapide) + baromètre (sans dérive).
use crate::maths::*;
#[derive(Clone, Copy, Default)]
pub struct Vertical {
    pub alt: f32,
    pub vz: f32,
    biais: f32,
    pret: bool,
    /// altitude du sol sous l'avion, apprise avec le laser
    sol: f32,
    pub age_laser: f32,
    pub hauteur: f32,
    sauts: u32,
    /// secondes depuis la dernière mesure crédible du baromètre
    pub age_baro: f32,
    /// écart entre le baromètre et l'altitude tenue au laser : il s'efface doucement quand le laser ne voit plus le sol
    ecart: f32,
    /// baromètre et altitude estimée, moyennés sur 2 s : s'ils ne bougent plus ensemble, le laser est bouché
    b_lent: f32,
    a_lent: f32,
    t_doute: f32,
    pub laser_mort: bool,
}
impl Vertical {
    pub fn avance(&mut self, q: Quat, acc: V3, dt: f32) {
        let a = -(q.tourne(acc).z + G) - self.biais; // accélération vers le haut
        let a = borne(a, -40.0, 40.0);
        self.alt += self.vz * dt + 0.5 * a * dt * dt;
        self.vz += a * dt;
        self.age_laser += dt;
        self.age_baro += dt;
    }
    pub fn laser_ok(&self) -> bool {
        self.age_laser < 0.25 && self.pret && self.sauts < 1000
    }
    /// Hauteur au laser (m), déjà redressée. Précise au centimètre : elle tient l'altitude, le baromètre ne fait plus que suivre.
    pub fn recale_laser(&mut self, h: f32) {
        if !self.pret || self.laser_mort {
            return;
        }
        let dt = self.age_laser.min(0.05);
        if self.age_laser > 0.25 {
            self.sol = self.alt - h
        }
        self.age_laser = 0.0;
        self.hauteur = h;
        let e = h + self.sol - self.alt;
        if e.abs() > 0.45 {
            self.sauts += 1;
            // posé, le laser est à 9 cm du sol : moins de 8 cm, c'est une saleté ; entre 8 et 30 cm, ce peut être un obstacle
            if self.sauts > 8 && h < 0.3 && (h < 0.08 || e < -1.5) {
                return self.condamne_laser(); // tout à coup à 30 cm du sol : saleté sur le capteur
            }
            if self.sauts > 8 {
                self.sol = self.alt - h;
                self.sauts = 0
            }
            return;
        }
        self.sauts = 0; // une marche, un buisson : c'est le sol qui a changé, pas l'avion
        self.alt += 9.0 * e * dt;
        self.vz += 22.0 * e * dt;
        self.biais = borne(self.biais - 6.0 * e * dt, -1.5, 1.5)
    }
    fn condamne_laser(&mut self) {
        self.laser_mort = true; // jusqu'au prochain posé
        self.age_laser = 9.0
    }
    /// Écart anormal entre le baromètre et l'altitude tenue.
    pub fn louche(&self) -> bool {
        self.age_baro > 1.0 || self.ecart.abs() > 25.0 || self.laser_mort
    }
    /// Baromètre muet et sol hors de vue : la vitesse verticale du GPS empêche de dériver.
    pub fn recale_gps(&mut self, vz: f32) {
        if self.age_baro > 0.5 && !self.laser_ok() && vz.is_finite() {
            let e = borne(vz - self.vz, -4.0, 4.0);
            self.vz += 0.12 * e;
            self.biais = borne(self.biais - 0.02 * e, -1.5, 1.5)
        }
    }
    pub fn recale(&mut self, baro: f32, dt: f32) {
        if !baro.is_finite() {
            return;
        }
        if !self.pret {
            self.alt = baro;
            (self.b_lent, self.a_lent) = (baro, baro);
            self.age_baro = 0.0;
            self.pret = true;
            return;
        }
        if self.age_baro > 1.0 {
            // il revient après un silence : on garde notre altitude, l'écart s'effacera doucement
            self.ecart = baro - self.alt;
            (self.b_lent, self.a_lent) = (baro, self.alt)
        }
        if (baro - self.ecart - self.alt).abs() > 15.0 {
            return; // saut impossible
        }
        self.age_baro = 0.0;
        self.b_lent += (baro - self.b_lent) * 0.5 * dt;
        self.a_lent += (self.alt - self.a_lent) * 0.5 * dt;
        if self.laser_ok() {
            // laser bouché : il dit « immobile » pendant que le baromètre monte ou descend
            let x = (baro - self.b_lent) - (self.alt - self.a_lent);
            // 4 m : près du sol, le souffle des hélices fait mentir le baromètre de 2 à 3 m sans que le laser y soit pour rien
            self.t_doute = if x.abs() > 4.0 && self.hauteur < 0.3 { self.t_doute + dt } else { 0.0 };
            if self.t_doute > 0.6 {
                return self.condamne_laser();
            }
            self.ecart += (baro - self.alt - self.ecart) * dt;
            let e = borne(self.ecart, -2.0, 2.0) * 0.03 * dt;
            self.alt += e;
            self.sol += e;
            return;
        }
        self.ecart -= borne(self.ecart, -0.5, 0.5) * dt; // relais à 0,5 m/s au plus, sans secousse
        let e = baro - self.ecart - self.alt;
        let e = borne(e, -4.0, 4.0);
        self.alt += 2.4 * e * dt;
        self.vz += 2.2 * e * dt;
        self.biais = borne(self.biais - 0.35 * e * dt, -1.5, 1.5);
    }
}
#[cfg(test)]
mod essais {
    use super::*;
    #[test]
    fn absorbe_un_biais_d_accelerometre() {
        let mut v = Vertical::default();
        for i in 0..60_000 {
            v.avance(Quat::default(), v3(0.0, 0.0, -G - 0.3), 0.001);
            if i % 20 == 0 {
                v.recale(10.0, 0.02)
            }
        }
        assert!((v.alt - 10.0).abs() < 0.1 && v.vz.abs() < 0.05, "{} {}", v.alt, v.vz);
    }
}
