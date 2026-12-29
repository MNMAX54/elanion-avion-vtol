//! cargo run --release --example modes [v_eco] : règle le mode économique et le pilotage manuel sur des avions « mal construits ».
use elanion_noyau::{maths::*, Alerte, Etat, Manches, Mode};
use elanion_simulateur::{Monde, Parametres};
fn avion(p: Parametres, g: u64, h: f32, ve: f32) -> Option<Monde> {
    let mut m = Monde::neuf(p, g);
    m.vol.r.v_eco = ve;
    m.avance(6.0);
    m.manches = Manches { arme: true, ..Default::default() };
    m.avance(1.5);
    m.manches.gaz = 0.9;
    let mut t = 0.0;
    while m.altitude() < h && t < 60.0 {
        m.avance(0.05);
        t += 0.05
    }
    m.manches.gaz = 0.5;
    m.manches.avion = true;
    m.avance(20.0);
    (m.vol.etat == Etat::Croisiere).then_some(m)
}
/// Pilote simulé : il voit l'inclinaison avec 0,2 s de retard et corrige dix fois par seconde, comme une personne moyenne.
fn pilote(m: &mut Monde, vu: &mut [(f32, f32); 3], r: f32, t: f32) {
    vu.rotate_right(1);
    vu[0] = (m.q.roulis(), m.q.tangage());
    let (a, b) = vu[2];
    m.manches.roulis = borne(1.1 * (r - a), -1.0, 1.0);
    m.manches.tangage = borne(-1.8 * (t - b), -1.0, 1.0);
    m.avance(0.1)
}
fn partage<T: Send + 'static>(n: u64, f: impl Fn(u64) -> Option<T> + Send + Copy + 'static) -> Vec<T> {
    let fils: Vec<_> = (0..8).map(|k| std::thread::spawn(move || (k..n).step_by(8).filter_map(f).collect::<Vec<_>>())).collect();
    fils.into_iter().flat_map(|f| f.join().unwrap()).collect()
}
fn main() {
    let base = elanion_noyau::reglages::Reglages::DEFAUT;
    let a: Vec<f32> = std::env::args().skip(1).filter_map(|x| x.parse().ok()).collect();
    println!("--- éco : consommation en ligne droite, moyenne sur 100 s (assisté gaz en bas pour comparer)");
    for tr in [1.0, 1.5] {
        for (raf, w) in [(0.0, 0.0), (0.8, 4.0)] {
            let l: Vec<_> = [0.0f32, 11.4, 11.8, 12.2, 12.6, 13.0, 13.5]
                .into_iter()
                .map(|v| {
                    std::thread::spawn(move || {
                        let p = Parametres { trainee: tr, rafale: raf, vent: v3(-w, 0.0, 0.0), ..Default::default() };
                        let mut m = avion(p, 5, 40.0, if v > 0.0 { v } else { 12.0 }).unwrap();
                        m.manches.mode = if v > 0.0 { Mode::Eco } else { Mode::Assiste };
                        m.manches.gaz = 0.0;
                        m.avance(25.0);
                        let (e, mut vit) = (m.energie, 0.0);
                        for _ in 0..1000 {
                            m.avance(0.1);
                            vit += m.v_air / 1000.0
                        }
                        if m.vol.etat != Etat::Croisiere {
                            return format!("{v}: sorti");
                        }
                        format!("{v}: {:.1} m/s {:.2} A", vit, (m.energie - e) * 36.0)
                    })
                })
                .collect();
            println!(
                "traînée x{tr}, rafales {raf} : {}",
                l.into_iter().map(|f| f.join().unwrap()).collect::<Vec<_>>().join(" | ")
            )
        }
    }
    for v in if a.is_empty() { vec![base.v_eco] } else { a } {
        let r = partage(400, move |g| {
            let mut m = avion(Parametres::tire(g + 3000), g, 35.0, v)?;
            m.manches.mode = Mode::Eco;
            let (mut sauve, mut vm, mut vit) = (false, 99f32, 0f32);
            for i in 0..700 {
                let t = i as f32 * 0.1;
                m.manches.roulis = if (15.0..27.0).contains(&t) {
                    1.0
                } else if (30.0..42.0).contains(&t) {
                    -1.0
                } else {
                    0.0
                };
                m.manches.tangage = if (48.0..60.0).contains(&t) { -1.0 } else { 0.0 };
                m.avance(0.1);
                sauve |= m.vol.etat != Etat::Croisiere;
                if t > 8.0 {
                    vm = vm.min(m.v_air);
                    vit += m.v_air / 620.0
                }
            }
            Some((g, sauve, vm, vit, m.p.rafale))
        });
        println!(
            "v_eco {v}: {} vols, {} rattrapés {:?}, moyenne {:.1}, mini {:.1} m/s",
            r.len(),
            r.iter().filter(|x| x.1).count(),
            r.iter().filter(|x| x.1).map(|x| (x.0, x.4)).take(6).collect::<Vec<_>>(),
            r.iter().map(|x| x.3).sum::<f32>() / r.len() as f32,
            r.iter().map(|x| x.2).fold(99., f32::min)
        )
    }
    {
        let r = partage(400, move |g| {
            let mut m = avion(Parametres::tire(g + 3000), g, 60.0, 12.0)?;
            m.manches.mode = Mode::Manuel;
            m.manches.gaz = 0.6;
            let mut vu = [(0.0, 0.1); 3];
            let (mut pire, mut ec, mut nmax) = (0f32, 0f32, 0f32);
            for i in 0..600 {
                let c = if (150..300).contains(&i) { 0.5 } else { 0.0 };
                pilote(&mut m, &mut vu, c, 0.12);
                pire = pire.max(m.q.tangage().abs()).max(m.q.roulis().abs());
                nmax = nmax.max(m.facteur);
                ec += (m.q.tangage() - 0.12).abs() / 600.0;
                if m.vol.etat != Etat::Croisiere {
                    return Some((g, 9.0, ec, nmax, m.p));
                }
            }
            Some((g, pire, ec, nmax, m.p))
        });
        let rate: Vec<_> = r.iter().filter(|x| x.1 > 1.0).collect();
        println!(
            "manuel : {} vols, {} perdent le contrôle, écart de tangage moyen {:.1}°, {:.1} g au plus ; cg {:?}",
            r.len(),
            rate.len(),
            deg(r.iter().map(|x| x.2).sum::<f32>() / r.len() as f32),
            r.iter().map(|x| x.3).fold(0., f32::max),
            rate.iter().map(|x| (x.0, x.4.cg.x, x.4.aero_cm)).take(5).collect::<Vec<_>>()
        )
    }
    let _ = Alerte::Aucune;
}
