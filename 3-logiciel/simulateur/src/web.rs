//! Passerelle WebAssembly : la page fait tourner le vrai programme de vol, sans bibliothèque.
use crate::{mission::Mission, Parametres};
use elanion_noyau::{maths::*, Figure, Manches, Mode, Pieds};
use std::cell::RefCell;
pub const N: usize = 48;
struct Page {
    m: Mission,
    demo: bool,
    fini: bool,
    etat: [f32; N],
}
thread_local! { static PAGE: RefCell<Option<Page>> = const { RefCell::new(None) } }
#[no_mangle]
pub extern "C" fn demarre(graine: u32, vent: f32, cap: f32, rafale: f32, demo: u32) {
    let c = cap.to_radians();
    let p = Parametres { vent: v3(-vent * c.cos(), -vent * c.sin(), 0.0), rafale, ..Default::default() };
    PAGE.with(|x| {
        *x.borrow_mut() = Some(Page {
            m: {
                let mut m = Mission::neuve(p, graine as u64);
                m.spectacle = demo != 0;
                m
            },
            demo: demo != 0,
            fini: false,
            etat: [0.0; N],
        })
    })
}
#[no_mangle]
pub extern "C" fn vent(v: f32, cap: f32, rafale: f32) {
    let c = cap.to_radians();
    avec(|p| {
        p.m.m.p.vent = v3(-v * c.cos(), -v * c.sin(), 0.0);
        p.m.m.p.rafale = rafale
    })
}
#[no_mangle]
pub extern "C" fn manches(r: f32, t: f32, l: f32, g: f32, arme: u32, avion: u32) {
    avec(|p| {
        if !p.demo {
            p.m.m.manches =
                Manches { roulis: r, tangage: t, lacet: l, gaz: g, arme: arme != 0, avion: avion != 0, ..p.m.m.manches }
        }
    })
}
/// Voltige, figure (0 aucune, 1 tonneau, 2 looping), pieds (0 automatiques, 1 rentrés, 2 sortis).
#[no_mangle]
pub extern "C" fn options(acro: u32, figure: u32, pieds: u32) {
    avec(|p| {
        if !p.demo {
            let m = &mut p.m.m.manches;
            m.acro = acro != 0;
            m.pieds = match pieds {
                1 => Pieds::Rentres,
                2 => Pieds::Sortis,
                _ => Pieds::Auto,
            };
            m.figure = match figure {
                1 => Figure::Tonneau,
                2 => Figure::Looping,
                _ => Figure::Aucune,
            }
        }
    })
}
/// Mode de pilotage : 0 assisté, 1 manuel, 2 économique.
#[no_mangle]
pub extern "C" fn mode(x: u32) {
    avec(|p| {
        if !p.demo {
            p.m.m.manches.mode = match x {
                1 => Mode::Manuel,
                2 => Mode::Eco,
                _ => Mode::Assiste,
            }
        }
    })
}
#[no_mangle]
pub extern "C" fn panne(radio: u32, pitot: u32, moteur: u32, gps: u32, optique: u32) {
    avec(|p| {
        let d = &mut p.m.m.def;
        d.radio_coupee = radio != 0;
        d.pitot_mort = pitot != 0;
        d.prop_morte = moteur != 0;
        d.gps_mort = gps != 0;
        d.optique_morte = optique != 0
    })
}
/// Avance de 20 ms ; rend 0 quand la démonstration est finie.
#[no_mangle]
pub extern "C" fn pas() -> u32 {
    let mut r = 1;
    avec(|p| {
        if p.demo {
            if !p.fini {
                p.fini = !p.m.pas()
            } else {
                p.m.m.avance(0.02)
            }
            if p.fini {
                r = 0
            }
        } else {
            p.m.m.avance(0.02)
        }
        p.remplit()
    });
    r
}
#[no_mangle]
pub extern "C" fn etat() -> *const f32 {
    let mut r = core::ptr::null();
    avec(|p| r = p.etat.as_ptr());
    r
}
fn avec(f: impl FnOnce(&mut Page)) {
    PAGE.with(|x| {
        if let Some(p) = x.borrow_mut().as_mut() {
            f(p)
        }
    })
}
impl Page {
    fn remplit(&mut self) {
        let m = &self.m.m;
        let v = &m.vol;
        let c = m.manches;
        let b = |x: bool| if x { 1.0 } else { 0.0 };
        self.etat = [
            m.pos.x,
            m.pos.y,
            m.pos.z,
            m.q.w,
            m.q.v.x,
            m.q.v.y,
            m.q.v.z,
            m.vents[0],
            m.vents[1],
            m.vents[2],
            m.vents[3],
            m.prop,
            m.el[0],
            m.el[1],
            m.volets,
            v.etat as u8 as f32,
            v.alerte as u8 as f32,
            m.v_air,
            m.altitude(),
            -m.vit.z,
            m.courant,
            m.tension,
            m.energie,
            deg(m.q.roulis()),
            deg(m.q.tangage()),
            deg(m.q.lacet()),
            v.alt_cible,
            deg(m.alpha),
            m.t as f32,
            c.roulis,
            c.tangage,
            c.lacet,
            c.gaz,
            b(c.arme),
            b(c.avion),
            b(m.au_sol),
            m.choc,
            m.vit.x,
            m.vit.y,
            v.volets,
            m.train,
            b(v.rentre),
            m.pos.x.hypot(m.pos.y),
            b(v.figure_en_cours()),
            v.pos_cible[0] - v.pos.p[0],
            v.pos_cible[1] - v.pos.p[1],
            b(v.maison()),
            v.bat.mah,
        ];
    }
}
