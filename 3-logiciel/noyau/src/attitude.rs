//! Attitude : gyroscope intégré, recalé doucement sur la gravité (filtre de Mahony).
use crate::maths::*;
#[derive(Clone, Copy, Default)]
pub struct Attitude {
    pub q: Quat,
    pub biais: V3,
    pub taux: V3,
    somme: V3,
    n: u32,
    t_calme: f32,
    pub calibre: bool,
    v_prec: f32,
    acc_x: f32,
    /// Correction de l'accéléromètre (défaut du capteur + pose de travers), mesurée une fois avion bien à plat, gardée en mémoire.
    pub horizon: V3,
    moy_acc: V3,
}
impl Attitude {
    /// Au sol, moteurs coupés : mesure le biais du gyroscope pendant 2 s d'immobilité complète.
    pub fn calibre_sol(&mut self, gyro: V3, acc_brute: V3, dt: f32) {
        self.moy_acc = self.moy_acc + (acc_brute - self.moy_acc) * if self.moy_acc.norme() < 1.0 { 1.0 } else { alpha(0.4, dt) };
        if self.calibre {
            return;
        }
        let acc = acc_brute - self.horizon;
        if (gyro - self.biais_brut()).norme() > 0.12 || (acc.norme() - G).abs() > 1.2 {
            self.somme = V3::default();
            self.n = 0;
            self.t_calme = 0.0;
            if gyro.norme() > 0.35 {
                return;
            }
        }
        self.somme += gyro;
        self.n += 1;
        self.t_calme += dt;
        if self.t_calme >= 2.0 {
            let b = self.somme * (1.0 / self.n as f32);
            self.t_calme = 0.0;
            if b.norme() > 0.05 {
                // un gyro au repos se trompe de moins de 2 °/s : là, l'avion tourne lentement dans les mains
                self.somme = V3::default();
                self.n = 0;
                return;
            }
            self.biais = b;
            self.calibre = true;
            let a = -acc;
            self.q = Quat::euler(libm::atan2f(a.y, a.z), libm::atan2f(-a.x, libm::sqrtf(a.y * a.y + a.z * a.z)), 0.0);
        }
    }
    /// « Calibrage de l'horizon » : avion posé sur une table de niveau, renvoie la correction à enregistrer.
    pub fn calibre_horizon(&mut self) -> Option<V3> {
        let h = self.moy_acc - v3(0.0, 0.0, -G);
        if self.calibre && h.norme() < 1.6 {
            self.horizon = h;
            self.calibre = false;
            self.n = 0;
            self.somme = V3::default();
            self.t_calme = 0.0;
            Some(h)
        } else {
            None
        }
    }
    fn biais_brut(&self) -> V3 {
        if self.n > 0 {
            self.somme * (1.0 / self.n as f32)
        } else {
            V3::default()
        }
    }
    /// `v_air` : vitesse air si l'avion vole sur son aile, sinon 0 (sert à retirer la force centrifuge des virages).
    /// `confiance` (0..1) : poids de l'accéléromètre, réduit quand l'avion accélère ou freine fort.
    pub fn avance(&mut self, gyro: V3, acc: V3, v_air: f32, confiance: f32, dt: f32) {
        let acc = acc - self.horizon;
        let w = gyro - self.biais;
        self.taux = self.taux + (w - self.taux) * alpha(90.0, dt);
        self.acc_x += (borne((v_air - self.v_prec) / dt, -8.0, 8.0) - self.acc_x) * alpha(0.8, dt);
        self.v_prec = v_air;
        let vol = borne((v_air - 2.0) / 2.0, 0.0, 1.0);
        let f = acc - w.vect(v3(v_air * vol, 0.0, 0.0)) - v3(self.acc_x * vol, 0.0, 0.0);
        let n = f.norme();
        let mut corr = V3::default();
        if n > 0.7 * G && n < 1.3 * G {
            let bas_mesure = f * (-1.0 / n);
            let bas_estime = self.q.inverse().tourne(v3(0.0, 0.0, 1.0));
            let e = bas_mesure.vect(bas_estime);
            let k = 1.0 - (n / G - 1.0).abs() / 0.3;
            let k = k * confiance;
            corr = e * (0.35 * k);
            self.biais += e * (-0.010 * k * dt);
            self.biais = v3(borne(self.biais.x, -0.15, 0.15), borne(self.biais.y, -0.15, 0.15), borne(self.biais.z, -0.15, 0.15));
        }
        self.q = self.q.avance(w + corr, dt);
    }
}
#[cfg(test)]
mod essais {
    use super::*;
    #[test]
    fn retrouve_l_horizon() {
        let vrai = Quat::euler(0.2, -0.1, 0.0);
        let acc = vrai.inverse().tourne(v3(0.0, 0.0, -G));
        let mut a = Attitude { calibre: true, ..Default::default() };
        for _ in 0..30_000 {
            a.avance(V3::default(), acc, 0.0, 1.0, 0.001)
        }
        assert!((a.q.roulis() - 0.2).abs() < 0.02 && (a.q.tangage() + 0.1).abs() < 0.02, "{} {}", a.q.roulis(), a.q.tangage());
    }
    #[test]
    fn calibration_retire_le_biais() {
        let mut a = Attitude::default();
        let b = v3(0.02, -0.01, 0.03);
        for _ in 0..2100 {
            a.calibre_sol(b, v3(0.0, 0.0, -G), 0.001)
        }
        assert!(a.calibre && (a.biais - b).norme() < 1e-4);
    }
    #[test]
    fn calibrage_de_l_horizon() {
        let pose = Quat::euler(0.03, -0.02, 0.0);
        let defaut = v3(0.1, -0.15, 0.2);
        let mut a = Attitude::default();
        let acc = pose.inverse().tourne(v3(0.0, 0.0, -G)) + defaut;
        for _ in 0..4000 {
            a.calibre_sol(V3::default(), acc, 0.001)
        }
        assert!(a.calibre_horizon().is_some());
        for _ in 0..4000 {
            a.calibre_sol(V3::default(), acc, 0.001)
        }
        assert!(a.calibre && a.q.roulis().abs() < 0.002 && a.q.tangage().abs() < 0.002);
    }
    #[test]
    fn pas_de_calibration_si_on_bouge() {
        let mut a = Attitude::default();
        for i in 0..5000 {
            a.calibre_sol(v3(0.0, if i % 400 < 200 { 0.5 } else { -0.5 }, 0.0), v3(0.0, 0.0, -G), 0.001)
        }
        assert!(!a.calibre);
    }
}
