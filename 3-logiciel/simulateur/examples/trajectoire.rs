//! Trajectoire pour la vidéo : 24 images/s, le vrai programme de vol pilote.
//! Une ligne = t, position, quaternion, volets, moteurs, élevons, état, train, vitesse de roulis.
use elanion_noyau::{maths::v3, Etat, Figure, Manches};
use elanion_simulateur::{Monde, Parametres};
fn main() {
    let mut m = Monde::neuf(Parametres { vent: v3(-1.5, 0.5, 0.0), rafale: 0.2, ..Default::default() }, 2);
    let (mut i, mut c) = (0u32, 0.0f32);
    while m.t < 75.0 {
        let t = m.t as f32;
        let monte = m.altitude() < 10.0 && c == 0.0 && t < 16.0;
        m.manches = if t < 3.2 {
            Manches::default()
        } else {
            Manches {
                arme: true,
                gaz: if t < 5.0 {
                    0.0
                } else if monte {
                    0.95
                } else {
                    0.5
                },
                avion: t > 19.0,
                tangage: if c > 3.0 && c < 7.5 { -1.0 } else { 0.0 },
                figure: if c > 11.0 && c < 12.0 { Figure::Tonneau } else { Figure::Aucune },
                ..Default::default()
            }
        };
        if m.vol.etat == Etat::Croisiere {
            c += 1.0 / 24.0
        }
        while m.t < (i as f64 + 1.0) / 24.0 {
            m.pas()
        }
        i += 1;
        println!(
            "{:.3} {:.4} {:.4} {:.4} {:.5} {:.5} {:.5} {:.5} {:.3} {:.3} {:.3} {:.3} {:.3} {:.3} {:.4} {:.4} {} {:.3} {:.3}",
            m.t,
            m.pos.x,
            m.pos.y,
            m.pos.z,
            m.q.w,
            m.q.v.x,
            m.q.v.y,
            m.q.v.z,
            m.volets,
            m.vents[0],
            m.vents[1],
            m.vents[2],
            m.vents[3],
            m.prop,
            m.el[0],
            m.el[1],
            m.vol.etat as u8,
            m.train,
            m.w.x
        );
    }
}
