//! Mission type : décollage, transition, croisière avec virages, retour en stationnaire, atterrissage.
use crate::{Monde, Parametres};
use elanion_noyau::{maths::*, Etat, Figure, Manches};
#[derive(Debug, Clone, Copy, Default)]
pub struct Bilan {
    pub reussi: bool,
    pub etape: u8,
    pub t_transition: f32,
    pub perte_alt: f32,
    pub v_min_croisiere: f32,
    pub v_max: f32,
    pub courant_croisiere: f32,
    pub err_alt: f32,
    pub incl_max: f32,
    pub choc: f32,
    pub facteur_max: f32,
    pub energie: f32,
    pub alt_mini: f32,
    pub t: f32,
}
pub struct Mission {
    /// démonstration : un tonneau, puis la radio coupe et il rentre tout seul
    pub spectacle: bool,
    pub m: Monde,
    pub b: Bilan,
    etape: u8,
    t0: f64,
    alt0: f32,
    n: u32,
}
impl Mission {
    pub fn neuve(p: Parametres, g: u64) -> Self {
        Mission {
            spectacle: false,
            m: Monde::neuf(p, g),
            b: Bilan { alt_mini: 99.0, v_min_croisiere: 99.0, ..Default::default() },
            etape: 0,
            t0: 0.0,
            alt0: 0.0,
            n: 0,
        }
    }
    fn suivante(&mut self) {
        self.etape += 1;
        self.t0 = self.m.t;
        self.alt0 = self.m.altitude();
        self.b.etape = self.etape
    }
    /// Avance d'un pas de pilotage (20 ms) ; rend false quand c'est fini.
    pub fn pas(&mut self) -> bool {
        self.m.avance(0.02);
        let m = &mut self.m;
        let t = (m.t - self.t0) as f32;
        let h = m.altitude();
        let e = m.vol.etat;
        let b = &mut self.b;
        b.t = m.t as f32;
        b.choc = m.choc;
        b.energie = m.energie;
        b.v_max = b.v_max.max(m.v_air);
        if self.etape >= 3 && self.etape <= 8 {
            b.alt_mini = b.alt_mini.min(h);
            let i = m.q.roulis().abs().max(m.q.tangage().abs());
            if self.etape != 5 {
                b.incl_max = b.incl_max.max(i)
            }
            b.facteur_max = b.facteur_max.max(m.facteur)
        }
        if e == Etat::Desarme && self.etape > 1 && self.etape < 10 {
            return false;
        }
        match self.etape {
            0 => {
                if t > 3.0 {
                    m.manches = Manches { arme: true, ..Default::default() };
                    self.suivante()
                }
            }
            1 => {
                if t > 1.5 {
                    if e != Etat::Sol {
                        return false;
                    }
                    m.manches.gaz = 0.9;
                    self.suivante()
                }
            }
            2 => {
                if h > 15.0 {
                    m.manches.gaz = 0.5;
                    self.suivante()
                } else if t > 20.0 {
                    return false;
                }
            }
            3 => {
                if t > 3.0 {
                    m.manches.avion = true;
                    self.suivante()
                }
            }
            4 => {
                b.perte_alt = b.perte_alt.max(self.alt0 - h);
                if e == Etat::Croisiere && t > 1.0 {
                    b.t_transition = t;
                    self.suivante()
                } else if t > 25.0 {
                    return false;
                }
            }
            5 => {
                // 40 s : ligne droite, virage à droite, à gauche, montée
                m.manches.roulis = if (12.0..20.0).contains(&t) {
                    0.7
                } else if (22.0..30.0).contains(&t) {
                    -0.7
                } else {
                    0.0
                };
                m.manches.tangage = if (32.0..37.0).contains(&t) { -0.8 } else { 0.0 };
                if e != Etat::Croisiere {
                    return false;
                }
                b.v_min_croisiere = b.v_min_croisiere.min(m.v_air);
                b.perte_alt = b.perte_alt.max(self.alt0 - h);
                if (5.0..12.0).contains(&t) {
                    b.courant_croisiere += m.courant;
                    self.n += 1;
                    b.err_alt = b.err_alt.max((m.vol.vert.alt - m.vol.alt_cible).abs())
                }
                if self.spectacle {
                    m.manches.figure = if (40.0..41.0).contains(&t) { Figure::Tonneau } else { Figure::Aucune };
                    if t > 49.0 {
                        m.def.radio_coupee = true;
                        self.etape = 20;
                    }
                } else if t > 42.0 {
                    b.courant_croisiere /= self.n as f32;
                    m.manches = Manches { arme: true, gaz: 0.5, ..Default::default() };
                    self.suivante()
                }
            }
            6 => {
                if e == Etat::Stationnaire {
                    self.suivante()
                } else if t > 20.0 {
                    return false;
                }
            }
            7 => {
                if t > 3.0 {
                    m.manches.gaz = 0.0;
                    self.suivante()
                }
            }
            8 => {
                if e == Etat::Sol {
                    self.suivante()
                } else if t > 60.0 {
                    return false;
                }
            }
            20 => {
                if e == Etat::Desarme {
                    self.etape = 21;
                    self.t0 = m.t
                }
            }
            9 => {
                if t > 1.0 {
                    m.manches.arme = false;
                    self.suivante()
                }
            }
            _ => {
                b.reussi = t > 0.5 && e == Etat::Desarme && m.q.roulis().abs() < rad(12.0) && m.q.tangage().abs() < rad(12.0);
                if t > 0.5 {
                    return false;
                }
            }
        }
        !(self.m.altitude() < -0.4 || !self.m.pos.fini())
    }
    pub fn tout(mut self) -> (Bilan, Monde) {
        while self.pas() && self.m.t < 240.0 {}
        (self.b, self.m)
    }
}
