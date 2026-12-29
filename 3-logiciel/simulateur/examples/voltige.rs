//! voltige.rs [tonneau|looping|manuel|maison] : suit une figure ou un retour automatique.
use elanion_noyau::{maths::*, Etat, Figure, Manches};
use elanion_simulateur::{Monde, Parametres};
fn main() {
    let q = std::env::args().nth(1).unwrap_or("tonneau".into());
    let v: f32 = std::env::args().nth(2).and_then(|x| x.parse().ok()).unwrap_or(2.0);
    let mut m = Monde::neuf(Parametres { vent: v3(-v * 0.8, v * 0.6, 0.0), rafale: v * 0.2, ..Default::default() }, 4);
    m.avance(3.0);
    m.manches = Manches { arme: true, ..Default::default() };
    m.avance(1.5);
    m.manches.gaz = 0.9;
    while m.altitude() < 15.0 && m.t < 40.0 {
        m.avance(0.05)
    }
    m.manches.gaz = 0.5;
    m.avance(2.0);
    m.manches.avion = true;
    while m.vol.etat != Etat::Croisiere && m.t < 60.0 {
        m.avance(0.1)
    }
    m.manches.tangage = -1.0;
    m.avance(13.0);
    m.manches.tangage = 0.0;
    m.avance(3.0);
    let dit = |m: &Monde| {
        let w = &m.vol;
        println!("{:6.1} {:?}/{:?} h{:6.1} V{:5.1} vz{:5.1} | r{:7.1} t{:6.1} | p{:5.1} q{:5.1} | n{:4.1} a{:6.1} | P{:.2} E{:5.1} {:5.1} | train {:.1} volets {:.1} | dist {:.0}", m.t, w.etat, w.alerte, m.altitude(), m.v_air, -m.vit.z, deg(m.q.roulis()), deg(m.q.tangage()), m.w.x, m.w.y, m.facteur, deg(m.alpha), m.prop, deg(m.el[0]), deg(m.el[1]), m.train, m.volets, m.pos.x.hypot(m.pos.y))
    };
    dit(&m);
    let (mut n, pas) = (0, if q == "maison" { 3.0 } else { 0.2 });
    match q.as_str() {
        "looping" => m.manches.figure = Figure::Looping,
        "tonneau" => m.manches.figure = Figure::Tonneau,
        "maison" => m.def.radio_coupee = true,
        _ => {
            m.manches.acro = true;
            m.manches.gaz = 0.9;
            m.manches.roulis = 1.0
        }
    }
    while n < if q == "maison" { 60 } else { 45 } && !(n > 5 && m.vol.etat == Etat::Desarme) {
        m.avance(pas);
        if q == "manuel" && n == 14 {
            m.manches.roulis = 0.0;
            m.manches.acro = false;
            m.manches.gaz = 0.5
        }
        dit(&m);
        n += 1
    }
}
