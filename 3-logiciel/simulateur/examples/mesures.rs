//! cargo run --release --example mesures : précision du stationnaire et autonomie, mesurées avec le vrai programme.
use elanion_noyau::{maths::*, Alerte, Etat, Manches, Mode};
use elanion_simulateur::{Monde, Parametres};
fn pret(p: Parametres, g: u64, h: f32) -> Monde {
    let mut m = Monde::neuf(p, g);
    m.avance(3.0);
    m.manches = Manches { arme: true, ..Default::default() };
    m.avance(1.5);
    m.manches.gaz = 0.9;
    let mut t = 0.0;
    while m.altitude() < h && t < 40.0 {
        m.avance(0.05);
        t += 0.05
    }
    m.manches.gaz = 0.5;
    m
}
fn main() {
    println!("--- stationnaire pendant 60 s, mains lâchées");
    for (v, h, nom) in [
        (0.0, 3.0, "3 m, sans vent"),
        (3.0, 3.0, "3 m, vent 3 m/s"),
        (5.0, 3.0, "3 m, vent 5 m/s"),
        (6.0, 3.0, "3 m, vent 6 m/s + rafales"),
        (3.0, 25.0, "25 m (GPS), vent 3 m/s"),
    ] {
        for sans in if std::env::args().count() > 1 { vec![false] } else { vec![false, true] } {
            let mut m = pret(
                Parametres { vent: v3(-v * 0.8, -v * 0.6, 0.0), rafale: v * 0.2, ..Default::default() },
                std::env::args().nth(1).and_then(|x| x.parse().ok()).unwrap_or(3),
                h,
            );
            m.def.optique_morte = sans;
            m.def.gps_mort = sans;
            m.avance(9.0);
            let (o, mut loin, mut dh, mut inc, mut s, mut n) = (m.pos, 0f32, 0f32, 0f32, 0f32, 0f32);
            for _ in 0..600 {
                m.avance(0.1);
                let d = f32::hypot(m.pos.x - o.x, m.pos.y - o.y);
                loin = loin.max(d);
                dh = dh.max((m.pos.z - o.z).abs());
                inc = inc.max(m.q.roulis().abs().max(m.q.tangage().abs()));
                s += d * d;
                n += 1.0
            }
            println!(
                "{nom:28} {} : écart max {:6.2} m, moyen {:6.2} m, hauteur ±{:4.2} m, inclinaison {:4.1}°, {:.0} A",
                if sans { "ancienne version" } else { "tenue de position" },
                loin,
                (s / n).sqrt(),
                dh,
                deg(inc),
                m.courant
            );
        }
    }
    if std::env::args().count() > 1 {
        return;
    }
    println!("--- autonomie en vol d'avion jusqu'à l'alerte batterie");
    for (gaz, mode, nom) in [
        (0.0, Mode::Eco, "économique"),
        (0.0, Mode::Assiste, "assisté, gaz au minimum"),
        (0.5, Mode::Assiste, "assisté, mi-gaz"),
        (0.8, Mode::Assiste, "assisté, gaz à 80 %"),
    ] {
        let mut m = pret(Parametres::default(), 5, 20.0);
        m.manches.avion = true;
        m.avance(20.0);
        m.manches.gaz = gaz;
        m.manches.mode = mode;
        let mut t = 20.0;
        while m.vol.alerte != Alerte::Batterie && m.vol.alerte != Alerte::Maison && t < 9000.0 {
            m.manches.roulis = 0.245 / if mode == Mode::Eco { m.vol.r.gite_eco } else { m.vol.r.gite_max };
            m.avance(1.0);
            t += 1.0;
            if t > 40.0 && m.vol.etat != Etat::Croisiere {
                println!("  sorti du vol d'avion à {t} s : {:?} {:?}", m.vol.etat, m.vol.alerte);
                break;
            }
        }
        println!(
            "{nom:24} {:5.0} min, {:4.1} km, {:.0} km/h, {:.1} A, {:.2} Ah consommés, {:.1} V (à vide estimé {:.1})",
            t / 60.0,
            m.v_air * t / 1000.0,
            m.v_air * 3.6,
            m.courant,
            m.energie,
            m.tension,
            m.vol.bat.vide
        );
    }
}
