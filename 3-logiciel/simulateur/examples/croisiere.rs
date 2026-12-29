//! croisiere.rs N : rejoue la partie vol d'avion de la mission aléatoire n° N, dix lignes par seconde autour de la fin.
use elanion_noyau::maths::*;
use elanion_simulateur::{mission::Mission, Parametres};
fn main() {
    let g: u64 = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut x = Mission::neuve(Parametres::tire(g), g);
    let mut l = vec![];
    let mut n = 0;
    while x.pas() && x.m.t < 240.0 {
        n += 1;
        if n % 10 == 0 {
            let m = &x.m;
            let w = &m.vol;
            l.push(format!("{:5.1} {:?}/{:?} h{:5.1} cible{:5.1} V{:5.1} est{:5.1} vz{:5.1} | r{:5.1} t{:5.1} a{:5.1} n{:.1} | P cmd {:.2} | manches r{:.1} t{:.1} g{:.1}", m.t, w.etat, w.alerte, m.altitude(), w.alt_cible, m.v_air, w.v_air, -m.vit.z, deg(m.q.roulis()), deg(m.q.tangage()), deg(m.alpha), m.facteur, m.s.prop, m.manches.roulis, m.manches.tangage, m.manches.gaz))
        }
    }
    for s in &l[l.len().saturating_sub(45)..] {
        println!("{s}")
    }
}
