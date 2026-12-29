//! Compare la robustesse de deux versions de l'avion : beaucoup d'avions « mal construits », bien plus que les essais automatiques.
//! `cargo run --release --example robustesse -- 2400 1600`. Avec `verifie` en plus, s'arrête en erreur si trop de vols échouent.
use elanion_noyau::{Etat, Manches};
use elanion_simulateur::{mission::Mission, Monde, Parametres};
const FILS: usize = 8;
fn partage<T: Send + 'static>(n: usize, f: fn(u64) -> T) -> Vec<T> {
    let fils: Vec<_> =
        (0..FILS).map(|k| std::thread::spawn(move || (k..n).step_by(FILS).map(|g| f(g as u64)).collect::<Vec<_>>())).collect();
    fils.into_iter().flat_map(|f| f.join().unwrap()).collect()
}
/// (réussie, avion perdu, étape atteinte, graine)
fn mission(g: u64) -> (bool, bool, u8, u64) {
    let (b, m) = Mission::neuve(Parametres::tire(g), g).tout();
    let sain = b.reussi
        || (m.vol.etat == Etat::Stationnaire && m.altitude() > 8.0 && m.q.roulis().abs() < 0.3 && m.q.tangage().abs() < 0.35);
    (b.reussi, !sain, b.etape, g)
}
/// (posé près du départ, avion perdu, refus au sol, graine)
fn retour(g: u64) -> (bool, bool, bool, u64) {
    let mut m = Monde::neuf(Parametres::tire(g + 500), g);
    let mut t = 0.0;
    while (!m.vol.att.calibre || t < 3.0) && t < 12.0 {
        m.avance(0.1);
        t += 0.1
    }
    m.manches = Manches { arme: true, ..Default::default() };
    m.avance(1.5);
    if m.vol.etat != Etat::Sol {
        return (false, false, true, g);
    }
    m.manches.gaz = 0.9;
    let mut t = 0.0;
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
    let mut t = 0.0;
    while m.vol.etat != Etat::Desarme && t < 220.0 {
        m.avance(0.1);
        t += 0.1
    }
    m.avance(1.5);
    let debout = m.altitude() < 0.2 && m.q.roulis().abs() < 0.25 && m.q.tangage().abs() < 0.25;
    let ecart = f32::sqrt(m.pos.x * m.pos.x + m.pos.y * m.pos.y);
    (debout && ecart <= 8.0, !debout, false, g)
}
fn main() {
    let a: Vec<usize> = std::env::args().skip(1).filter_map(|x| x.parse().ok()).collect();
    let (n, k) = (a.first().copied().unwrap_or(2400), a.get(1).copied().unwrap_or(1600));
    let m = partage(n, mission);
    let etapes = (0..12u8).map(|e| m.iter().filter(|x| !x.0 && x.2 == e).count()).collect::<Vec<_>>();
    let r = partage(k, retour);
    let pc = |x: usize, n: usize| 100.0 * x as f32 / n.max(1) as f32;
    let (mr, mp) = (m.iter().filter(|x| !x.0).count(), m.iter().filter(|x| x.1).count());
    let (rr, rp, rs) = (r.iter().filter(|x| !x.0).count(), r.iter().filter(|x| x.1).count(), r.iter().filter(|x| x.2).count());
    println!(
        "missions ratees {mr}/{n} ({:.2} %) dont perdus {mp} | retours rates {rr}/{k} ({:.2} %) dont perdus {rp}, refus au sol {rs} | echecs par etape {etapes:?}",
        pc(mr, n),
        pc(rr, k)
    );
    // repères de l'avion d'origine : 0,4 % de missions ratées, 0,8 % de retours ratés
    let trop = pc(mr, n) > 2.0 || pc(mp, n) > 0.6 || pc(rr, k) > 3.0 || rp * 200 > k;
    if std::env::args().any(|x| x == "verifie") {
        if trop {
            eprintln!("Trop de vols simulés échouent : ne vole pas avec ce réglage.");
            std::process::exit(1)
        }
        println!("Taux d'échec acceptable.")
    }
    if std::env::args().any(|x| x == "graines") {
        println!("graines perdues {:?}", m.iter().filter(|x| x.1).map(|x| x.3).collect::<Vec<_>>())
    }
}
