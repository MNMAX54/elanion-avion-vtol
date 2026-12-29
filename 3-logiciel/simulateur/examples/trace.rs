//! cargo run --release --example trace : déroule la mission et affiche une ligne toutes les 0,5 s.
use elanion_noyau::maths::*;
use elanion_simulateur::{mission::Mission, Parametres};
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).filter_map(|x| x.parse().ok()).collect();
    let p = Parametres {
        vent: v3(-a.first().unwrap_or(&0.0), *a.get(1).unwrap_or(&0.0), 0.0),
        rafale: *a.get(2).unwrap_or(&0.0),
        ..Default::default()
    };
    let cas = a.get(3).copied();
    let p = cas.map(|g| Parametres::tire(g as u64)).unwrap_or(p);
    println!("{p:.3?}");
    let mut m = Mission::neuve(p, cas.unwrap_or(1.0) as u64);
    let mut i = 0;
    while m.pas() && m.m.t < 200.0 {
        i += 1;
        if i % 25 == 0 {
            let w = &m.m;
            let v = &w.vol;
            println!("{:6.1} {:?}/{:?} h{:5.1} c{:5.1} vz{:5.2} Va{:5.1} | r{:6.1} t{:6.1} (est {:4.1}) l{:6.1} a{:5.1} | V {:.2} {:.2} {:.2} {:.2} P {:.2} E {:5.1} {:5.1} vol {:.1} | {:4.1}A {:.1}V", w.t, v.etat, v.alerte, w.altitude(), v.alt_cible, -w.vit.z, w.v_air, deg(w.q.roulis()), deg(w.q.tangage()), deg(v.att.q.tangage()), deg(w.q.lacet()), deg(w.alpha), w.vents[0], w.vents[1], w.vents[2], w.vents[3], w.prop, deg(w.el[0]), deg(w.el[1]), w.volets, w.courant, w.tension)
        }
    }
    println!("{:?}", m.b);
}
