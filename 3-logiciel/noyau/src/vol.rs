//! Le pilote : machine d'états, boucles de régulation, tenue de position, voltige, train et retour automatique.
//!
//! Sol -> Stationnaire <-> Transition -> Croisiere -> Retour -> Stationnaire -> Sol
use crate::{
    attitude::Attitude, batterie::Batterie, boussole::Boussole, capteurs::vitesse, flux::Flux, geometrie::*, gps, maths::*,
    melangeur::Melangeur, position::Position, reglages::Reglages, vertical::Vertical,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Etat {
    Desarme = 0,
    Sol = 1,
    Stationnaire = 2,
    Transition = 3,
    Croisiere = 4,
    Retour = 5,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Alerte {
    #[default]
    Aucune = 0,
    Calibration = 1,
    Radio = 2,
    Batterie = 3,
    Pitot = 4,
    Gaz = 5,
    Inclinaison = 6,
    TransitionRatee = 7,
    Secours = 8,
    Capteurs = 9,
    /// il rentre tout seul à son point de départ
    Maison = 10,
    /// trop bas pour la voltige : il redresse
    Plancher = 11,
    /// le pilote garde les pieds rentrés : il refuse de toucher le sol
    Pieds = 12,
    /// il n'arrive plus à tenir sa place contre le vent
    Vent = 13,
    /// pilotage manuel, presque plus assez de vitesse pour que l'aile porte
    Decrochage = 14,
}
/// Commande des pieds : l'avion s'en occupe, ou le pilote impose.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Pieds {
    #[default]
    Auto = 0,
    Rentres = 1,
    Sortis = 2,
}
/// Mode de pilotage, valable en drone comme en avion.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Mode {
    /// l'avion garde sa place, sa hauteur et une vitesse sûre ; le pilote donne la direction et les gaz
    #[default]
    Assiste = 0,
    /// comme un drone FPV en acro : les manches font tourner l'appareil, lâchés il garde son inclinaison ; gaz directs, rien ne l'arrête près du sol
    Manuel = 1,
    /// en avion il règle seul ses gaz pour voler juste au-dessus du décrochage
    Eco = 2,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Figure {
    #[default]
    Aucune = 0,
    Tonneau = 1,
    Looping = 2,
}

/// Manches de la radio, déjà normalisés.
#[derive(Clone, Copy, Debug, Default)]
pub struct Manches {
    pub roulis: f32,
    /// + = manche vers l'avant
    pub tangage: f32,
    pub lacet: f32,
    /// 0 en bas, 1 en haut
    pub gaz: f32,
    pub arme: bool,
    pub avion: bool,
    /// voltige : les manches commandent des vitesses de rotation, sans limite d'angle
    pub acro: bool,
    pub figure: Figure,
    pub pieds: Pieds,
    pub mode: Mode,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Entrees {
    pub dt: f32,
    pub gyro: V3,
    pub acc: V3,
    pub baro: Option<f32>,
    /// pression différentielle du pitot (Pa)
    pub pitot: Option<f32>,
    pub tension: f32,
    pub flux: Option<Flux>,
    pub gps: Option<gps::Fix>,
    /// champ magnétique corrigé, repère avion
    pub mag: Option<V3>,
    /// Some uniquement quand une trame vient d'arriver
    pub manches: Option<Manches>,
}
#[derive(Clone, Copy, Debug)]
pub struct Sorties {
    /// Commandes 0..1 : AV droite, AR gauche, AV gauche, AR droite
    pub vents: [f32; 4],
    pub prop: f32,
    /// Braquages (rad), positif = bord de fuite vers le bas
    pub elevon_d: f32,
    pub elevon_g: f32,
    /// 0 fermés, 1 ouverts
    pub volets: f32,
    /// 0 rentré, 1 sorti
    pub train: f32,
    pub etat: Etat,
    pub alerte: Alerte,
}

/// Manche des gaz -> puissance de l'hélice arrière. Tout en bas : moteur coupé. Le reste de la course couvre la plage utile en vol.
fn puissance(gaz: f32) -> f32 {
    if gaz < 0.03 {
        0.0
    } else {
        0.49 + 0.51 * gaz * gaz
    }
}

/// Manche plus doux autour du centre, entier en butée.
fn doux(x: f32) -> f32 {
    x * (0.55 + 0.45 * x * x)
}

#[derive(Clone, Copy, Default)]
struct Integr {
    x: f32,
    y: f32,
    z: f32,
}
pub struct Vol {
    pub r: Reglages,
    mel: Melangeur,
    pub att: Attitude,
    pub vert: Vertical,
    pub pos: Position,
    pub bat: Batterie,
    pub etat: Etat,
    pub alerte: Alerte,
    t: f32,
    m: Manches,
    age_radio: f32,
    arme_vu_bas: bool,
    pub v_air: f32,
    q_dyn: f32,
    age_pitot: f32,
    zero_pitot: f32,
    n_pitot: u32,
    tension: f32,
    t_bas: f32,
    t_critique: f32,
    i_taux: Integr,
    taux_prec: V3,
    d_filtre: V3,
    i_vz: f32,
    pub alt_cible: f32,
    pub cap: f32,
    pub volets: f32,
    fondu: f32,
    i_av: Integr,
    i_tang: f32,
    i_prop: f32,
    v_cible: f32,
    /// mode économique : vitesse moyenne, et agitation de l'air autour d'elle (m/s)
    v_lent: f32,
    pub agite: f32,
    t_cond: f32,
    t_pose: f32,
    t_secours: f32,
    prop: f32,
    force: f32,
    t_capteurs: f32,
    attend_bas: bool,
    vz_voulue: f32,
    pub alt_sol: f32,
    cabre: f32,
    // position et retour
    depart: gps::Depart,
    fix: gps::Fix,
    loc: gps::Local,
    age_fix: f32,
    n_mag: u32,
    pub pos_cible: [f32; 2],
    tenue: bool,
    i_vh: [f32; 2],
    rc_lent: f32,
    pub rentre: bool,
    /// gyro des 30 dernières ms : le capteur optique répond avec ce retard
    taux_ret: [V3; 3],
    /// vent estimé en vol d'avion (m/s, vers le nord et vers l'est)
    pub vent: [f32; 2],
    acc_z: f32,
    pose_maison: bool,
    // voltige
    figure: Figure,
    fig_prec: Figure,
    phase: u8,
    angle: f32,
    t_fig: f32,
    t_plancher: f32,
    t_lent: f32,
    // train
    train_ordre: bool,
    pub train: f32,
    /// après un vol d'avion, les gaz ne commandent la montée qu'une fois repassés au milieu
    gaz_libres: bool,
    compense: f32,
    t_vent: f32,
    // capteurs qui mentent
    imu_prec: (V3, V3),
    n_fige: u32,
    t_chute: f32,
    t_aveugle: f32,
    /// poussée qui le tient en l'air, apprise en stationnaire
    f_moy: f32,
    /// altitude vraiment atteinte en avion, abaissée seulement par une descente demandée
    alt_due: f32,
    t_plat: f32,
    /// pilotage manuel : inclinaison à garder, et s'il est actif en drone
    q_voulu: Quat,
    libre: bool,
    fpv: bool,
}
impl Default for Vol {
    fn default() -> Self {
        Self::neuf(Reglages::DEFAUT)
    }
}

impl Vol {
    pub fn neuf(r: Reglages) -> Self {
        Vol {
            mel: Melangeur::neuf(r.k_couple),
            r,
            att: Attitude::default(),
            vert: Vertical::default(),
            pos: Position::neuve(),
            bat: Batterie::default(),
            etat: Etat::Desarme,
            alerte: Alerte::Calibration,
            t: 0.0,
            m: Manches::default(),
            age_radio: 9.0,
            arme_vu_bas: false,
            v_air: 0.0,
            q_dyn: 0.0,
            age_pitot: 9.0,
            zero_pitot: 0.0,
            n_pitot: 0,
            tension: 0.0,
            t_bas: 0.0,
            t_critique: 0.0,
            i_taux: Integr::default(),
            taux_prec: V3::default(),
            d_filtre: V3::default(),
            i_vz: 0.0,
            alt_cible: 0.0,
            cap: 0.0,
            volets: 0.0,
            fondu: 0.0,
            i_av: Integr::default(),
            i_tang: 0.0,
            i_prop: 0.0,
            v_cible: 0.0,
            v_lent: 0.0,
            agite: 0.0,
            t_cond: 0.0,
            t_pose: 0.0,
            t_secours: 0.0,
            prop: 0.0,
            force: 0.0,
            t_capteurs: 0.0,
            attend_bas: false,
            vz_voulue: 0.0,
            alt_sol: 0.0,
            cabre: 0.0,
            depart: Default::default(),
            fix: Default::default(),
            loc: Default::default(),
            age_fix: 9.0,
            n_mag: 0,
            pos_cible: [0.0; 2],
            tenue: false,
            i_vh: [0.0; 2],
            rc_lent: 0.0,
            rentre: false,
            taux_ret: [V3::default(); 3],
            vent: [0.0; 2],
            acc_z: -G,
            pose_maison: false,
            figure: Figure::Aucune,
            fig_prec: Figure::Aucune,
            phase: 0,
            angle: 0.0,
            t_fig: 0.0,
            t_plancher: 0.0,
            t_lent: 0.0,
            train_ordre: true,
            train: 1.0,
            gaz_libres: true,
            compense: 0.0,
            t_vent: 0.0,
            imu_prec: Default::default(),
            n_fige: 0,
            t_chute: 0.0,
            t_aveugle: 0.0,
            f_moy: MASSE * G,
            alt_due: 0.0,
            t_plat: 0.0,
            q_voulu: Quat::default(),
            libre: false,
            fpv: false,
        }
    }
    fn passe(&mut self, e: Etat) {
        if e == self.etat {
            return;
        }
        match e {
            Etat::Sol => {
                if self.etat == Etat::Desarme {
                    self.pos.depart();
                    self.depart = Default::default();
                    if self.fix_bon() {
                        self.depart.prend(&self.fix)
                    }
                    self.rentre = false
                }
                self.alt_sol = self.vert.alt;
                self.vert.laser_mort = false;
                self.i_taux = Integr::default();
                self.i_vz = 0.0;
                self.i_vh = [0.0; 2];
                self.cap = self.att.q.lacet();
                self.attend_bas = false;
                self.gaz_libres = true
            }
            Etat::Stationnaire => {
                if self.etat == Etat::Sol {
                    self.i_taux = Integr::default()
                } else {
                    self.i_vh = [0.0; 2]
                }
                self.alt_cible = self.vert.alt;
                self.cap = self.att.q.lacet();
                self.tenue = false;
                self.rc_lent = 0.0
            }
            Etat::Croisiere => {
                self.alt_cible = self.vert.alt;
                self.alt_due = self.vert.alt;
                self.i_tang = 0.0;
                self.i_prop = 0.25;
                self.v_cible = self.v_air;
                self.v_lent = self.v_air;
                self.agite = 0.6; // air supposé agité tant qu'il ne l'a pas mesuré
                self.figure = Figure::Aucune;
                self.t_lent = 0.0;
                self.t_plancher = 0.0;
                self.gaz_libres = false
            }
            Etat::Transition | Etat::Retour => {
                if self.etat == Etat::Croisiere {
                    self.i_vz = 0.0;
                    self.i_taux = Integr::default();
                    self.alt_cible = self.vert.alt
                }
                self.i_av = Integr::default();
                self.cabre = 0.0
            }
            Etat::Desarme => self.rentre = false,
        }
        self.etat = e;
        self.libre = false;
        self.fpv = false;
        self.t = 0.0;
        self.t_cond = 0.0;
        self.t_pose = 0.0;
    }
    fn pitot_ok(&self) -> bool {
        self.age_pitot < 0.4 && self.n_pitot >= 100
    }
    fn fix_bon(&self) -> bool {
        self.age_fix < 1.0 && self.fix.ok && self.fix.sats >= 7 && self.fix.prec < 3.5
    }
    /// Peut-il rentrer tout seul ? Oui si le GPS connaissait le point de départ à l'armement et marche encore.
    pub fn maison(&self) -> bool {
        // en avion le GPS donne la route ; en stationnaire il faut connaître le cap
        self.depart.pris && self.age_fix < 1.0 && (self.pos.cap_ok || self.etat == Etat::Croisiere)
    }
    fn distance(&self) -> f32 {
        libm::sqrtf(self.loc.n * self.loc.n + self.loc.e * self.loc.e)
    }
    fn incline(&self) -> f32 {
        let h = self.att.q.inverse().tourne(v3(0.0, 0.0, 1.0));
        libm::acosf(borne(h.z, -1.0, 1.0))
    }
    /// Hauteur au-dessus du sol : laser si possible, sinon depuis le point de départ.
    pub fn hauteur(&self) -> f32 {
        if self.vert.laser_ok() {
            self.vert.hauteur
        } else {
            self.vert.alt - self.alt_sol
        }
    }

    fn capteurs_ok(&self) -> bool {
        self.t_capteurs < 0.02 && self.vert.age_baro < 0.5
    }
    /// Ni baromètre, ni laser, ni GPS : altitude et vitesse verticale ne sont plus que de l'accéléromètre qui dérive.
    fn aveugle(&self) -> bool {
        self.vert.age_baro > 1.0 && !self.vert.laser_ok() && self.age_fix > 1.0
    }

    /// Ce qui empêche d'armer, ou None si tout est bon.
    fn blocage(&self) -> Option<Alerte> {
        if !self.att.calibre {
            Some(Alerte::Calibration)
        } else if !self.capteurs_ok() {
            Some(Alerte::Capteurs)
        } else if self.age_radio > self.r.perte_radio || !self.arme_vu_bas {
            Some(Alerte::Radio)
        } else if self.tension < self.r.v_alerte + 0.3 {
            Some(Alerte::Batterie)
        } else if self.m.gaz > 0.08 || self.m.avion {
            Some(Alerte::Gaz)
        } else if self.incline() > 0.26 {
            Some(Alerte::Inclinaison)
        } else {
            None
        }
    }

    /// Un pas de calcul (1000 fois par seconde).
    pub fn pas(&mut self, e: &Entrees) -> Sorties {
        let dt = borne(e.dt, 0.0002, 0.01);
        self.t += dt;
        self.mesures(e, dt);
        self.transitions(dt);
        let mut s = Sorties {
            vents: [0.0; 4],
            prop: 0.0,
            elevon_d: 0.0,
            elevon_g: 0.0,
            volets: 0.0,
            train: 1.0,
            etat: self.etat,
            alerte: self.alerte,
        };
        let urgence = self.age_radio > 1.5;
        let m = if self.age_radio > self.r.perte_radio {
            Manches { gaz: 0.5, arme: true, avion: self.m.avion && !urgence, ..Default::default() }
        } else {
            self.m
        };
        match self.etat {
            Etat::Desarme => {
                self.prop = 0.0;
                self.force = 0.0;
                self.fondu = 0.0;
                let (d, g) = self.melange_elevons(m.tangage * 0.3, -m.roulis * 0.3);
                if self.age_radio < 0.5 {
                    s.elevon_d = d;
                    s.elevon_g = g
                }
            }
            Etat::Sol => {
                s.volets = 1.0;
                self.fondu = 1.0;
                if self.volets > 0.9 {
                    s.vents = [self.r.ralenti; 4]
                }
            }
            Etat::Croisiere => self.croisiere(&m, urgence, dt, &mut s),
            _ => self.portance(&m, urgence, dt, &mut s),
        }
        // Verrou : jamais de puissance dans des volets fermés.
        let ordre = if s.volets > 0.5 { 1.0 } else { 0.0 };
        self.volets = rampe(self.volets, ordre, dt / self.r.t_volets);
        if self.volets < 0.8 {
            s.vents = [0.0; 4]
        }
        s.prop = borne(s.prop, 0.0, 1.0);
        for v in s.vents.iter_mut() {
            *v = borne(*v, 0.0, 1.0)
        }
        s.train = self.pieds(dt);
        self.bat.avance(&s.vents, s.prop, self.tension, &self.r, dt);
        s
    }

    /// Pieds. En automatique : rentrés dès qu'on prend de la hauteur ou qu'on passe en avion, ressortis avant de se poser.
    /// Le pilote peut les imposer rentrés ou sortis, sauf au sol et pendant un retour automatique.
    fn pieds(&mut self, dt: f32) -> f32 {
        let h = self.hauteur();
        let au_sol = matches!(self.etat, Etat::Desarme | Etat::Sol);
        let seul = self.age_radio > 1.5 || self.rentre || self.t_critique > 4.0;
        let voulu = if seul { Pieds::Auto } else { self.m.pieds };
        self.train_ordre = match (voulu, self.etat) {
            _ if au_sol || self.aveugle() => true,
            (Pieds::Sortis, _) => true,
            (Pieds::Rentres, _) => self.train_ordre && h < 2.0,
            (_, Etat::Stationnaire) if self.rentre => true,
            (_, Etat::Stationnaire) => {
                if h > 9.0 && self.t > 2.0 && self.vz_voulue > -0.2 {
                    false
                } else if h < 7.0 || self.vz_voulue < -0.2 {
                    true
                } else {
                    self.train_ordre
                }
            }
            (_, Etat::Transition | Etat::Croisiere) => self.train_ordre && h <= 3.5,
            _ => true,
        };
        let o = if self.train_ordre { 1.0 } else { 0.0 };
        self.train = rampe(self.train, o, dt / self.r.t_train);
        o
    }

    fn mesures(&mut self, e: &Entrees, dt: f32) {
        // une vraie mesure tremble toujours un peu : 20 fois la même, c'est une centrale plantée
        self.n_fige = if (e.gyro, e.acc) == self.imu_prec { self.n_fige + 1 } else { 0 };
        self.imu_prec = (e.gyro, e.acc);
        if e.gyro.fini() && e.acc.fini() && e.acc.norme() > 0.01 && self.n_fige < 20 {
            self.t_capteurs = 0.0;
            if self.etat == Etat::Desarme {
                self.att.calibre_sol(e.gyro, e.acc, dt)
            }
            let v = if self.etat as u8 >= Etat::Stationnaire as u8 && self.pitot_ok() { self.v_air } else { 0.0 };
            let conf = match self.etat {
                Etat::Transition | Etat::Retour => {
                    if v > 8.0 && self.t > 5.0 {
                        0.25
                    } else {
                        0.05
                    }
                }
                Etat::Stationnaire if self.fpv => 0.03, // penché longtemps, l'accéléromètre croit que c'est à plat : seul le gyro dit vrai
                Etat::Stationnaire if self.t < 4.0 || v > 4.0 => 0.3,
                Etat::Stationnaire => 0.6,
                Etat::Croisiere if self.m.acro || self.m.mode == Mode::Manuel || self.figure != Figure::Aucune => 0.08,
                _ => 1.0,
            };
            self.att.avance(e.gyro, e.acc, v, conf, dt);
            let a = e.acc - self.att.horizon;
            self.acc_z += (a.z - self.acc_z) * alpha(6.0, dt);
            self.vert.avance(self.att.q, a, dt);
            self.pos.avance(self.att.q, a, dt);
        } else {
            self.t_capteurs += dt
        }
        if let Some(b) = e.baro {
            self.vert.recale(b, 0.02)
        }
        self.age_pitot += dt;
        if let Some(p) = e.pitot {
            if p.is_finite() {
                self.age_pitot = 0.0;
                if self.etat == Etat::Desarme && self.n_pitot < 100 {
                    self.n_pitot += 1;
                    self.zero_pitot += (p - self.zero_pitot) / self.n_pitot as f32
                }
                self.q_dyn += (p - self.zero_pitot - self.q_dyn) * 0.35;
                self.v_air = vitesse(self.q_dyn - 1.0);
            }
        }
        if let Some(f) = &e.flux {
            let q = self.att.q;
            let c = libm::cosf(q.roulis()) * libm::cosf(q.tangage());
            if c > 0.85 {
                if let Some(h) = f.h {
                    self.vert.recale_laser(h * c)
                }
                let w = self.taux_ret[2];
                self.taux_ret = [self.att.taux, self.taux_ret[0], self.taux_ret[1]];
                if self.etat != Etat::Croisiere {
                    self.pos.flux(f, w, q)
                }
            }
        }
        self.age_fix += dt;
        let cap = self.att.q.lacet();
        if let Some(f) = e.gps {
            if f.ok {
                self.fix = f;
                self.age_fix = 0.0;
                self.vert.recale_gps(-f.vb);
                if self.depart.pris {
                    self.loc = self.depart.local(&f);
                    let saut = self.pos.recale_gps(&self.loc, cap);
                    if !self.rentre {
                        self.pos_cible[0] += saut[0]; // le GPS a sauté, pas l'avion
                        self.pos_cible[1] += saut[1]
                    }
                    // en avion, le GPS vérifie la boussole : l'écart ne peut pas dépasser la dérive due au vent
                    let vs = libm::sqrtf(f.vn * f.vn + f.ve * f.ve);
                    if self.etat == Etat::Croisiere && vs > 9.0 && f.prec_v < 1.5 {
                        let d = enroule(libm::atan2f(f.ve, f.vn) - cap);
                        let x = d - borne(d, -0.42, 0.42);
                        self.att.q = self.att.q.pivote(x * 0.08);
                        if self.t > 6.0 {
                            self.pos.cap_ok = true
                        }
                        if self.incline() < 0.7 {
                            let (s, c) = libm::sincosf(self.att.q.lacet());
                            let w = [f.vn - self.v_air * c, f.ve - self.v_air * s];
                            for i in 0..2 {
                                self.vent[i] = borne(self.vent[i] + (w[i] - self.vent[i]) * 0.02, -9.0, 9.0)
                            }
                        }
                    }
                }
            }
        }
        if let Some(b) = e.mag {
            if let Some(c) = Boussole::cap(self.att.q, b) {
                let d = enroule(c + self.r.declinaison - cap);
                self.n_mag += 1;
                let k = if self.n_mag < 5 {
                    1.0
                } else if self.etat == Etat::Desarme {
                    0.04
                } else if self.incline() < 0.8 {
                    0.002
                } else {
                    0.0
                };
                self.att.q = self.att.q.pivote(d * k);
                if self.n_mag > 25 {
                    self.pos.cap_ok = true
                }
            }
        }
        // quatre éléments vides font encore 10 V : en dessous de 9, c'est le fil de mesure ; en vol on garde la dernière tension sûre
        let coupe = e.tension < 9.0;
        if !coupe || self.etat == Etat::Desarme {
            self.tension += (e.tension - self.tension) * if self.tension < 1.0 { 1.0 } else { alpha(1.0, dt) }
        }
        self.age_radio += dt;
        if let Some(m) = e.manches {
            self.m = m;
            self.age_radio = 0.0;
            if !m.arme {
                self.arme_vu_bas = true
            }
        }
        // réserve : tension à vide, et de quoi rentrer depuis ici (à 13 m/s, 6 A) puis se poser
        let trajet = if self.maison() { self.distance() / 13.0 * 6.0 / 3.6 + 700.0 } else { 700.0 };
        let court = coupe || self.bat.vide < self.r.v_alerte || self.bat.mah + trajet > 0.72 * self.r.capacite;
        self.t_bas = if court { self.t_bas + dt } else { 0.0 };
        self.t_critique = if self.bat.vide < self.r.v_critique {
            self.t_critique + dt
        } else if self.t_critique > 4.0 && self.bat.vide < self.r.v_critique + 0.5 {
            self.t_critique // une fois critique, elle le reste
        } else {
            0.0
        };
    }

    fn transitions(&mut self, dt: f32) {
        let r = self.r;
        let v = self.v_air;
        let pitot = self.pitot_ok();
        let radio = self.age_radio < 1.5;
        let critique = self.t_critique > 4.0;
        // Interrupteur d'armement : coupe tout, tout de suite, dans tous les cas.
        if self.age_radio < r.perte_radio && !self.m.arme {
            self.passe(Etat::Desarme)
        }
        // centrale muette : rien ne peut plus le tenir, et au sol les hélices ne doivent pas continuer (en avion il vole droit 2 à 3 s)
        let muette = if self.etat == Etat::Croisiere { 3.0 } else { 1.0 };
        if self.t_capteurs > muette && self.etat != Etat::Desarme {
            self.arme_vu_bas = false;
            self.passe(Etat::Desarme)
        }
        if !self.m.avion && radio {
            self.attend_bas = false
        }
        if self.aveugle() && self.etat as u8 > Etat::Stationnaire as u8 {
            self.attend_bas = true
        }
        let avant = self.rentre;
        let vole = self.etat as u8 >= Etat::Stationnaire as u8;
        self.rentre =
            vole && self.maison() && (!radio || (critique && self.etat != Etat::Stationnaire) || (self.rentre && critique));
        if self.rentre && !avant {
            self.attend_bas = false; // le retour a droit à son propre essai en avion ; raté, il rentre en stationnaire
            if self.etat == Etat::Stationnaire {
                self.t = 0.0 // les 70 s se comptent depuis le début du retour
            }
        }
        if avant && !self.rentre && self.m.avion && matches!(self.etat, Etat::Stationnaire | Etat::Retour) {
            self.attend_bas = true // radio revenue : rebaisser puis relever l'interrupteur pour repartir en avion
        }
        if avant && !self.rentre {
            self.tenue = false // le pilote reprend la main : il s'arrête là où il est, au lieu de continuer vers la maison
        }
        let d = self.distance();
        let veut_avion = pitot
            && !self.attend_bas
            && if self.rentre {
                match self.etat {
                    Etat::Stationnaire => d > r.d_avion && self.vert.alt - self.alt_sol > r.h_retour - 2.0 && !critique,
                    Etat::Transition => true,
                    _ => {
                        let b = self.but();
                        b[0] * b[0] + b[1] * b[1] > 48.0 * 48.0
                    }
                }
            } else {
                self.m.avion && radio && !critique
            };
        self.alerte = if self.rentre {
            Alerte::Maison
        } else if self.t_secours > 0.0 {
            Alerte::Secours
        } else if !radio {
            Alerte::Radio
        } else if self.t_plancher > 0.0 {
            Alerte::Plancher
        } else if self.etat == Etat::Croisiere && self.m.mode == Mode::Manuel && pitot && v < r.v_secours + 1.0 {
            Alerte::Decrochage
        } else if self.t_bas > 3.0 {
            Alerte::Batterie
        } else if self.t_capteurs > 0.02 || self.vert.louche() {
            Alerte::Capteurs
        } else if self.attend_bas {
            Alerte::TransitionRatee
        } else if self.m.pieds == Pieds::Rentres && self.etat == Etat::Stationnaire && self.m.gaz < 0.42 && self.hauteur() < 3.0 {
            Alerte::Pieds
        } else if self.t_vent > 2.0 {
            Alerte::Vent
        } else if self.etat == Etat::Sol && self.m.avion {
            Alerte::Gaz
        } else if self.m.avion && !pitot {
            Alerte::Pitot
        } else {
            Alerte::Aucune
        };
        self.t_secours = (self.t_secours - dt).max(0.0);
        if self.etat != Etat::Stationnaire {
            self.t_vent = 0.0
        }
        // il tombe alors que le pitot annonce de la vitesse : le pitot ment, l'aile ne porte pas
        let chute = matches!(self.etat, Etat::Retour | Etat::Stationnaire)
            && !self.fpv // en manuel, c'est le pilote qui plonge
            && pitot
            && v > 10.0
            && self.t > 1.5 // un avion sain a déjà arrêté sa descente
            && self.vert.vz < self.vz_voulue.min(0.0) - 2.5
            && (!self.pos.ok() || v - libm::hypotf(self.pos.v[0], self.pos.v[1]) > 7.0);
        self.t_chute = if chute { self.t_chute + dt } else { 0.0 };
        if self.t_chute > 1.0 {
            self.n_pitot = 0 // écarté jusqu'au prochain désarmement
        }
        let mut suite = self.etat;
        match self.etat {
            Etat::Desarme => match self.blocage() {
                Some(a) => self.alerte = a,
                None => {
                    if self.m.arme {
                        self.arme_vu_bas = false;
                        suite = Etat::Sol
                    }
                }
            },
            Etat::Sol => {
                if self.m.gaz > 0.62 && self.volets > 0.99 && radio && !self.m.avion && self.capteurs_ok() {
                    suite = Etat::Stationnaire
                }
                if !radio || (self.m.gaz < 0.08 && self.t > 8.0) {
                    suite = Etat::Desarme
                }
            }
            Etat::Stationnaire => {
                let bas = self.t_aveugle > 80.0
                    || (self.vz_voulue < -0.2
                        && self.vert.vz.abs() < 0.18
                        && self.force < 0.75 * MASSE * G
                        && (!self.vert.laser_ok() || self.vert.hauteur < 0.4));
                self.t_pose = if bas { self.t_pose + dt } else { 0.0 };
                if self.t_pose > 0.7 {
                    suite = if radio { Etat::Sol } else { Etat::Desarme }
                } else if veut_avion && self.t > 1.0 && self.volets > 0.95 {
                    suite = Etat::Transition
                }
            }
            Etat::Transition => {
                // l'aile porte quand la vitesse y est, ou quand les hélices n'ont presque plus rien à soulever
                let porte = v > r.v_transition || (v > r.v_secours + 0.8 && self.force < 0.16 * MASSE * G);
                self.t_cond = if porte { self.t_cond + dt } else { (self.t_cond - 2.0 * dt).max(0.0) };
                if !veut_avion {
                    suite = Etat::Retour
                } else if self.t_cond > 0.6 {
                    suite = Etat::Croisiere
                } else if self.t > r.duree_transition_max {
                    self.attend_bas = true;
                    suite = Etat::Retour
                }
            }
            Etat::Croisiere => {
                let q = self.att.q;
                // batterie critique sans GPS : le pilotage manuel s'arrête dès que les ailes sont à peu près à plat
                let voltige = self.voltige_active() && !(critique && self.m.mode == Mode::Manuel && q.roulis().abs() < 1.0);
                let danger = if voltige {
                    false
                } else {
                    (v < r.v_secours && self.t_lent > 0.35)
                        || ((q.roulis().abs() > 1.15 || q.tangage().abs() > 0.8) && self.t_lent > 3.5)
                };
                let louche = v < r.v_secours || q.roulis().abs() > 1.15 || q.tangage().abs() > 0.8;
                let tombe = !voltige && self.vert.alt < self.alt_due - 16.0 && self.vert.vz < -1.0;
                self.t_lent = if louche && !voltige && self.t > 1.5 { self.t_lent + dt } else { 0.0 };
                if !veut_avion && !voltige {
                    suite = Etat::Retour
                } else if tombe {
                    // 16 m perdus sans l'avoir demandé : les quatre hélices reprennent la main
                    self.t_secours = 5.0;
                    self.attend_bas = true;
                    suite = Etat::Retour
                } else if danger {
                    self.t_secours = 5.0;
                    suite = Etat::Transition
                }
            }
            Etat::Retour => {
                if veut_avion && self.t > 1.0 && !self.rentre {
                    suite = Etat::Transition
                } else if (pitot && v < 5.5 && self.t > 1.5) || self.t > 9.0 {
                    suite = Etat::Stationnaire
                }
            }
        }
        self.passe(suite);
    }
    /// Où viser pour rentrer : un peu au vent du départ, pour que le freinage finisse dessus.
    fn but(&self) -> [f32; 2] {
        // par vent fort il recule en descendant : on vise encore plus au vent
        let w = libm::sqrtf(self.vent[0] * self.vent[0] + self.vent[1] * self.vent[1]);
        let k = 6.5 + 4.0 * borne(w - 4.5, 0.0, 1.5);
        [-k * self.vent[0] - self.loc.n, -k * self.vent[1] - self.loc.e]
    }
    fn cap_maison(&self) -> f32 {
        let b = self.but();
        libm::atan2f(b[1], b[0])
    }

    /// Garde l'avion exactement au-dessus d'un point. `vb` : vitesse demandée au manche (avant, droite).
    /// Rend (roulis, tangage). Comme un drone : il se penche dans le vent, l'hélice arrière reste arrêtée.
    fn tenir(&mut self, vb: [f32; 2], dt: f32) -> (f32, f32) {
        let r = self.r;
        let (s, c) = libm::sincosf(self.att.q.lacet());
        let vc = [c * vb[0] - s * vb[1], s * vb[0] + c * vb[1]];
        let manche = vb[0].abs() + vb[1].abs() > 0.05;
        if !self.tenue {
            self.tenue = true;
            for i in 0..2 {
                self.pos_cible[i] = self.pos.p[i] + 0.9 * self.pos.v[i]
            }
        }
        let mut a = [0f32; 2];
        for i in 0..2 {
            self.pos_cible[i] += vc[i] * dt;
            let e = self.pos_cible[i] - self.pos.p[i];
            let lim = if manche { 1.6 } else { 60.0 };
            let e = borne(e, -lim, lim);
            self.pos_cible[i] = self.pos.p[i] + e;
            let vs = borne(vc[i] + r.kp_pos * e, -r.vh_max, r.vh_max);
            let ev = vs - self.pos.v[i];
            self.i_vh[i] = borne(self.i_vh[i] + r.ki_vh * borne(ev, -1.2, 1.2) * dt, -3.6, 3.6);
            a[i] = r.kp_vh * ev + self.i_vh[i];
        }
        let ecart = (self.pos_cible[0] - self.pos.p[0]).abs() + (self.pos_cible[1] - self.pos.p[1]).abs();
        self.t_vent = if ecart > 4.0 && !manche { (self.t_vent + dt).min(4.0) } else { (self.t_vent - dt).max(0.0) };
        let n = libm::sqrtf(a[0] * a[0] + a[1] * a[1]);
        if n > 4.2 {
            let k = 4.2 / n;
            a[0] *= k;
            a[1] *= k
        }
        let (av, dr) = (c * a[0] + s * a[1], -s * a[0] + c * a[1]);
        // l'altitude passe avant la position : s'il s'enfonce, il se penche moins
        let creux = (self.alt_cible - self.vert.alt - 0.15).max(0.0) + 0.35 * (-self.vert.vz - 0.3).max(0.0);
        let lim = borne(r.incl_vent - 0.20 * creux, 0.14, r.incl_vent);
        (borne(dr / G, -lim, lim), borne(-av / G, -lim, lim))
    }

    /// Stationnaire, transition et retour : les hélices de sustentation portent, l'aile prend le relais avec la vitesse.
    fn portance(&mut self, m: &Manches, urgence: bool, dt: f32, s: &mut Sorties) {
        let r = self.r;
        s.volets = 1.0;
        let critique = self.t_critique > 4.0;
        let pret = self.volets > 0.9;
        let stat = self.etat == Etat::Stationnaire;
        self.fondu = if pret { rampe(self.fondu, 1.0, dt / 0.35) } else { 0.0 };
        let (roul, tang) = (self.att.q.roulis(), self.att.q.tangage());
        let v = if self.pitot_ok() { self.v_air } else { 0.0 };
        let droit = libm::cosf(roul) * libm::cosf(tang);
        let w = borne((v - 6.5) / (r.v_transition - 6.5), 0.0, 1.0); // part de l'autorité donnée aux élevons
        let h = self.hauteur();
        // le laser compte aussi (baromètre décalé par la météo), mais borné : un laser qui ment ne le fait pas grimper sans fin
        let haut = self.vert.alt - self.alt_sol;
        let haut = if haut < r.h_retour + 15.0 { haut.min(h) } else { haut };
        // manuel : comme un drone FPV, tant que rien n'oblige l'avion à se débrouiller seul (radio, batterie critique, plus de hauteur)
        self.fpv =
            stat && m.mode == Mode::Manuel && !self.rentre && !critique && !self.aveugle() && self.age_radio < r.perte_radio;
        let fpv = self.fpv;
        let tient = stat && self.pos.ok() && v < 9.0 && !fpv;
        // --- retour automatique en stationnaire : monter, avancer vers le départ, puis descendre dessus
        // s'il n'avance plus contre le vent au bout de 70 s, il se pose là où il est plutôt que de vider la batterie
        let guide = stat && self.rentre && self.pos.ok() && (self.t < 70.0 || self.pose_maison);
        let d = self.distance();
        self.pose_maison =
            guide && if self.pose_maison { d < 7.0 } else { d < 2.5 && self.pos.v[0].abs() + self.pos.v[1].abs() < 0.8 };
        let au_dessus = self.pose_maison;
        // --- consigne verticale
        // pendant une coupure radio le manche lu vaut 50 % : ce n'est pas le pilote qui l'a ramené au milieu
        self.gaz_libres |= self.age_radio < r.perte_radio && (0.42..=0.58).contains(&m.gaz);
        let mut vz = if !self.gaz_libres {
            0.0
        } else if m.gaz > 0.58 {
            (m.gaz - 0.58) / 0.42 * r.montee_max
        } else if m.gaz < 0.42 {
            (m.gaz - 0.42) / 0.42 * r.descente_max
        } else {
            0.0
        };
        if self.etat == Etat::Transition {
            vz = if h < 6.0 { 0.6 } else { 0.0 }
        } else if !stat {
            vz = vz.max(0.0) * 0.5
        } else if guide && !critique {
            vz = if au_dessus {
                if h > 9.0 {
                    -2.2
                } else {
                    -r.descente_max
                }
            } else if haut < r.h_retour - 0.5 && d > 4.0 {
                1.8
            } else {
                0.0
            }
        } else if urgence || critique {
            vz = -0.9
        }
        // près du sol, on descend doucement ; et jamais sans les pieds
        if vz < 0.0 && stat {
            vz = vz.max(-borne(0.28 + (h - 0.6) * 0.32, 0.28, 2.2));
            if self.train < 0.97 && h < 1.6 {
                vz = 0.0
            }
        }
        self.vz_voulue = vz;
        self.alt_cible += vz * dt;
        // un ordre de descente part d'où est l'avion, pas d'une consigne restée 2 m plus haut
        self.alt_cible = borne(self.alt_cible, self.vert.alt - 2.0, self.vert.alt + if vz < 0.0 { 0.2 } else { 2.0 });

        let precis = if self.vert.laser_ok() && stat { 1.45 } else { 1.0 };
        let vz_c = borne(vz + r.kp_alt * precis * (self.alt_cible - self.vert.alt), -2.6, r.montee_max * 1.2);
        let ev = vz_c - self.vert.vz;
        // --- consigne d'attitude
        let mut rc = m.roulis * r.incl_max;
        let mut tc;
        let mut prop = 0.0;
        let zone = |x: f32| if x.abs() < 0.06 { 0.0 } else { x };
        match self.etat {
            // plus l'avion tarde, plus il se cabre un peu : l'aile soulage les hélices et leur traînée disparaît
            Etat::Transition => {
                if v > 8.0 {
                    let porte = self.force < 0.14 * MASSE * G;
                    self.cabre = borne(self.cabre + if porte { -0.03 } else { 0.014 } * dt, -0.06, 0.045)
                }
                tc = r.tangage_transition + self.cabre;
                prop = 1.0
            }
            Etat::Retour => tc = 0.07,
            _ if tient => {
                let vb = if guide {
                    let monte = haut < r.h_retour - 2.0 && d > 4.0;
                    if monte || (d > r.d_avion && !self.attend_bas && self.pitot_ok()) {
                        [0.0; 2]
                    } else {
                        self.pos_cible = [self.pos.p[0] - self.loc.n, self.pos.p[1] - self.loc.e];
                        [0.0; 2]
                    }
                } else {
                    [zone(m.tangage) * r.vh_max, zone(m.roulis) * r.vh_max * 0.7]
                };
                (rc, tc) = self.tenir(vb, dt);
                // les pieds touchent : on se met à plat et on ne tire plus sur la position
                if self.vz_voulue < -0.1 && h < 0.27 {
                    rc = 0.0;
                    tc = 0.0;
                    self.tenue = false
                }
            }
            _ => {
                self.tenue = false;
                tc = -m.tangage * r.incl_max
            }
        }
        self.prop = rampe(self.prop, prop, dt * if prop > self.prop { 0.9 } else { 3.0 });
        s.prop = self.prop;
        // --- cap : manche, girouette (se met face au vent pour moins forcer), ou direction de la maison
        self.rc_lent += (rc - self.rc_lent) * alpha(0.12, dt);
        let ml = zone(m.lacet);
        let lac = if !stat {
            G / v.max(8.0) * libm::tanf(roul) * w
        } else if ml != 0.0 {
            ml * r.lacet_max
        } else if tient && h > 1.5 && self.rc_lent.abs() > 0.035 {
            borne(1.3 * self.rc_lent, -0.3, 0.3)
        } else {
            0.0
        };
        self.cap = enroule(self.cap + lac * dt);
        let mut ec = enroule(self.cap - self.att.q.lacet());
        if ec.abs() > 0.35 {
            ec = borne(ec, -0.35, 0.35);
            self.cap = enroule(self.att.q.lacet() + ec)
        } // laisse l'avion se mettre face au vent
        let tx = v3(r.kp_angle.x * (rc - roul), r.kp_angle.y * (tc - tang), r.kp_angle.z * ec * (1.0 - w) + lac);
        let mut tx = v3(borne(tx.x, -2.5, 2.5), borne(tx.y, -2.0, 2.0), borne(tx.z, -1.4, 1.4));
        if fpv {
            let c = v3(doux(m.roulis) * r.fpv_taux, -doux(m.tangage) * r.fpv_taux, m.lacet * r.lacet_max);
            tx = c + r.kp_fpv.fois(self.garde(c, false, dt));
            // de côté, le vent le fait pivoter malgré lui : roulis et tangage suivent, pour qu'il reste penché pareil
            let h = self.att.q.inverse().tourne(v3(0.0, 0.0, 1.0));
            if h.z > 0.3 {
                let k = borne(self.att.taux.z - c.z, -2.0, 2.0) / h.z;
                tx = tx + v3(h.x, h.y, 0.0) * k
            }
            self.cap = self.att.q.lacet();
            self.rc_lent = 0.0
        } else {
            self.libre = false
        }
        let mo = self.moments(tx, dt);
        let aveugle = stat && self.aveugle();
        self.t_aveugle = if aveugle { self.t_aveugle + dt } else { 0.0 };
        if aveugle {
            self.alt_cible = self.vert.alt;
            self.i_vz = 0.0
        }
        // --- poussée : ce que l'aile ne porte pas encore (et presque rien tant que l'avion n'est pas à l'endroit)
        let acc = borne(r.kp_vz * precis * ev + self.i_vz, if self.t_pose > 0.1 { -9.0 } else { -4.0 }, 5.0);
        let gamma = if v > 5.0 { libm::asinf(borne(self.vert.vz / v, -0.5, 0.5)) } else { 0.0 };
        let porte = 0.5 * RHO * v * v * SURFACE * 0.85;
        let aile = if stat {
            // penché face au vent, l'aile appuie vers le bas : les hélices le compensent d'avance
            let cl = CL0 + CL_ALPHA * borne(tang - gamma, -0.30, 0.22);
            borne(porte * cl, -0.45 * MASSE * G, 1.2 * MASSE * G) * borne((v - 3.0) / 3.0, 0.0, 1.0)
        } else if v > 5.0 {
            borne(porte * (CL0 + CL_ALPHA * borne(tang - gamma, -0.1, 0.22)), 0.0, 1.3 * MASSE * G)
        } else {
            0.0
        };
        let kv = borne(self.tension / r.tension_ref, 0.6, 1.1);
        let maxi = r.poussee_vent * kv * kv;
        let voulue = if aveugle {
            // la poussée apprise en vol, un peu moins, puis de moins en moins : il descend doucement
            self.f_moy * (0.95 - 0.003 * self.t_aveugle) / borne(droit, 0.6, 1.0)
        } else if fpv && self.gaz_libres {
            // gaz directs : au milieu, juste de quoi porter l'avion à plat ; penché, c'est au pilote d'en remettre
            self.alt_cible = self.vert.alt;
            if m.gaz < 0.5 {
                2.0 * m.gaz * self.f_moy
            } else {
                self.f_moy + (2.0 * m.gaz - 1.0) * (3.6 * maxi - self.f_moy)
            }
        } else if droit > 0.35 {
            MASSE * (G + acc) / borne(droit, 0.6, 1.0) - aile
        } else {
            0.35 * MASSE * G
        };
        self.force = borne(voulue, 0.0, 3.6 * maxi);
        if stat && !aveugle && !fpv && self.fondu > 0.95 && vz.abs() < 0.05 && ev.abs() < 0.4 {
            self.f_moy += (self.force * droit - self.f_moy) * alpha(0.05, dt)
        }
        if !aveugle && !fpv && self.fondu > 0.95 && voulue < 3.6 * maxi {
            self.i_vz = borne(self.i_vz + r.ki_vz * ev * dt, -3.5, 3.5)
        }
        let mini = 0.02 * maxi;
        let k = self.fondu;
        let t = self.mel.repartit(
            (self.force * k).max(4.0 * mini),
            [mo.x * k * (1.0 - 0.8 * w), mo.y * k * (1.0 - 0.6 * w), mo.z * k * (1.0 - w)],
            mini,
            maxi,
        );
        for i in 0..4 {
            s.vents[i] = libm::sqrtf(t[i] / maxi).max(r.ralenti) * if pret { 1.0 } else { 0.0 }
        }
        // --- élevons, de plus en plus efficaces avec la vitesse
        if stat {
            // dans le vent, ils prennent l'effort d'équilibrage permanent : les hélices gardent leur réserve
            self.compense += (mo.y - self.compense) * alpha(0.6, dt);
            let part = borne((v - 2.5) / 2.0, 0.0, 1.0);
            let (d, g) = self.elevons(v3(mo.x * w, 3.0 * part * self.compense, 0.0), v);
            s.elevon_d = d;
            s.elevon_g = g
        } else if v > 5.0 {
            let (d, g) = self.elevons(v3(mo.x, mo.y, 0.0) * w, v);
            s.elevon_d = d;
            s.elevon_g = g
        }
    }
    /// Boucle de vitesse angulaire : consigne (rad/s) -> moments (N.m).
    fn moments(&mut self, c: V3, dt: f32) -> V3 {
        let r = self.r;
        let e = c - self.att.taux;
        let d = (self.att.taux - self.taux_prec) * (1.0 / dt);
        self.taux_prec = self.att.taux;
        self.d_filtre = self.d_filtre + (d - self.d_filtre) * alpha(35.0, dt);
        let i = &mut self.i_taux;
        i.x = borne(i.x + r.ki_taux.x * e.x * dt, -12.0, 12.0);
        i.y = borne(i.y + r.ki_taux.y * e.y * dt, -16.0, 16.0);
        i.z = borne(i.z + r.ki_taux.z * e.z * dt, -1.0, 1.0);
        let a = r.kp_taux.fois(e) + v3(i.x, i.y, i.z) - r.kd_taux.fois(self.d_filtre);
        v3(I_ROULIS * a.x, I_TANGAGE * a.y, I_LACET * a.z)
    }
    /// Moments (N.m) -> braquages, selon la pression dynamique.
    fn elevons(&self, m: V3, v: f32) -> (f32, f32) {
        let q = 0.5 * RHO * v.max(7.0) * v.max(7.0) * SURFACE;
        self.melange_elevons(m.y / (q * CORDE * CM_ELEV), m.x / (q * ENVERGURE * CL_AIL))
    }
    fn melange_elevons(&self, prof: f32, gauch: f32) -> (f32, f32) {
        let x = self.r.elevon_max;
        let g = borne(gauch, -0.8 * x, 0.8 * x);
        let p = borne(prof, -x + g.abs() * 0.5, x - g.abs() * 0.5);
        (borne(p + g, -x, x), borne(p - g, -x, x))
    }
    /// Vitesses de rotation demandées -> élevons, en vol d'avion.
    fn gouverne(&mut self, tx: V3, v: f32, dt: f32, s: &mut Sorties) {
        let r = self.r;
        let e = tx - self.att.taux;
        let i = &mut self.i_av;
        i.x = borne(i.x + r.ki_taux_av.x * e.x * dt, -6.0, 6.0);
        i.y = borne(i.y + r.ki_taux_av.y * e.y * dt, -12.0, 12.0);
        let mo = v3(I_ROULIS * (r.kp_taux_av.x * e.x + i.x), I_TANGAGE * (r.kp_taux_av.y * e.y + i.y), 0.0)
            + v3(
                -0.5 * RHO * v * SURFACE * ENVERGURE * ENVERGURE * 0.5 * CL_P * tx.x,
                -0.5 * RHO * v * SURFACE * CORDE * CORDE * 0.5 * CM_Q * tx.y,
                0.0,
            ); // l'air freine la rotation : on l'anticipe
        let qs = 0.5 * RHO * v * v * SURFACE;
        let al = borne((-self.acc_z * MASSE / qs - CL0) / CL_ALPHA, -0.22, 0.25);
        let mo = mo + v3(0.0, -0.8 * qs * CORDE * (CM0 + CM_ALPHA * al), 0.0); // et l'équilibre de l'aile aussi
        let (d, g) = self.elevons(mo, v);
        s.elevon_d = d;
        s.elevon_g = g;
        self.cap = self.att.q.lacet();
        self.taux_prec = self.att.taux;
    }

    pub fn figure_en_cours(&self) -> bool {
        self.figure != Figure::Aucune
    }
    fn voltige_active(&self) -> bool {
        self.etat == Etat::Croisiere
            && self.age_radio < self.r.perte_radio
            && !self.rentre
            && self.t_plancher <= 0.0
            && self.m.avion // baisser l'interrupteur avion arrête aussi la voltige
            && (self.m.acro || self.m.mode == Mode::Manuel || self.figure != Figure::Aucune)
    }
    /// Pilotage manuel : inclinaison à garder, tournée par les manches. Rend l'écart à corriger (rad, repère avion).
    /// En avion on laisse le cap tourner : penché, il vire. `libre` repasse à faux dès qu'une assistance reprend la main.
    fn garde(&mut self, c: V3, avion: bool, dt: f32) -> V3 {
        let q = self.att.q;
        if !self.libre {
            self.libre = true;
            self.q_voulu = q
        }
        let v = self.q_voulu.avance(c, dt);
        let e = q.inverse().fois(v).angles();
        // inclinaison et cap à part : le vent qui fait tourner l'appareil ne doit pas lui faire oublier son inclinaison.
        // Le cap se corrige autour de la verticale, donc sans toucher à l'angle demandé.
        let h = q.inverse().tourne(v3(0.0, 0.0, 1.0));
        let cap = h.point(e);
        let p = e - h * cap;
        let garde = if avion { 0.0 } else { borne(cap, -0.44, 0.44) };
        let n = p.norme();
        // la consigne ne prend jamais plus de 25° d'avance : pas de retour de bâton quand il est à bout de force
        self.q_voulu = if n > 0.44 { q.fois(Quat::rotation(p * (0.44 / n) + h * garde)) } else { v.pivote(garde - cap) };
        let p = p * (0.44 / n.max(0.44));
        v3(p.x, p.y, p.z + h.z * garde)
    }
    /// Pilotage manuel en avion : comme un FPV en acro. Aucune limite d'angle, gaz directs, aucune reprise près du sol.
    /// Il reste une limite d'effort : on ne peut ni casser l'aile, ni la cabrer plus que ce que la vitesse permet.
    fn manuel(&mut self, m: &Manches, dt: f32, s: &mut Sorties) {
        let r = self.r;
        let v = self.v_air.max(6.0);
        let (roul, tang) = (self.att.q.roulis(), self.att.q.tangage());
        let droit = libm::cosf(roul) * libm::cosf(tang);
        let c = v3(doux(m.roulis) * r.acro_roulis, -doux(m.tangage) * r.acro_tangage, 0.0);
        let e = self.garde(c, true, dt);
        // penché, le nez doit tourner avec le virage pour ne pas tomber
        let sr = libm::sinf(roul);
        let vire =
            if droit > 0.0 { G / v * sr * sr * libm::cosf(tang) * borne(droit / 0.35, 0.0, 1.0) / droit.max(0.35) } else { 0.0 };
        let dispo = (0.5 * RHO * v * v * SURFACE * 0.80 / (MASSE * G)).min(r.n_max);
        let q = borne(c.y + 4.0 * e.y + vire, (-0.6 * dispo - droit) * G / v, (dispo - droit) * G / v);
        self.prop = rampe(self.prop, m.gaz, 3.0 * dt);
        s.prop = self.prop;
        self.gouverne(v3(borne(c.x + 5.0 * e.x, -r.acro_roulis, r.acro_roulis), q, 0.0), v, dt, s);
        self.suit_voltige()
    }
    /// Après un vol libre, l'assistance repart d'où est l'avion.
    fn suit_voltige(&mut self) {
        self.alt_cible = self.vert.alt;
        self.v_cible = self.v_air;
        self.i_tang = 0.0;
        self.alt_due = self.vert.alt; // la hauteur perdue était voulue
        self.t_plat = 0.0
    }
    /// Voltige : les manches commandent des vitesses de rotation, sans aucune limite d'angle. Lâchés, l'avion garde son attitude.
    fn voltige(&mut self, m: &Manches, dt: f32, s: &mut Sorties) {
        let r = self.r;
        let v = self.v_air.max(6.0);
        self.t_fig += dt;
        let taux = self.att.taux;
        let droit = libm::cosf(self.att.q.roulis()) * libm::cosf(self.att.q.tangage());
        let dispo = (0.5 * RHO * v * v * SURFACE * 0.80 / (MASSE * G)).min(r.n_max); // facteur de charge possible sans décrocher ni casser l'aile
        let (mut p, mut q) = (m.roulis * r.acro_roulis, -m.tangage * r.acro_tangage);
        let mut gaz = if self.m.acro { puissance(m.gaz) } else { 0.8 };
        match self.figure {
            Figure::Aucune => {}
            Figure::Tonneau => {
                gaz = 0.95;
                if self.phase == 0 {
                    p = -3.0 * self.att.q.roulis();
                    q = 1.1;
                    if self.att.q.tangage() > 0.36 || self.t_fig > 1.1 {
                        self.phase = 1;
                        self.angle = 0.0
                    }
                } else {
                    self.angle += taux.x * dt;
                    p = r.acro_roulis;
                    q = 0.42 * droit;
                    if self.angle > 5.75 {
                        self.figure = Figure::Aucune
                    }
                }
            }
            Figure::Looping => {
                gaz = 1.0;
                if self.phase == 0 {
                    p = -3.0 * self.att.q.roulis();
                    q = 2.5 * (-0.20 - self.att.q.tangage());
                    if v > 21.5 || self.t_fig > 5.0 {
                        self.phase = 1;
                        self.angle = 0.0
                    }
                } else {
                    self.angle += taux.y * dt;
                    p = 0.0;
                    q = r.acro_tangage;
                    if self.angle > 5.7 {
                        self.figure = Figure::Aucune
                    }
                }
            }
        }
        if self.t_fig > 12.0 && self.figure != Figure::Aucune {
            self.figure = Figure::Aucune
        }
        q = borne(q, (-0.6 * dispo - droit) * G / v, (dispo - droit) * G / v);
        self.prop = rampe(self.prop, gaz, 3.0 * dt);
        s.prop = self.prop;
        self.gouverne(v3(p, q, 0.0), v, dt, s);
        self.suit_voltige()
    }
    /// Hauteur nécessaire pour redresser depuis ici, avec une marge.
    fn besoin(&self) -> f32 {
        let v = self.v_air.max(10.0);
        let s = borne(-self.vert.vz / v, 0.0, 1.0);
        v * v * (1.0 - libm::sqrtf(1.0 - s * s)) / (G * 2.0) + v * s * 0.9 + 9.0
    }

    /// Vol d'avion : l'aile porte, l'hélice arrière pousse, les élevons pilotent.
    fn croisiere(&mut self, m: &Manches, urgence: bool, dt: f32, s: &mut Sorties) {
        let r = self.r;
        let v = self.v_air.max(7.0);
        let (roul, tang) = (self.att.q.roulis(), self.att.q.tangage());
        // les hélices de sustentation s'effacent en 1 s, puis les volets se ferment
        self.fondu = rampe(self.fondu, 0.0, dt / 1.0);
        s.volets = if self.fondu > 0.0 || self.t < 1.4 { 1.0 } else { 0.0 };
        if self.fondu > 0.02 {
            let c = libm::sqrtf(borne(self.force / (4.0 * r.poussee_vent), 0.0, 1.0)) * self.fondu;
            s.vents = [c.max(r.ralenti * self.fondu); 4]
        }
        // --- voltige : manuelle, ou figure déclenchée d'un bouton
        let haut = self.hauteur();
        let front = m.figure != Figure::Aucune && self.fig_prec == Figure::Aucune;
        self.fig_prec = self.m.figure; // le vrai interrupteur, même pendant une coupure radio
        if front
            && self.figure == Figure::Aucune
            && self.t > 3.0
            && !urgence
            && !self.rentre
            && haut > self.besoin() - 9.0 + if m.figure == Figure::Looping { 25.0 } else { 15.0 }
        {
            self.figure = m.figure;
            self.phase = 0;
            self.t_fig = 0.0;
            self.angle = 0.0
        }
        // en manuel, le pilote peut raser le sol : aucune reprise automatique
        let manuel = m.mode == Mode::Manuel && !urgence && !self.rentre;
        if manuel {
            self.t_plancher = 0.0
        }
        if self.voltige_active() && !manuel && self.vert.vz < -0.5 && haut < self.besoin() {
            self.t_plancher = 2.5;
            self.figure = Figure::Aucune;
            self.alt_cible = self.vert.alt.max(self.alt_sol + 14.0)
        }
        if self.t_plancher > 0.0 {
            self.t_plancher = if self.vert.vz > 0.5 && roul.abs() < 0.6 { self.t_plancher - dt } else { 2.5 }
        }
        if self.voltige_active() {
            if m.mode == Mode::Manuel && self.figure == Figure::Aucune {
                return self.manuel(m, dt, s);
            }
            self.libre = false;
            return self.voltige(m, dt, s);
        }
        self.libre = false;
        // une figure interrompue ne reprend jamais toute seule
        self.figure = Figure::Aucune;
        // --- guidage vers la maison : on incline pour amener la route GPS vers le point de départ
        let eco = m.mode == Mode::Eco && !urgence && !self.rentre;
        let mut rc = m.roulis * if eco { r.gite_eco } else { r.gite_max };
        let mut vz_m = -(if m.tangage.abs() < 0.06 { 0.0 } else { m.tangage }) * r.vz_croisiere;
        if eco {
            vz_m = vz_m.min(r.montee_eco)
        }
        if self.rentre {
            let route = libm::atan2f(self.loc.ve, self.loc.vn);
            let vs = libm::sqrtf(self.loc.ve * self.loc.ve + self.loc.vn * self.loc.vn);
            let e = enroule(self.cap_maison() - if vs > 3.0 { route } else { self.att.q.lacet() });
            rc = borne(1.3 * e, -0.6, 0.6);
            let pres = self.distance() < 320.0;
            vz_m = borne(
                0.5 * (self.alt_sol + if pres { r.h_retour + 8.0 } else { r.h_retour_avion } - self.alt_cible),
                if pres { -2.2 } else { 0.0 },
                2.5,
            )
        }
        // le manche ne peut pas l'envoyer au sol : il s'arrête de descendre à 8 m, et remonte à 14 m après un redressement d'urgence
        if !self.rentre && !urgence {
            let bas = if self.t_plancher > 0.0 { 14.0 } else { r.h_mini_avion };
            if self.t_plancher > 0.0 {
                rc = 0.0
            }
            vz_m = vz_m.max(borne(0.5 * (bas - haut), -r.vz_croisiere, 1.5));
            self.alt_cible = self.alt_cible.max(self.vert.alt - haut + bas)
        }
        // --- vitesse visée par le garde-fou ; c'est le pilote qui règle la puissance, sauf quand l'avion rentre seul
        let seul = urgence || self.rentre;
        // économique : la plus petite vitesse qui porte encore, relevée en virage (l'aile porte plus lourd) et dans l'air agité
        self.v_lent += (self.v_air - self.v_lent) * alpha(0.25, dt);
        self.agite += ((self.v_air - self.v_lent).abs() - self.agite) * alpha(0.1, dt);
        let charge = 1.0 / libm::sqrtf(libm::cosf(borne(roul.abs().max(rc.abs()), 0.0, 0.9)));
        let mini = if eco { r.v_eco * charge + borne(r.k_rafale * self.agite, 0.0, 2.5) } else { r.v_mini };
        self.v_cible = rampe(self.v_cible.max(mini), if seul { 15.5 } else { mini }, 1.8 * dt);
        let ev = self.v_cible - self.v_air;
        // --- altitude : manche de profondeur
        self.alt_cible = borne(self.alt_cible + vz_m * dt, self.vert.alt - 5.0, self.vert.alt + 5.0);
        self.t_plat += dt; // 3 s de grâce en sortant de voltige
        self.alt_due = if self.t_plat < 3.0 { self.vert.alt } else { (self.alt_due + vz_m.min(0.0) * dt).max(self.vert.alt) };
        let vz_c = borne(vz_m + 0.45 * (self.alt_cible - self.vert.alt), -3.5, 3.5)
            * if eco {
                borne((self.v_air - r.v_secours) / 0.9, 0.0, 1.0)
            } else {
                borne((self.v_air - r.v_secours - 0.8) / 2.7, 0.0, 1.0)
            };
        let ez = vz_c - self.vert.vz;
        self.i_tang = borne(self.i_tang + 0.05 * borne(ez, -2.0, 2.0) * dt, -0.15, 0.15);
        let cz = MASSE * G / libm::cosf(borne(roul, -0.9, 0.9)) / (0.5 * RHO * v * v * SURFACE);
        let aoa = borne((cz - CL0) / CL_ALPHA, -0.05, 0.22);
        let tc = borne(aoa + vz_c / v + 0.06 * borne(ez, -4.0, 4.0) + self.i_tang, -0.26, 0.32);
        // --- moteur : anticipation de la traînée et de la montée, puis correction
        let tr = (0.5 * RHO * v * v * SURFACE * (0.030 + K_INDUIT * cz * cz) + MASSE * G * borne(vz_c / v, -0.3, 0.3))
            / r.poussee_prop;
        self.i_prop = borne(self.i_prop + 0.05 * ev * dt, if seul || eco { -0.2 } else { 0.0 }, 0.6);
        let auto = borne(tr * 0.9 + 0.12 * ev + 0.22 * (mini - self.v_air).max(0.0) + self.i_prop, 0.0, 1.0);
        // gaz directs entre deux garde-fous : jamais trop lent pour voler, jamais trop vite pour l'aile
        let gaz = if seul || eco { auto } else { puissance(m.gaz).min(1.0 - 0.3 * (self.v_air - r.v_maxi)).max(auto) };
        self.prop = rampe(self.prop, gaz, 2.0 * dt);
        s.prop = self.prop;
        // --- attitude -> vitesses angulaires -> élevons. Sur le dos ou sur la tranche, on remet d'abord les ailes à plat.
        let perdu = roul.abs() > 1.3;
        let vir = G / v * libm::tanf(borne(roul, -0.9, 0.9));
        let lim = if perdu { r.acro_roulis } else { 2.4 };
        let q = if perdu {
            0.0
        } else {
            let mx = (0.5 * RHO * v * v * SURFACE * 0.80 / (MASSE * G)).min(3.2);
            borne(3.5 * (tc - tang), -1.4, ((mx - 1.0) * G / v).max(0.25)) + vir * libm::sinf(roul)
        };
        self.gouverne(v3(borne(4.0 * (rc - roul), -lim, lim), q, 0.0), v, dt, s)
    }
}
