//! Suivi détaillé d'un stationnaire dans le vent : tenue.rs [vent] [cap du vent] [graine] [hauteur]
use elanion_noyau::{maths::*, Manches};
use elanion_simulateur::{Monde, Parametres};
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).filter_map(|x| x.parse().ok()).collect();
    let g = |i: usize, d: f32| *a.get(i).unwrap_or(&d);
    let (v, c) = (g(0, 6.0), g(1, 37.0).to_radians());
    let mut m = Monde::neuf(
        Parametres { vent: v3(-v * c.cos(), -v * c.sin(), 0.0), rafale: v * 0.2, ..Default::default() },
        g(2, 3.0) as u64,
    );
    m.avance(3.0);
    m.manches = Manches { arme: true, ..Default::default() };
    m.avance(1.5);
    m.manches.gaz = 0.9;
    while m.altitude() < g(3, 3.0) && m.t < 40.0 {
        m.avance(0.05)
    }
    m.manches.gaz = 0.5;
    for i in 0..60 {
        m.avance(0.5);
        if i % 2 == 0 {
            let w = &m.vol;
            println!("{:5.1} pos {:6.2} {:6.2} est {:6.2} {:6.2} cible {:6.2} {:6.2} | v {:5.2} {:5.2} est {:5.2} {:5.2} | r {:5.1} t {:5.1} cap {:6.1} est {:6.1} | P {:.2} Va {:4.1} h {:.2} opt {} gps {} V {:.2} {:.2} {:.2} {:.2}", m.t, m.pos.x, m.pos.y, w.pos.p[0], w.pos.p[1], w.pos_cible[0], w.pos_cible[1], m.vit.x, m.vit.y, w.pos.v[0], w.pos.v[1], deg(m.q.roulis()), deg(m.q.tangage()), deg(m.q.lacet()), deg(w.att.q.lacet()), m.prop, m.v_air, m.altitude(), w.pos.optique() as u8, w.pos.gps() as u8, m.vents[0], m.vents[1], m.vents[2], m.vents[3])
        }
    }
}
