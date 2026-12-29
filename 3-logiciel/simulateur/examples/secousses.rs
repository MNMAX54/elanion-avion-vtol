//! Agitation en stationnaire selon la hauteur : vitesse de roulis maxi et inclinaison, sur 40 s.
use elanion_noyau::{maths::*, Manches};
use elanion_simulateur::{Monde, Parametres};
fn main() {
    let v: f32 = std::env::args().nth(1).and_then(|x| x.parse().ok()).unwrap_or(1.6);
    for h in [2.0f32, 5.0, 8.0, 10.0, 10.8, 12.0, 20.0] {
        let (mut p, mut i, mut d, mut quand) = (0f32, 0f32, 0f32, 0.0);
        for g in [2u64, 7, 9] {
            let mut m = Monde::neuf(Parametres { vent: v3(-v * 0.95, v * 0.3, 0.0), rafale: 0.13 * v, ..Default::default() }, g);
            m.avance(3.2);
            m.manches = Manches { arme: true, ..Default::default() };
            m.avance(1.8);
            m.manches.gaz = 0.95;
            while m.altitude() < h && m.t < 40.0 {
                m.avance(0.05)
            }
            m.manches.gaz = 0.5;
            m.avance(7.0);
            let o = m.pos;
            for _ in 0..40_000 {
                m.pas();
                if m.w.x.abs() > p {
                    p = m.w.x.abs();
                    quand = m.t
                }
                i = i.max(m.q.roulis().abs().max(m.q.tangage().abs()));
                d = d.max((m.pos.x - o.x).hypot(m.pos.y - o.y))
            }
        }
        println!(
            "hauteur {h:4.1} m : roulis max {:4.0} °/s (à {quand:.1} s), inclinaison max {:4.1}°, écart {d:.2} m",
            deg(p),
            deg(i)
        )
    }
}
