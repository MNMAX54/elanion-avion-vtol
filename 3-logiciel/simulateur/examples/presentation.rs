//! Vols filmés pour la vidéo de présentation : presentation.rs vol|retour. 24 lignes par seconde, le vrai programme de vol pilote.
//! t, position, quaternion, volets, 4 moteurs, hélice arrière, élevons, état, train, vitesse de roulis, vitesse air, tangage, radio coupée.
use elanion_noyau::{maths::*, Etat, Figure, Manches};
use elanion_simulateur::{Monde, Parametres};
fn main() {
    let retour = std::env::args().nth(1).as_deref() == Some("retour");
    let mut m = Monde::neuf(Parametres { vent: v3(-1.5, 0.5, 0.0), rafale: 0.2, ..Default::default() }, 2);
    let (mut i, mut c) = (0u32, 0.0f32);
    while m.t < if retour { 150.0 } else { 75.0 } {
        let t = m.t as f32;
        let monte = m.altitude() < 10.0 && c == 0.0 && t < 16.0;
        let entre = |a: f32, b: f32| c > a && c < b;
        m.manches = Manches {
            arme: t > 3.2,
            gaz: if t < 5.0 {
                0.0
            } else if monte {
                0.95
            } else if c > 0.0 {
                0.55
            } else {
                0.5
            },
            avion: t > 19.0,
            tangage: if entre(3.0, if retour { 7.5 } else { 11.0 }) { -1.0 } else { 0.0 },
            roulis: if retour && entre(11.0, 15.0) { 0.75 } else { 0.0 },
            figure: if !retour && entre(14.0, 15.0) {
                Figure::Tonneau
            } else if !retour && entre(23.0, 24.0) {
                Figure::Looping
            } else {
                Figure::Aucune
            },
            ..Default::default()
        };
        m.def.radio_coupee = retour && c > 32.0;
        if m.vol.etat == Etat::Croisiere || c > 0.0 {
            c += 1.0 / 24.0
        }
        while m.t < (i as f64 + 1.0) / 24.0 {
            m.pas()
        }
        i += 1;
        println!(
            "{:.3} {:.4} {:.4} {:.4} {:.5} {:.5} {:.5} {:.5} {:.3} {:.3} {:.3} {:.3} {:.3} {:.3} {:.4} {:.4} {} {:.3} {:.3} {:.2} {:.2} {}",
            m.t, m.pos.x, m.pos.y, m.pos.z, m.q.w, m.q.v.x, m.q.v.y, m.q.v.z, m.volets, m.vents[0], m.vents[1], m.vents[2],
            m.vents[3], m.prop, m.el[0], m.el[1], m.vol.etat as u8, m.train, m.w.x, m.v_air, deg(m.q.tangage()), m.def.radio_coupee as u8
        );
    }
}
