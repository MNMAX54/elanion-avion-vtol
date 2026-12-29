//! Les trois modes de pilotage : manuel, assisté, économique. `cargo test --release --test modes -- --nocapture` affiche les mesures.
use elanion_noyau::{maths::*, Alerte, Etat, Figure, Manches, Mode};
use elanion_simulateur::{Monde, Parametres};
fn decolle(p: Parametres, g: u64, h: f32) -> Monde {
    let mut m = Monde::neuf(p, g);
    let mut t = 0.0;
    while (!m.vol.att.calibre || t < 3.0) && t < 12.0 {
        m.avance(0.1);
        t += 0.1
    }
    m.manches = Manches { arme: true, ..Default::default() };
    m.avance(1.5);
    m.manches.gaz = 0.9;
    let mut t = 0.0;
    while m.altitude() < h && t < 60.0 {
        m.avance(0.05);
        t += 0.05
    }
    m.manches.gaz = 0.5;
    m.avance(2.0);
    m
}
fn en_avion(p: Parametres, g: u64, h: f32) -> Monde {
    let mut m = decolle(p, g, h);
    m.manches.avion = true;
    m.avance(20.0);
    m
}
fn vent(v: f32, rafale: f32) -> Parametres {
    Parametres { vent: v3(-v, 0.0, 0.0), rafale, ..Default::default() }
}
fn partage<T: Send + 'static>(n: u64, f: impl Fn(u64) -> T + Send + Copy + 'static) -> Vec<T> {
    let fils: Vec<_> = (0..8).map(|k| std::thread::spawn(move || (k..n).step_by(8).map(f).collect::<Vec<_>>())).collect();
    fils.into_iter().flat_map(|f| f.join().unwrap()).collect()
}
/// Il se pose tout seul ou reste en l'air bien à plat : l'avion n'est pas perdu.
fn sain(m: &Monde) -> bool {
    m.altitude() > 2.0 && m.q.roulis().abs() < 0.9 && m.q.tangage().abs() < 0.6
}
/// Pilote simulé : il voit l'inclinaison avec 0,2 s de retard et corrige dix fois par seconde.
fn pilote(m: &mut Monde, vu: &mut [(f32, f32); 3], roulis: f32, tangage: f32) {
    vu.rotate_right(1);
    vu[0] = (m.q.roulis(), m.q.tangage());
    let (r, t) = vu[2];
    m.manches.roulis = borne(1.1 * (roulis - r), -1.0, 1.0);
    m.manches.tangage = borne(-1.8 * (tangage - t), -1.0, 1.0);
    m.avance(0.1)
}

#[test]
fn eco_consomme_moins_que_les_gaz_au_minimum() {
    for (rafale, w, gain) in [(0.0, 0.0, 0.96), (0.8, 4.0, 1.0)] {
        let mesure = move |mode| {
            let mut m = en_avion(vent(w, rafale), 5, 40.0);
            let h = m.altitude();
            m.manches.mode = mode;
            m.manches.gaz = 0.0;
            m.avance(25.0);
            let (e, mut v, mut mini, mut dh) = (m.energie, 0f32, 99f32, 0f32);
            for _ in 0..600 {
                m.avance(0.1);
                v += m.v_air / 600.0;
                mini = mini.min(m.v_air);
                dh = dh.max((m.altitude() - h).abs())
            }
            assert_eq!(m.vol.etat, Etat::Croisiere);
            ((m.energie - e) * 60.0, v, mini, dh)
        };
        let (a, e) = (mesure(Mode::Assiste), mesure(Mode::Eco));
        println!(
            "rafales {rafale} : gaz au minimum {:.2} A à {:.0} km/h, éco {:.2} A à {:.0} km/h (mini {:.0}), hauteur ±{:.1} m",
            a.0,
            a.1 * 3.6,
            e.0,
            e.1 * 3.6,
            e.2 * 3.6,
            e.3
        );
        assert!(e.0 < a.0 * gain && e.2 > 10.8 && e.3 < 4.0)
    }
}
#[test]
fn eco_garde_les_gaz_pour_lui_et_accelere_en_virage() {
    let vitesse = |gaz, roulis| {
        let mut m = en_avion(Parametres::default(), 6, 40.0);
        m.manches = Manches { mode: Mode::Eco, gaz, roulis, ..m.manches };
        m.avance(25.0);
        let mut v = 0.0;
        for _ in 0..100 {
            m.avance(0.1);
            v += m.v_air * 0.01
        }
        assert_eq!(m.vol.etat, Etat::Croisiere);
        v
    };
    let (bas, haut, vire) = (vitesse(0.0, 0.0), vitesse(1.0, 0.0), vitesse(0.5, 1.0));
    println!("éco : {bas:.1} m/s gaz en bas, {haut:.1} gaz en haut, {vire:.1} en virage");
    assert!((bas - haut).abs() < 0.2 && vire > bas + 0.3)
}
/// 240 avions mal construits, dans le vent, avec virages, montée et descente à fond de manche.
#[test]
fn eco_ne_decroche_pas() {
    let r = partage(240, |g| {
        let mut m = en_avion(Parametres::tire(g + 3000), g, 35.0);
        m.manches.mode = Mode::Eco;
        let (mut sauve, mut bas) = (m.vol.etat != Etat::Croisiere, 99f32);
        for i in 0..800 {
            let t = i as f32 * 0.1;
            m.manches.roulis = if (15.0..27.0).contains(&t) {
                1.0
            } else if (30.0..42.0).contains(&t) {
                -1.0
            } else {
                0.0
            };
            m.manches.tangage = if (48.0..60.0).contains(&t) {
                -1.0
            } else if (64.0..70.0).contains(&t) {
                1.0
            } else {
                0.0
            };
            m.avance(0.1);
            sauve |= m.vol.etat != Etat::Croisiere;
            bas = bas.min(m.altitude())
        }
        (g, sauve, bas, sain(&m))
    });
    let (s, p) = (r.iter().filter(|x| x.1).count(), r.iter().filter(|x| !x.3).count());
    println!(
        "éco, 240 avions : {s} rattrapés par les quatre hélices, {p} perdus, plus bas {:.0} m",
        r.iter().map(|x| x.2).fold(99., f32::min)
    );
    assert!(p == 0 && s <= 3)
}
#[test]
fn eco_puis_radio_perdue_il_rentre() {
    let mut m = en_avion(vent(2.0, 0.4), 9, 40.0);
    m.manches.mode = Mode::Eco;
    m.avance(20.0);
    m.def.radio_coupee = true;
    let mut t = 0.0;
    while m.vol.etat != Etat::Desarme && t < 200.0 {
        m.avance(0.1);
        t += 0.1
    }
    assert!(m.altitude() < 0.1 && m.pos.x.hypot(m.pos.y) < 8.0, "{:.1} m", m.pos.x.hypot(m.pos.y))
}
#[test]
fn eco_accepte_une_figure() {
    let mut m = en_avion(Parametres::default(), 10, 50.0);
    m.manches.mode = Mode::Eco;
    m.avance(15.0);
    m.manches.figure = Figure::Tonneau;
    m.avance(0.5);
    m.manches.figure = Figure::Aucune;
    m.avance(20.0);
    assert!(m.vol.etat == Etat::Croisiere && m.altitude() > 35.0 && m.v_air < 13.5, "{:.1} m {:.1} m/s", m.altitude(), m.v_air)
}

/// Une personne qui corrige au manche, avec son temps de réaction, garde le contrôle de tous les avions mal construits.
#[test]
fn manuel_se_pilote() {
    let r = partage(240, |g| {
        let mut m = en_avion(Parametres::tire(g + 3000), g, 60.0);
        if m.vol.etat != Etat::Croisiere {
            return true;
        }
        m.manches.mode = Mode::Manuel;
        m.manches.gaz = 0.6;
        let mut vu = [(0.0, 0.1); 3];
        for i in 0..600 {
            let c = if (150..300).contains(&i) { 0.5 } else { 0.0 };
            pilote(&mut m, &mut vu, c, 0.12);
            if m.vol.etat != Etat::Croisiere || m.q.roulis().abs() > 1.0 || m.q.tangage().abs() > 0.8 {
                return false;
            }
        }
        true
    });
    let n = r.iter().filter(|x| !**x).count();
    println!("manuel, 240 avions pilotés 60 s : {n} pertes de contrôle");
    assert_eq!(n, 0)
}
#[test]
fn manuel_gaz_et_gouvernes_directs() {
    let mut m = en_avion(Parametres::default(), 11, 60.0);
    m.manches.mode = Mode::Manuel;
    m.manches.gaz = 0.35;
    m.avance(1.0);
    assert!((m.s.prop - 0.35).abs() < 0.01, "les gaz vont droit au moteur : {:.2}", m.s.prop);
    m.manches.gaz = 0.0;
    m.avance(1.0);
    assert!(m.s.prop == 0.0, "gaz en bas : moteur vraiment arrêté");
    m.manches.roulis = 0.6;
    m.avance(0.05);
    assert!(m.s.elevon_d < m.s.elevon_g - 0.1, "manche à droite : l'élevon droit monte");
    // aucune limite d'angle : il passe sur le dos
    m.manches.gaz = 0.8;
    m.manches.roulis = 1.0;
    let mut dos = 0f32;
    for _ in 0..30 {
        m.avance(0.1);
        dos = dos.max(m.q.roulis().abs())
    }
    println!("manuel : roulis atteint {:.0}°", deg(dos));
    assert!(dos > 2.6)
}
/// Le mode manuel laisse décrocher, mais il prévient avant, et repasser en assisté suffit à rattraper l'avion.
#[test]
fn manuel_decroche_puis_assiste_le_rattrape() {
    let r = partage(80, |g| {
        let mut m = en_avion(Parametres::tire(g + 4000), g, 70.0);
        if m.vol.etat != Etat::Croisiere {
            return (true, true, 0.0);
        }
        m.manches.mode = Mode::Manuel;
        m.manches.gaz = 0.0;
        m.manches.tangage = -1.0;
        let (mut prevenu, mut t) = (false, 0.0);
        while t < 6.0 && m.alpha < 0.32 {
            m.avance(0.05);
            t += 0.05;
            prevenu |= m.vol.alerte == Alerte::Decrochage
        }
        m.avance(1.0);
        prevenu |= m.vol.alerte == Alerte::Decrochage;
        let h = m.altitude();
        m.manches = Manches { arme: true, avion: true, gaz: 0.5, ..Default::default() };
        let mut bas = h;
        for _ in 0..150 {
            m.avance(0.1);
            bas = bas.min(m.altitude())
        }
        (prevenu, sain(&m), h - bas)
    });
    let (muets, perdus) = (r.iter().filter(|x| !x.0).count(), r.iter().filter(|x| !x.1).count());
    println!(
        "décrochage voulu, 80 avions : {muets} sans alerte, {perdus} perdus, au pire {:.0} m perdus",
        r.iter().map(|x| x.2).fold(0., f32::max)
    );
    assert!(muets == 0 && perdus == 0)
}
/// Comme un FPV : on penche, on lâche le manche, il reste penché, même dans les rafales et mal construit.
#[test]
fn manuel_garde_son_inclinaison() {
    let r = partage(240, |g| {
        let mut m = en_avion(Parametres::tire(g + 5000), g, 70.0);
        if m.vol.etat != Etat::Croisiere {
            return 0.0;
        }
        m.manches.mode = Mode::Manuel;
        m.manches.gaz = 0.75;
        let sens = if g % 2 == 0 { 1.0 } else { -1.0 };
        m.manches.roulis = 0.5 * sens;
        while m.q.roulis() * sens < 0.5 {
            m.avance(0.02)
        }
        m.manches.roulis = 0.0;
        m.avance(1.5);
        let (a, b) = (m.q.roulis(), m.q.tangage());
        let mut pire = 0f32;
        for _ in 0..100 {
            m.avance(0.1);
            pire = pire.max((m.q.roulis() - a).abs()).max((m.q.tangage() - b).abs())
        }
        pire
    });
    let mut r: Vec<_> = r.iter().map(|x| deg(*x)).collect();
    r.sort_by(f32::total_cmp);
    println!(
        "avion manuel, penché puis lâché 10 s, 240 avions : écart médian {:.1}°, 95 % sous {:.1}°, pire {:.1}°",
        r[120], r[228], r[239]
    );
    assert!(r[120] < 7.0 && r[228] < 13.0 && r[239] < 20.0)
}
/// Rien ne l'arrête près du sol : il rase à 3 m sans que le programme reprenne la main, et un piqué va jusqu'en bas.
#[test]
fn manuel_ne_reprend_jamais_la_main_pres_du_sol() {
    let mut m = en_avion(Parametres::default(), 21, 25.0);
    m.manches.mode = Mode::Manuel;
    m.manches.gaz = 0.65;
    let (mut bas, mut n) = (99f32, 0);
    for _ in 0..400 {
        // pilote simulé : il vise 3 m en regardant la hauteur
        let t = borne(0.05 * (3.0 - m.altitude()) - 0.08 * -m.vit.z, -0.2, 0.2) + 0.06;
        m.manches.tangage = borne(-2.0 * (t - m.q.tangage()), -1.0, 1.0);
        m.manches.roulis = borne(-1.5 * m.q.roulis(), -1.0, 1.0);
        m.avance(0.05);
        bas = bas.min(m.altitude());
        n += (m.altitude() < 5.0) as u32;
        assert!(m.vol.alerte != Alerte::Plancher && m.vol.etat == Etat::Croisiere)
    }
    println!("rase-mottes manuel : {:.0} s sous 5 m, au plus bas {bas:.1} m", n as f32 * 0.05);
    assert!(n > 150 && bas > 0.3);
    let mut m = en_avion(Parametres::default(), 22, 40.0);
    m.manches.mode = Mode::Manuel;
    m.manches.tangage = 0.7;
    m.avance(0.6);
    m.manches.tangage = 0.0;
    let mut t = 0.0;
    while m.altitude() > 0.5 && t < 20.0 {
        m.avance(0.02);
        t += 0.02;
        assert!(m.vol.alerte != Alerte::Plancher)
    }
    assert!(t < 20.0, "le piqué doit aller jusqu'au sol")
}
/// En assisté et en économique, manche vers l'avant sans jamais le relâcher : il s'arrête de descendre à 8 m.
#[test]
fn manche_en_avant_il_ne_va_pas_au_sol() {
    for (mode, gaz) in [(Mode::Assiste, 0.0), (Mode::Assiste, 1.0), (Mode::Eco, 0.5)] {
        for g in 0..8 {
            let mut m = en_avion(Parametres::tire(g + 6000), g, 30.0);
            m.manches = Manches { mode, gaz, tangage: 1.0, roulis: (g % 3) as f32 * 0.4, ..m.manches };
            let mut bas = 99f32;
            for _ in 0..500 {
                m.avance(0.1);
                bas = bas.min(m.altitude())
            }
            assert!(bas > 4.0, "{mode:?} {g} : descendu à {bas:.1} m")
        }
    }
}
/// À fond de manche en piqué, l'aile reste sous l'effort qu'elle a tenu au laboratoire.
#[test]
fn manuel_ne_casse_pas_l_aile() {
    let mut pire = (0f32, 0f32);
    for d in [6, 10, 14, 18] {
        let mut m = en_avion(Parametres::default(), 12, 150.0);
        m.manches.mode = Mode::Manuel;
        m.manches.gaz = 1.0;
        let mut vu = [(0.0, 0.0); 3];
        for _ in 0..d {
            pilote(&mut m, &mut vu, 0.0, -0.7)
        }
        let v = m.v_air;
        for s in [-1.0, 1.0] {
            m.manches.tangage = s;
            for _ in 0..1200 {
                m.pas();
                if m.facteur > pire.0 {
                    pire = (m.facteur, v)
                }
            }
        }
    }
    println!("manuel, manche à fond : {:.1} g au plus, tiré à {:.0} km/h", pire.0, pire.1 * 3.6);
    assert!(pire.0 < 5.0)
}
fn fpv(p: Parametres, g: u64, h: f32) -> Monde {
    let mut m = decolle(p, g, h);
    m.manches.mode = Mode::Manuel;
    m.manches.gaz = 0.5;
    m
}
/// En drone aussi : penché puis lâché, il garde son angle dans les rafales, même à 45°.
#[test]
fn drone_manuel_garde_son_inclinaison() {
    for (angle, median, large) in [(0.35f32, 7.0, 11.0), (0.75, 12.0, 20.0)] {
        let mut r = partage(240, move |g| {
            let mut m = fpv(Parametres::tire(g + 7000), g, 45.0);
            m.manches.gaz = 0.6;
            let s = 2.0 * angle.min(0.45);
            match g % 3 {
                0 => m.manches.roulis = s,
                1 => m.manches.roulis = -s,
                _ => m.manches.tangage = s,
            }
            let mut t = 0.0;
            while m.q.roulis().abs().max(m.q.tangage().abs()) < angle && t < 5.0 {
                m.avance(0.02);
                t += 0.02
            }
            m.manches.roulis = 0.0;
            m.manches.tangage = 0.0;
            m.avance(0.4);
            let bas = |m: &Monde| m.q.inverse().tourne(v3(0.0, 0.0, 1.0));
            let a = bas(&m);
            let mut pire = 0f32;
            for _ in 0..60 {
                m.avance(0.05);
                pire = pire.max(a.point(bas(&m)).clamp(-1.0, 1.0).acos())
            }
            assert_eq!(m.vol.etat, Etat::Stationnaire);
            deg(pire)
        });
        r.sort_by(f32::total_cmp);
        println!(
            "drone manuel, penché de {:.0}° puis lâché 3 s, 240 appareils : écart médian {:.1}°, 95 % sous {:.1}°, pire {:.1}°",
            deg(angle),
            r[120],
            r[228],
            r[239]
        );
        assert!(r[120] < median && r[228] < large)
    }
}
#[test]
fn drone_manuel_gaz_directs() {
    let monte = |gaz| {
        let mut m = fpv(Parametres::default(), 13, 25.0);
        m.manches.gaz = gaz;
        m.avance(1.0);
        -m.vit.z
    };
    let (b, c, h) = (monte(0.2), monte(0.5), monte(0.8));
    println!("drone manuel, après 1 s : gaz 20 % {b:.1} m/s, 50 % {c:.1}, 80 % {h:.1}");
    assert!(b < -2.0 && c.abs() < 0.6 && h > 1.5)
}
/// Tonneau en drone, puis retour en assisté : il se remet à plat et tient sa place.
#[test]
fn drone_manuel_tourne_sur_le_dos_puis_assiste() {
    let r = partage(80, |g| {
        let mut m = fpv(Parametres::tire(g + 8000), g, 60.0);
        m.manches.gaz = 0.9;
        m.avance(0.8);
        m.manches.gaz = 0.6;
        if g % 2 == 0 {
            m.manches.roulis = 1.0
        } else {
            m.manches.tangage = 1.0
        }
        let (mut dos, mut t) = (false, 0.0);
        while t < 1.1 + (g % 5) as f32 * 0.3 {
            m.avance(0.02);
            t += 0.02;
            dos |= m.q.tourne(v3(0.0, 0.0, 1.0)).z < -0.5
        }
        let h = m.altitude();
        m.manches = Manches { arme: true, gaz: 0.5, ..Default::default() };
        let mut bas = h;
        for _ in 0..100 {
            m.avance(0.1);
            bas = bas.min(m.altitude())
        }
        (
            dos,
            m.vol.etat == Etat::Stationnaire && m.q.roulis().abs() < 0.4 && m.q.tangage().abs() < 0.4 && m.altitude() > 2.0,
            h - bas,
        )
    });
    let (d, p) = (r.iter().filter(|x| x.0).count(), r.iter().filter(|x| !x.1).count());
    println!(
        "drone manuel, 80 retournements lâchés n'importe où : {d} passés sur le dos, {p} pas rattrapés, au pire {:.0} m perdus",
        r.iter().map(|x| x.2).fold(0., f32::max)
    );
    assert!(d > 40 && p == 0)
}
/// Une personne le pose en manuel, gaz à la main ; puis il se désarme.
#[test]
fn drone_manuel_se_pose_a_la_main() {
    let r = partage(80, |g| {
        let mut m = fpv(Parametres::tire(g + 9000), g, 6.0);
        let (mut vu, mut t) = ([(0.0, 0.0); 3], 0.0);
        while m.vol.etat != Etat::Sol && m.vol.etat != Etat::Desarme && t < 60.0 {
            let vz = -borne(0.4 * m.altitude(), 0.35, 1.2);
            m.manches.gaz = if m.au_sol { 0.0 } else { borne(0.5 + 0.25 * (vz + m.vit.z), 0.2, 0.7) };
            vu.rotate_right(1);
            vu[0] = (m.q.roulis(), m.q.tangage());
            m.manches.roulis = borne(-1.1 * vu[2].0, -1.0, 1.0); // en drone, les deux axes répondent pareil
            m.manches.tangage = borne(1.1 * vu[2].1, -1.0, 1.0);
            m.avance(0.1);
            t += 0.1
        }
        (m.altitude() < 0.15 && m.q.roulis().abs() < 0.2, m.choc)
    });
    println!(
        "posés à la main en manuel : {}/80, choc maxi {:.1} m/s",
        r.iter().filter(|x| x.0).count(),
        r.iter().map(|x| x.1).fold(0., f32::max)
    );
    assert!(r.iter().all(|x| x.0 && x.1 < 2.0))
}
/// Radio coupée en drone manuel, penché ou en train de tourner : il se redresse et rentre.
#[test]
fn drone_manuel_radio_perdue_il_rentre() {
    for g in 0..12 {
        let mut m = fpv(vent(2.0, 0.4), 60 + g, 45.0);
        m.manches.gaz = 0.6;
        m.manches.roulis = [0.4, -0.4, 1.0][g as usize % 3];
        m.avance(0.3 + 0.15 * g as f32);
        m.def.radio_coupee = true;
        let mut t = 0.0;
        while m.vol.etat != Etat::Desarme && t < 200.0 {
            m.avance(0.1);
            t += 0.1
        }
        assert!(
            m.altitude() < 0.15 && m.choc < 1.5 && m.pos.x.hypot(m.pos.y) < 8.0,
            "{g}: {:.1} m, {:.1} m/s",
            m.pos.x.hypot(m.pos.y),
            m.choc
        )
    }
}
/// Passer de drone à avion et revenir, sans quitter le manuel.
#[test]
fn manuel_drone_avion_drone() {
    let r = partage(80, |g| {
        let mut m = fpv(Parametres::tire(g + 10000), g, 40.0);
        m.manches.avion = true;
        let mut t = 0.0;
        while m.vol.etat != Etat::Croisiere && t < 25.0 {
            m.avance(0.1);
            t += 0.1
        }
        let vole = m.vol.etat == Etat::Croisiere;
        m.manches.gaz = 0.7;
        let mut vu = [(0.0, 0.1); 3];
        for _ in 0..80 {
            pilote(&mut m, &mut vu, 0.0, 0.12)
        }
        m.manches.avion = false;
        m.manches.gaz = 0.5;
        for _ in 0..120 {
            pilote(&mut m, &mut vu, 0.0, 0.0)
        }
        (vole, m.vol.etat == Etat::Stationnaire && m.altitude() > 5.0 && m.q.roulis().abs() < 0.4)
    });
    println!(
        "manuel, drone → avion → drone : {} en avion, {} revenus sur 80",
        r.iter().filter(|x| x.0).count(),
        r.iter().filter(|x| x.1).count()
    );
    assert!(r.iter().all(|x| x.0 && x.1))
}
#[test]
fn manuel_batterie_critique_sans_gps() {
    let mut m = en_avion(Parametres::default(), 14, 50.0);
    m.def.gps_mort = true;
    m.manches.mode = Mode::Manuel;
    m.manches.gaz = 0.6;
    m.energie = 6.4;
    let (mut vu, mut t) = ([(0.0, 0.1); 3], 0.0);
    while m.vol.etat != Etat::Sol && m.vol.etat != Etat::Desarme && t < 150.0 {
        if m.vol.etat == Etat::Croisiere {
            pilote(&mut m, &mut vu, 0.0, 0.12)
        } else {
            // il se pose seul : le pilote lâche les manches
            m.manches.roulis = 0.0;
            m.manches.tangage = 0.0;
            m.avance(0.1)
        }
        t += 0.1
    }
    assert!(m.altitude() < 0.15 && m.choc < 1.2, "{:?} {:.1} m {:.2} m/s", m.vol.etat, m.altitude(), m.choc)
}
/// Radio coupée en plein vol manuel : l'assistance revient aussitôt et il rentre.
#[test]
fn manuel_radio_perdue_il_rentre() {
    for g in 0..6 {
        let mut m = en_avion(vent(2.0, 0.4), 30 + g, 90.0);
        m.manches.mode = Mode::Manuel;
        m.manches.gaz = 0.7;
        m.manches.roulis = 0.7;
        m.avance(1.0 + g as f32 * 0.5);
        m.def.radio_coupee = true;
        let mut t = 0.0;
        while m.vol.etat != Etat::Desarme && t < 200.0 {
            m.avance(0.1);
            t += 0.1
        }
        assert!(m.altitude() < 0.1 && m.pos.x.hypot(m.pos.y) < 8.0, "{g}: {:.1} m", m.pos.x.hypot(m.pos.y))
    }
}
/// Changer de mode n'importe quand ne secoue pas l'avion.
#[test]
fn changer_de_mode_en_vol() {
    let mut m = en_avion(vent(3.0, 0.5), 15, 70.0);
    m.manches.gaz = 0.5;
    let mut pire = 0f32;
    for i in 0..24 {
        m.manches.mode = [Mode::Eco, Mode::Manuel, Mode::Assiste, Mode::Manuel, Mode::Eco, Mode::Assiste][i % 6];
        for _ in 0..3000 {
            m.pas();
            pire = pire.max(m.w.x.abs()).max(m.w.y.abs())
        }
    }
    println!("24 changements de mode : {:.0} °/s au plus", deg(pire));
    assert!(m.vol.etat == Etat::Croisiere && deg(pire) < 90.0)
}
