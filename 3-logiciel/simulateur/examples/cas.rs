//! cas.rs N : rejoue le retour automatique n° N des tirages aléatoires.
use elanion_noyau::{maths::*, Etat, Manches};
use elanion_simulateur::{Monde, Parametres};
fn main() {
    let g: u64 = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut m = Monde::neuf(Parametres::tire(g + 500), g);
    let mut t = 0.0;
    while (!m.vol.att.calibre || t < 3.0) && t < 12.0 {
        m.avance(0.1);
        t += 0.1
    }
    m.manches = Manches { arme: true, ..Default::default() };
    m.avance(1.5);
    m.manches.gaz = 0.9;
    t = 0.0;
    while m.altitude() < 14.0 && t < 30.0 {
        m.avance(0.05);
        t += 0.05
    }
    m.manches.gaz = 0.5;
    m.avance(2.0);
    m.manches.avion = true;
    m.avance(20.0);
    m.manches.roulis = (g % 5) as f32 * 0.2 - 0.4;
    m.avance(6.0 + (g % 7) as f32 * 4.0);
    m.def.radio_coupee = true;
    t = 0.0;
    let pas: f32 = std::env::args().nth(2).and_then(|x| x.parse().ok()).unwrap_or(3.0);
    while m.vol.etat != Etat::Desarme && t < 220.0 {
        m.avance(pas);
        t += pas;
        let w = &m.vol;
        println!("{t:5.1} {:?}/{:?} h{:5.1} V{:5.1} vz{:5.1} dist {:6.1} pos {:6.1} {:6.1} est {:6.1} {:6.1} cap {:5.0}/{:5.0} r{:5.1} t{:5.1} n{:.1} P{:.2} train {:.1} {:.1}V opt{} choc {:.2} force {:.2}", w.etat, w.alerte, m.altitude(), m.v_air, -m.vit.z, m.pos.x.hypot(m.pos.y), m.pos.x, m.pos.y, w.pos.p[0], w.pos.p[1], deg(m.q.lacet()), deg(w.att.q.lacet()), deg(m.q.roulis()), deg(m.q.tangage()), m.facteur, m.prop, m.train, m.tension, w.pos.optique() as u8, m.choc, m.vents[0])
    }
}
