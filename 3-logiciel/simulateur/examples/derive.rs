//! Tenue de position en mode drone, hélice arrière arrêtée : écart sur 30 s, mains lâchées, 24 tirages par force de vent.
use elanion_noyau::{maths::*, Manches};
use elanion_simulateur::{Monde, Parametres};
fn un(v: f32, h: f32, g: u64) -> (f32, f32, f32, f32) {
    let c = g as f32 * 0.7;
    let mut m = Monde::neuf(Parametres { vent: v3(-v * c.cos(), -v * c.sin(), 0.0), rafale: v * 0.2, ..Default::default() }, g);
    m.avance(3.0);
    m.manches = Manches { arme: true, ..Default::default() };
    m.avance(1.5);
    m.manches.gaz = 0.9;
    while m.altitude() < h && m.t < 40.0 {
        m.avance(0.05)
    }
    m.manches.gaz = 0.5;
    m.avance(9.0);
    let o = m.pos;
    let (mut d, mut dh, mut i, mut a) = (0f32, 0f32, 0f32, 0f32);
    for _ in 0..300 {
        m.avance(0.1);
        d = d.max((m.pos.x - o.x).hypot(m.pos.y - o.y));
        dh = dh.max((m.pos.z - o.z).abs());
        i = i.max(m.q.roulis().abs().max(m.q.tangage().abs()));
        a += m.courant / 300.0
    }
    (d, dh, deg(i), a)
}
fn main() {
    for h in [3.0, 15.0] {
        for v in [0.0, 2.0, 3.0, 4.0, 5.0, 6.0] {
            let f: Vec<_> =
                (0..6).map(|k| std::thread::spawn(move || (0..4).map(|j| un(v, h, k * 4 + j + 1)).collect::<Vec<_>>())).collect();
            let mut r: Vec<_> = f.into_iter().flat_map(|x| x.join().unwrap()).collect();
            r.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mx = |f: fn(&(f32, f32, f32, f32)) -> f32| r.iter().map(f).fold(0f32, f32::max);
            println!(
                "h {h:4.0} m, vent {v} m/s : écart typique {:.2} m, pire {:.2} m | hauteur ±{:.2} m | incliné {:.0}° | {:.0} A",
                r[12].0,
                r[23].0,
                mx(|x| x.1),
                mx(|x| x.2),
                r.iter().map(|x| x.3).sum::<f32>() / 24.0
            )
        }
    }
}
