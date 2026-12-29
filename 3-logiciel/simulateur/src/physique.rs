//! Physique : aile (coefficients du calcul VLM + décrochage), hélices, volets, vent, sol, batterie, capteurs bruités.
use elanion_noyau::{flux::Flux, geometrie::*, gps::Fix, maths::*, melangeur::SENS, Entrees, Etat, Manches, Sorties, Vol};
/// Générateur pseudo-aléatoire (xorshift) : essais reproductibles.
pub struct Alea(u64);
impl Alea {
    pub fn neuf(g: u64) -> Self {
        Alea(g.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn uni(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn gauss(&mut self) -> f32 {
        let mut s = 0.0;
        for _ in 0..6 {
            s += self.uni()
        }
        (s - 3.0) * 1.414
    }
    pub fn entre(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.uni()
    }
}
/// Écarts entre l'avion construit et l'avion calculé.
#[derive(Clone, Copy, Debug)]
pub struct Parametres {
    pub masse: f32,
    pub inertie: f32,
    pub cg: V3,
    pub poussee: [f32; 4],
    pub prop: f32,
    pub tau: f32,
    pub aero_cm: f32,
    pub trainee: f32,
    pub vent: V3,
    pub rafale: f32,
    pub calage: V3,
}
impl Default for Parametres {
    fn default() -> Self {
        Parametres {
            masse: 1.0,
            inertie: 1.0,
            cg: V3::default(),
            poussee: [1.0; 4],
            prop: 1.0,
            tau: 0.055,
            aero_cm: 0.0,
            trainee: 1.0,
            vent: V3::default(),
            rafale: 0.0,
            calage: V3::default(),
        }
    }
}
impl Parametres {
    /// Avion « mal construit » n° g : masse, centrage, poussées, capteurs de travers et vent tirés au hasard.
    pub fn tire(g: u64) -> Self {
        let mut a = Alea::neuf(g + 1000);
        for _ in 0..5 {
            a.uni();
        }
        let (c, v) = (a.entre(0.0, core::f32::consts::TAU), a.entre(0.0, 6.0));
        Parametres {
            masse: a.entre(0.94, 1.08),
            inertie: a.entre(0.8, 1.3),
            cg: v3(a.entre(-0.010, 0.012), a.entre(-0.004, 0.004), a.entre(-0.01, 0.01)),
            poussee: core::array::from_fn(|_| a.entre(0.91, 1.08)),
            prop: a.entre(0.93, 1.05),
            tau: a.entre(0.04, 0.075),
            aero_cm: a.entre(-0.05, 0.05),
            trainee: a.entre(0.9, 1.6),
            calage: v3(a.entre(-0.03, 0.03), a.entre(-0.03, 0.03), 0.0),
            vent: v3(-v * c.cos(), -v * c.sin(), 0.0),
            rafale: v * 0.2,
        }
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Defauts {
    pub radio_coupee: bool,
    pub pitot_mort: bool,
    pub prop_morte: bool,
    pub gps_mort: bool,
    pub optique_morte: bool,
    // --- pannes et mensonges de capteurs, pour tests/pannes.rs
    /// erreur du baromètre (m) quand il est posé moteurs à fond : elle s'efface en montant
    pub souffle: f32,
    pub baro_muet: bool,
    pub baro_fige: bool,
    pub baro_ecart: f32,
    /// première mesure du BMP280 à sa valeur de remise à zéro (82045 Pa), puis même calcul que carte/main.rs
    pub baro_p0: bool,
    pub laser_bloque: Option<f32>,
    pub pitot_fige: Option<f32>,
    /// tube bouché, pression totale piégée : (pression au blocage, altitude au blocage)
    pub pitot_piege: Option<(f32, f32)>,
    pub mag_morte: bool,
    pub imu_morte: bool,
    pub imu_figee: bool,
    pub tension_nulle: bool,
    pub elevon_bloque: Option<(usize, f32)>,
    pub coeur0: bool,
    pub eau: [f32; 2],
    pub gps_saut: [f32; 2],
    pub pente: f32,
    /// marche ou obstacle sous l'avion : début, fin (m vers le nord), hauteur
    pub obstacle: [f32; 3],
    pub ficelles: bool,
    /// vitesse GPS fausse (reflets), en m/s
    pub gps_v: [f32; 2],
    /// pilote corrigé : la valeur 0x80000 est ignorée, une puce figée devient muette après 25 lectures
    pub pilote_corrige: bool,
}

pub struct Monde {
    pub vol: Vol,
    pub p: Parametres,
    pub def: Defauts,
    pub t: f64,
    n: u64,
    al: Alea,
    pub pos: V3,
    pub vit: V3,
    pub q: Quat,
    pub w: V3,
    pub vents: [f32; 4],
    pub prop: f32,
    pub el: [f32; 2],
    pub volets: f32,
    raf: V3,
    pub manches: Manches,
    pub s: Sorties,
    retard: [Sorties; 2],
    pub energie: f32,
    pub courant: f32,
    pub tension: f32,
    pub alpha: f32,
    pub v_air: f32,
    pub choc: f32,
    pub au_sol: bool,
    biais_g: V3,
    biais_a: V3,
    biais_b: f32,
    pub facteur: f32,
    /// train : 0 rentré, 1 sorti
    pub train: f32,
    gps_err: V3,
    ech: f32,
    mag_err: V3,
    mag_i: V3,
    file_flux: [(f32, f32); 3],
    file_gps: [[f32; 4]; 2],
    pub imu_prec: (V3, V3),
    baro_prec: f32,
    bp0: (f32, u32),
    n_fige: u32,
    /// capacité du pack (Ah) et résistance (ohm)
    pub pack: (f32, f32),
}
const PAS: f32 = 0.001;
impl Monde {
    pub fn neuf(p: Parametres, graine: u64) -> Self {
        let mut al = Alea::neuf(graine);
        let mut g = |k: f32| v3(al.gauss() * k, al.gauss() * k, al.gauss() * k);
        let (bg, ba) = (g(0.01), g(0.12));
        let bb = al.gauss() * 3.0;
        let vol = Vol::default();
        let s = Sorties {
            vents: [0.0; 4],
            prop: 0.0,
            elevon_d: 0.0,
            elevon_g: 0.0,
            volets: 0.0,
            train: 1.0,
            etat: Etat::Desarme,
            alerte: Default::default(),
        };
        // calibrage de l'horizon fait à l'atelier : il reste l'erreur de la table (~0,3°) et la dérive du capteur
        let mut vol = vol;
        let pose = Quat::euler(p.calage.x, p.calage.y, 0.0).inverse();
        let reste = v3(al.gauss(), al.gauss(), al.gauss()) * 0.06;
        vol.att.horizon = pose.tourne(v3(0.0, 0.0, -G)) - v3(0.0, 0.0, -G) + ba + reste;
        let mut g3 = |k: f32| v3(al.gauss(), al.gauss(), al.gauss()) * k;
        let (gps_err, mag_err, mag_i) = (g3(1.2), g3(0.012), g3(0.0006));
        let ech = 1.0 + al.gauss() * 0.03;
        Monde {
            vol,
            p,
            def: Defauts::default(),
            t: 0.0,
            n: 0,
            al,
            pos: v3(0.0, 0.0, -0.1289),
            vit: V3::default(),
            q: Quat::default(),
            w: V3::default(),
            vents: [0.0; 4],
            prop: 0.0,
            el: [0.0; 2],
            volets: 0.0,
            raf: V3::default(),
            manches: Manches::default(),
            s,
            retard: [s; 2],
            energie: 0.0,
            courant: 0.0,
            tension: 16.6,
            alpha: 0.0,
            v_air: 0.0,
            choc: 0.0,
            au_sol: true,
            biais_g: bg,
            biais_a: ba,
            biais_b: bb,
            facteur: 1.0,
            train: 1.0,
            gps_err,
            ech,
            mag_err,
            mag_i,
            file_flux: [(0.0, 0.0); 3],
            file_gps: [[0.0; 4]; 2],
            imu_prec: (V3::default(), V3::default()),
            baro_prec: 0.0,
            bp0: (0.0, 0),
            n_fige: 0,
            pack: (8.0, 0.030),
        }
    }
    /// Tension à vide d'un pack 4S Li-ion (éléments 21700) selon la charge restante.
    pub fn tension_vide(reste: f32) -> f32 {
        const T: [(f32, f32); 9] =
            [(0.0, 2.8), (0.05, 3.05), (0.1, 3.2), (0.2, 3.38), (0.4, 3.58), (0.6, 3.75), (0.8, 3.93), (0.9, 4.03), (1.0, 4.16)];
        let x = borne(reste, 0.0, 1.0);
        for k in 1..T.len() {
            if x <= T[k].0 {
                let (a, b) = (T[k - 1], T[k]);
                return 4.0 * (a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0));
            }
        }
        4.0 * 4.16
    }
    pub fn altitude(&self) -> f32 {
        -self.pos.z - 0.1289
    }
    /// altitude du terrain sous l'avion
    pub fn terrain(&self) -> f32 {
        let o = self.def.obstacle;
        self.def.pente * borne(self.pos.x, 0.0, 400.0) + if self.pos.x > o[0] && self.pos.x < o[1] { o[2] } else { 0.0 }
    }
    /// Force et moment (repère avion) + force spécifique mesurée.
    fn efforts(&mut self) -> (V3, V3) {
        let r = &self.vol.r;
        let p = &self.p;
        let sol = borne((-self.pos.z) / 3.0, 0.15, 1.0);
        let vent = p.vent * sol + self.raf;
        let va = self.q.inverse().tourne(self.vit - vent);
        let v = va.norme();
        self.v_air = va.x.max(0.0);
        let mut f = V3::default();
        let mut m = V3::default();
        let kv = self.tension / r.tension_ref;
        let ouv = borne((self.volets - 0.15) / 0.75, 0.0, 1.0);
        // --- hélices de sustentation, avec la traînée de captation de l'air aspiré de travers
        let ve = if self.pos.z > -0.45 { 1.0 + 0.10 * (1.0 + self.pos.z / 0.45).max(0.0) } else { 1.0 };
        let mut puissance = 6.0;
        for i in 0..4 {
            let u = self.vents[i] * kv;
            let axial = borne(1.0 + va.z * 0.045, 0.55, 1.35); // monter réduit la poussée, descendre l'augmente
            let t = r.poussee_vent * p.poussee[i] * u * u * ouv * ve * axial;
            let (x, y) = VENTS[i];
            let (x, y) = (x - p.cg.x, y - p.cg.y);
            let debit = RHO * 0.01267 * f32::sqrt(t.max(0.0) / (2.0 * RHO * 0.01267));
            let d = v3(-va.x, -va.y, 0.0) * debit;
            let bras = v3(x, y, -0.055);
            let fi = v3(d.x, d.y, -t);
            f += fi;
            m += bras.vect(fi) + v3(0.0, 0.0, SENS[i] * r.k_couple * t);
            puissance += t.max(0.0) * (t.max(0.0)).sqrt() / 0.1762 / 0.50 + 25.0 * u * u * (1.0 - ouv);
        }
        // --- hélice propulsive tripale 8x6 (coefficients typiques, moteur ~1400 tr/min/V)
        let n = 235.0 * self.prop * kv * p.prop;
        let j = if n > 5.0 { va.x / (n * 0.2032) } else { 0.0 };
        let ct = borne(0.146 - 0.070 * j - 0.108 * j * j, -0.04, 0.15);
        let tp = ct * RHO * n * n * 0.001_705;
        f += v3(tp, 0.0, 0.0);
        m += v3(-0.012 * tp, -H_PROP * tp * 1.0, 0.0);
        puissance += borne(0.073 - 0.027 * j, 0.013, 0.08) * RHO * n * n * n * 0.000_346_4 / 0.78;
        // --- aile
        if v > 0.3 {
            let al = va.z.atan2(va.x);
            let be = borne(va.y / v, -1.0, 1.0).asin();
            self.alpha = al;
            let qs = 0.5 * RHO * v * v * SURFACE;
            let (cb, bb) = (CORDE / (2.0 * v.max(3.0)), ENVERGURE / (2.0 * v.max(3.0)));
            let (ed, eg) = (self.el[0], self.el[1]);
            let (prof, gau) = ((ed + eg) * 0.5, (ed - eg) * 0.5);
            let k = 0.82; // rendement des gouvernes
            let sg = |x: f32| 1.0 / (1.0 + (-x).exp());
            let dec = borne(sg((al - 0.27) * 28.0) + sg((-al - 0.21) * 28.0), 0.0, 1.0);
            let cl_l = CL0 + CL_ALPHA * al + CL_Q * borne(self.w.y * cb, -0.1, 0.1) + k * CL_ELEV * prof;
            let (sa, ca) = al.sin_cos();
            let cl = (1.0 - dec) * cl_l + dec * 1.9 * sa * ca;
            let cd0 = (0.0255 + 0.0055 * self.train + 0.035 * self.volets) * p.trainee;
            let cd = (1.0 - dec) * (cd0 + K_INDUIT * cl_l * cl_l) + dec * (0.06 + 1.9 * sa * sa);
            let cy = CY_BETA * be;
            let (l, d) = (qs * cl, qs * cd);
            f += v3(l * sa - d * ca, qs * cy - d * sin_signe(be) * 0.5, -l * ca - d * sa);
            let ad = 1.0 - 0.6 * dec;
            let cm_a = CM0 + (CM_ALPHA + p.aero_cm) * if dec > 0.5 { sa } else { al };
            let cm = cm_a - dec * 0.12 * sin_signe(al) + k * CM_ELEV * prof * ad + CM_Q * borne(self.w.y * cb, -0.15, 0.15);
            let clr = CL_BETA * be
                + k * CL_AIL * gau * ad
                + CL_P * borne(self.w.x * bb, -0.3, 0.3)
                + (0.02 + 0.2 * cl) * borne(self.w.z * bb, -0.3, 0.3);
            let cn = CN_BETA * be
                + k * CN_AIL * gau
                + CN_R * borne(self.w.z * bb, -0.3, 0.3)
                + CN_P * cl.max(0.0) * borne(self.w.x * bb, -0.3, 0.3);
            m += v3(qs * ENVERGURE * clr, qs * CORDE * cm, qs * ENVERGURE * cn) + (-p.cg).vect(v3(0.0, 0.0, -l * ca));
            m += v3(-0.05 * self.w.x, -0.05 * self.w.y, -0.012 * self.w.z); // amortissement de l'air à vitesse nulle
        }
        self.courant = puissance / self.tension.max(9.0);
        (f, m)
    }
    /// Avance d'une milliseconde.
    pub fn pas(&mut self) {
        let dt = PAS;
        let i_ = v3(I_ROULIS, I_TANGAGE, I_LACET) * self.p.inertie;
        let masse = MASSE * self.p.masse;
        // actionneurs : moteurs (inertie), servos (vitesse limitée), une à deux ms de retard
        let c = self.retard[0];
        self.retard[0] = self.retard[1];
        self.retard[1] = self.s;
        for i in 0..4 {
            let t = if c.vents[i] > self.vents[i] { self.p.tau } else { self.p.tau * 1.4 };
            self.vents[i] += (c.vents[i] - self.vents[i]) * dt / t
        }
        let cp = if self.def.prop_morte { 0.0 } else { c.prop };
        self.prop += (cp - self.prop) * dt / 0.12;
        self.el[0] = rampe(self.el[0], c.elevon_d, 8.0 * dt);
        self.el[1] = rampe(self.el[1], c.elevon_g, 8.0 * dt);
        if let Some((i, a)) = self.def.elevon_bloque {
            self.el[i] = a
        }
        self.volets = rampe(self.volets, c.volets, dt / 0.32);
        self.train = rampe(self.train, c.train, dt / 1.1);
        // rafales (bruit coloré)
        let k = dt / 0.9;
        let b = self.p.rafale * f32::sqrt(2.0 * k);
        let g = v3(self.al.gauss(), self.al.gauss(), 0.5 * self.al.gauss()) * b;
        self.raf = self.raf * (1.0 - k) + g;
        let (f, mut m) = self.efforts();
        let mut fm = self.q.tourne(f);
        let mut appui = V3::default();
        self.au_sol = false;
        let terr = self.terrain();
        if self.def.ficelles && self.altitude() > 0.3 {
            appui += v3(0.0, 0.0, (900.0 * (self.altitude() - 0.3) - 30.0 * self.vit.z).max(0.0))
            // quatre ficelles tendues
        }
        // pieds sortis, ou ventre si le train est rentré
        const VENTRE: [[f32; 3]; 3] = [[0.2, 0.0, 0.042], [-0.15, 0.25, 0.036], [-0.15, -0.25, 0.036]];
        for pied in if self.train > 0.9 { PIEDS } else { VENTRE } {
            // train : ressort, amortisseur, frottement
            let b = v3(pied[0], pied[1], pied[2]) - self.p.cg;
            let rm = self.q.tourne(b);
            let h = self.pos.z + rm.z + terr;
            if h > 0.0 {
                let vp = self.vit + self.q.tourne(self.w.vect(b));
                let n = (900.0 * h + 28.0 * vp.z).max(0.0);
                let vt = f32::sqrt(vp.x * vp.x + vp.y * vp.y);
                let fr = (0.6 * n).min(40.0 * vt) / vt.max(1e-4);
                let r = v3(-vp.x * fr, -vp.y * fr, -n);
                appui += r;
                m += b.vect(self.q.inverse().tourne(r));
                if !self.au_sol {
                    self.au_sol = true
                }
                if vp.z > self.choc && self.t > 1.0 {
                    self.choc = vp.z
                }
            }
        }
        fm += appui;
        let acc = fm * (1.0 / masse);
        self.facteur = acc.norme() / G;
        self.vit += (acc + v3(0.0, 0.0, G)) * dt;
        self.pos += self.vit * dt;
        let iw = i_.fois(self.w);
        let dw = m - self.w.vect(iw);
        self.w += v3(dw.x / i_.x, dw.y / i_.y, dw.z / i_.z) * dt;
        self.q = self.q.avance(self.w, dt);
        // batterie Li-ion 4S2P : tension à vide selon la charge restante, puis chute sous l'effort
        self.energie += self.courant * dt / 3600.0;
        self.tension +=
            (Self::tension_vide(1.0 - self.energie / self.pack.0) - self.pack.1 * self.courant - self.tension) * dt / 0.03;
        // capteurs
        let vib = 0.25 + 2.2 * (self.vents[0] + self.vents[1] + self.vents[2] + self.vents[3]) * 0.25 + 0.8 * self.prop;
        let al = &mut self.al;
        let mut br = |k: f32| v3(al.gauss(), al.gauss(), al.gauss()) * k;
        let cal = Quat::euler(self.p.calage.x, self.p.calage.y, self.p.calage.z).inverse();
        let gyro = cal.tourne(self.w) + self.biais_g + br(0.012 * vib);
        let accm = cal.tourne(self.q.inverse().tourne(acc)) + self.biais_a + br(0.55 * vib);
        self.n += 1;
        self.t += dt as f64;
        let n = self.n;
        let baro =
            if n % 20 == 0 { Some(((-self.pos.z + self.biais_b + self.al.gauss() * 0.12) * 12.0).round() / 12.0) } else { None };
        let baro = if self.def.baro_muet || self.def.coeur0 {
            None
        } else if self.def.baro_fige {
            self.n_fige += 1;
            if self.def.pilote_corrige && self.n_fige > 500 {
                None
            } else {
                baro.map(|_| self.baro_prec)
            }
        } else {
            let pousse = self.vents.iter().map(|v| v * v).sum::<f32>() * 0.25;
            let sol = self.def.souffle * pousse / 0.45 * (-self.altitude().max(0.0) / 0.5).exp();
            baro.map(|b| b + self.def.baro_ecart + sol)
        };
        let baro = if self.def.baro_p0 {
            baro.map(|b| {
                let vrai = 101_325.0 * (1.0 - b / 44_330.0f32).powf(1.0 / 0.190_295);
                let p = if self.bp0.1 == 0 && !self.def.pilote_corrige { 82_045.0 } else { vrai };
                if self.bp0.1 < 50 {
                    self.bp0.1 += 1;
                    self.bp0.0 += (p - self.bp0.0) / self.bp0.1 as f32
                }
                elanion_noyau::capteurs::altitude(p, self.bp0.0)
            })
        } else {
            baro
        };
        if let Some(b) = baro {
            self.baro_prec = b
        }
        let pitot = if n % 20 == 10 && !self.def.pitot_mort && !self.def.coeur0 {
            let v = self.v_air;
            let b = self.al.gauss() * 0.9;
            Some(if let Some(p) = self.def.pitot_fige {
                p + 3.0 + b
            } else if let Some((p, h)) = self.def.pitot_piege {
                p + 12.0 * (self.altitude() - h) + 3.0 + b
            } else {
                0.5 * RHO * v * v + 3.0 + b
            })
        } else {
            None
        };
        let manches = if n % 7 == 0 && !self.def.radio_coupee && !self.def.coeur0 { Some(self.manches) } else { None };
        // capteur optique + laser sous le ventre : 100 Hz, 30 ms de retard, bruit, erreur d'échelle, muet au-delà de 11 m
        let flux = if n % 10 == 3 && !self.def.optique_morte && !self.def.coeur0 {
            let vb = self.q.inverse().tourne(self.vit - v3(self.def.eau[0], self.def.eau[1], 0.0));
            let cosi = self.q.inverse().tourne(v3(0.0, 0.0, 1.0)).z;
            let h = (-self.pos.z - terr - 0.035) / cosi.max(0.3);
            let ok = h > 0.02 && h < 11.0 && cosi > 0.8;
            let hs = h.max(0.05);
            self.file_flux.rotate_right(1);
            self.file_flux[0] = (vb.x / hs + self.w.y, vb.y / hs - self.w.x);
            let f = self.file_flux[2];
            let (a, b) = (f.0 * self.ech + self.al.gauss() * 0.035, f.1 * self.ech + self.al.gauss() * 0.035);
            let hm = h * (1.0 + 0.004 * self.al.gauss()) + 0.012 * self.al.gauss();
            Some(if let Some(x) = self.def.laser_bloque {
                Flux { h: Some(x + 0.003 * self.al.gauss()), f: None }
            } else {
                Flux {
                    h: if ok { Some(hm) } else { None },
                    f: if ok && h > 0.08 && a.abs().max(b.abs()) < 6.5 { Some((a, b)) } else { None },
                }
            })
        } else {
            None
        };
        // GPS : 10 Hz, 0,1 s de retard, erreur lente d'environ 1,2 m
        let gps = if n % 100 == 50 && !self.def.gps_mort && !self.def.coeur0 {
            let k = 0.1 / 40.0;
            let g = v3(self.al.gauss(), self.al.gauss(), 0.0) * (1.2 * f32::sqrt(2.0 * k));
            self.gps_err = self.gps_err * (1.0 - k) + g;
            self.file_gps[1] = self.file_gps[0];
            self.file_gps[0] = [
                self.pos.x + self.gps_err.x + self.def.gps_saut[0],
                self.pos.y + self.gps_err.y + self.def.gps_saut[1],
                self.vit.x + self.def.gps_v[0] + self.al.gauss() * 0.07,
                self.vit.y + self.def.gps_v[1] + self.al.gauss() * 0.07,
            ];
            let f = self.file_gps[1];
            const M: f64 = 0.011_131_95;
            Some(Fix {
                ok: true,
                sats: 14,
                lat: 489_000_000 + (f[0] as f64 / M) as i32,
                lon: 61_000_000 + (f[1] as f64 / (M * 48.9f64.to_radians().cos())) as i32,
                prec: 1.4,
                prec_v: 0.25,
                vn: f[2],
                ve: f[3],
                vb: self.vit.z,
            })
        } else {
            None
        };
        // boussole : reste d'étalonnage, plus une perturbation proportionnelle au courant des moteurs
        let mag = if n % 20 == 5 && !self.def.mag_morte && !self.def.coeur0 {
            let c = v3(0.21 * 0.035f32.cos(), 0.21 * 0.035f32.sin(), 0.43);
            Some(
                self.q.inverse().tourne(c)
                    + self.mag_err
                    + self.mag_i * self.courant
                    + v3(self.al.gauss(), self.al.gauss(), self.al.gauss()) * 0.004,
            )
        } else {
            None
        };
        let tension = if self.def.tension_nulle { 0.0 } else { self.tension + self.al.gauss() * 0.03 };
        let (gyro, accm) = if self.def.imu_morte {
            (V3::default(), V3::default())
        } else if self.def.imu_figee {
            self.imu_prec
        } else {
            (gyro, accm)
        };
        self.imu_prec = (gyro, accm);
        self.s = self.vol.pas(&Entrees { dt, gyro, acc: accm, baro, pitot, tension, flux, gps, mag, manches });
    }
    pub fn avance(&mut self, s: f32) {
        for _ in 0..(s / PAS) as u32 {
            self.pas()
        }
    }
}
fn sin_signe(x: f32) -> f32 {
    x.sin()
}
