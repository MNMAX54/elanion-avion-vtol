//! Essais en vol simulés, avec le vrai programme de vol. `cargo test --release -- --nocapture` affiche les mesures.
use elanion_noyau::{maths::*, Alerte, Etat, Figure, Manches, Pieds};
use elanion_simulateur::{mission::Mission, Monde, Parametres};
fn arme(m: &mut Monde) {
    let mut t = 0.0;
    while (!m.vol.att.calibre || t < 3.0) && t < 12.0 {
        m.avance(0.1);
        t += 0.1
    }
    m.manches = Manches { arme: true, ..Default::default() };
    m.avance(1.5);
    assert_eq!(m.vol.etat, Etat::Sol, "alerte {:?}", m.vol.alerte)
}
fn decolle(m: &mut Monde, h: f32) {
    arme(m);
    m.manches.gaz = 0.9;
    let mut t = 0.0;
    while m.altitude() < h && t < 30.0 {
        m.avance(0.05);
        t += 0.05
    }
    m.manches.gaz = 0.5;
    m.avance(2.0)
}
fn croisiere(p: Parametres, g: u64) -> Monde {
    let mut m = Monde::neuf(p, g);
    decolle(&mut m, 30.0);
    m.manches.avion = true;
    let mut t = 0.0;
    while m.vol.etat != Etat::Croisiere && t < 20.0 {
        m.avance(0.1);
        t += 0.1
    }
    m.avance(6.0);
    assert_eq!(m.vol.etat, Etat::Croisiere);
    m
}
fn vent(v: f32, cap: f32, rafale: f32) -> Parametres {
    Parametres { vent: v3(-v * cap.to_radians().cos(), -v * cap.to_radians().sin(), 0.0), rafale, ..Default::default() }
}
/// Laisse faire l'avion et rend (posé et coupé, vitesse d'impact, durée).
fn jusqu_au_sol(m: &mut Monde) -> (bool, f32, f32) {
    m.choc = 0.0;
    let mut t = 0.0;
    while m.vol.etat != Etat::Desarme && t < 150.0 {
        m.avance(0.1);
        t += 0.1
    }
    (m.altitude() < 0.1 && m.q.roulis().abs() < 0.2 && m.q.tangage().abs() < 0.2, m.choc, t)
}

#[test]
fn stationnaire_calme_puis_vent() {
    // sans l'hélice arrière, il se penche dans le vent comme un drone
    for (v, r, lim) in [(0.0, 0.0, 3.0), (5.0, 1.0, 24.0)] {
        let mut m = Monde::neuf(vent(v, 0.0, r), 1);
        decolle(&mut m, 5.0);
        let h = m.altitude();
        let (mut pire, mut dh) = (0f32, 0f32);
        for _ in 0..250 {
            m.avance(0.1);
            pire = pire.max(m.q.roulis().abs()).max(m.q.tangage().abs());
            dh = dh.max((m.altitude() - h).abs())
        }
        println!(
            "stationnaire, vent {v} m/s rafales {r} : inclinaison max {:.1} deg, altitude +/- {:.2} m, {:.1} A",
            deg(pire),
            dh,
            m.courant
        );
        assert!(deg(pire) < lim && dh < 1.6);
    }
}
#[test]
fn mission_complete() {
    for (nom, p) in [
        ("sans vent", vent(0.0, 0.0, 0.0)),
        ("vent de face 5", vent(5.0, 0.0, 1.0)),
        ("travers 4", vent(4.0, 90.0, 0.8)),
        ("vent arriere 3", vent(3.0, 180.0, 0.6)),
    ] {
        let (b, _) = Mission::neuve(p, 7).tout();
        println!("{nom:15}: {b:.2?}");
        assert!(b.reussi, "{nom} etape {}", b.etape);
        assert!(b.perte_alt < 6.0 && b.choc < 1.0 && b.v_min_croisiere > 9.3);
    }
}
#[test]
fn coupure_radio_en_stationnaire() {
    let mut m = Monde::neuf(vent(2.0, 0.0, 0.4), 3);
    decolle(&mut m, 8.0);
    m.def.radio_coupee = true;
    let (ok, choc, t) = jusqu_au_sol(&mut m);
    println!("radio perdue en stationnaire : pose en {t:.0} s a {choc:.2} m/s");
    assert!(ok && choc < 1.0)
}
#[test]
fn coupure_radio_en_croisiere() {
    let mut m = croisiere(vent(3.0, 30.0, 0.6), 4);
    m.def.radio_coupee = true;
    let (ok, choc, t) = jusqu_au_sol(&mut m);
    println!("radio perdue en croisiere : pose en {t:.0} s a {choc:.2} m/s");
    assert!(ok && choc < 1.0)
}
#[test]
fn moteur_arriere_en_panne() {
    let mut m = croisiere(Parametres::default(), 5);
    let h = m.altitude();
    m.def.prop_morte = true;
    let mut bas = h;
    let mut secours = false;
    for _ in 0..300 {
        m.avance(0.1);
        bas = bas.min(m.altitude());
        secours |= m.vol.alerte == Alerte::Secours
    }
    println!("moteur arriere en panne : perte {:.1} m, etat {:?}", h - bas, m.vol.etat);
    assert!(secours && h - bas < 12.0 && m.q.roulis().abs() < 0.3 && m.vol.etat != Etat::Desarme)
}
#[test]
fn pitot_en_panne() {
    let mut m = Monde::neuf(Parametres::default(), 6);
    m.def.pitot_mort = true;
    decolle(&mut m, 6.0);
    m.manches.avion = true;
    m.avance(5.0);
    assert_eq!((m.vol.etat, m.vol.alerte), (Etat::Stationnaire, Alerte::Pitot));
    let mut m = croisiere(Parametres::default(), 6);
    let h = m.altitude();
    m.def.pitot_mort = true;
    let mut bas = h;
    for _ in 0..200 {
        m.avance(0.1);
        bas = bas.min(m.altitude())
    }
    println!("pitot en panne en croisiere : perte {:.1} m, etat {:?}", h - bas, m.vol.etat);
    assert!(m.vol.etat == Etat::Stationnaire && h - bas < 8.0);
}
#[test]
fn volets_fermes_egale_moteurs_coupes() {
    let mut m = Monde::neuf(Parametres::default(), 8);
    decolle(&mut m, 12.0);
    m.manches.avion = true;
    for _ in 0..40_000 {
        m.pas();
        if m.vol.volets < 0.8 {
            assert!(m.s.vents.iter().all(|v| *v == 0.0))
        }
    }
    assert_eq!(m.vol.etat, Etat::Croisiere)
}
#[test]
fn armement_refuse() {
    let mut m = Monde::neuf(Parametres::default(), 9);
    m.manches = Manches { arme: true, ..Default::default() };
    m.avance(5.0);
    assert_eq!(m.vol.etat, Etat::Desarme, "interrupteur deja leve a l'allumage");
    let mut m = Monde::neuf(Parametres::default(), 9);
    m.avance(3.0);
    m.manches = Manches { arme: true, gaz: 0.5, ..Default::default() };
    m.avance(2.0);
    assert_eq!((m.vol.etat, m.vol.alerte), (Etat::Desarme, Alerte::Gaz));
}
#[test]
fn desarmement_immediat() {
    let mut m = Monde::neuf(Parametres::default(), 10);
    arme(&mut m);
    m.manches.arme = false;
    m.avance(0.03);
    assert!(m.s.vents == [0.0; 4] && m.s.prop == 0.0)
}
/// 240 avions « mal construits » : masse, centrage, poussées, capteurs de travers, vent quelconque.
#[test]
fn tirages_aleatoires() {
    let n = 240;
    let fils: Vec<_> = (0..8)
        .map(|k| {
            std::thread::spawn(move || {
                (k..n)
                    .step_by(8)
                    .map(|g| {
                        let p = Parametres::tire(g as u64);
                        let (b, m) = Mission::neuve(p, g as u64).tout();
                        let sain = b.reussi
                            || (m.vol.etat == Etat::Stationnaire
                                && m.altitude() > 8.0
                                && m.q.roulis().abs() < 0.3
                                && m.q.tangage().abs() < 0.35);
                        (g, b, p, m.vol.etat, m.vol.alerte, sain)
                    })
                    .collect::<Vec<_>>()
            })
        })
        .collect();
    let r: Vec<_> = fils.into_iter().flat_map(|f| f.join().unwrap()).collect();
    let ok = r.iter().filter(|x| x.1.reussi).count();
    for x in r.iter().filter(|x| !x.1.reussi).take(12) {
        println!("ECHEC {} etape {} {:?} {:?} t {:.0} alt mini {:.1} | masse {:.2} cg {:.3} trainee {:.2} prop {:.2} pousse {:.2?} vent {:.1} {:.1} cm {:.2}", x.0, x.1.etape, x.3, x.4, x.1.t, x.1.alt_mini, x.2.masse, x.2.cg.x, x.2.trainee, x.2.prop, x.2.poussee, x.2.vent.x, x.2.vent.y, x.2.aero_cm)
    }
    let max =
        |f: fn(&elanion_simulateur::mission::Bilan) -> f32| r.iter().filter(|x| x.1.reussi).map(|x| f(&x.1)).fold(0f32, f32::max);
    println!("tirages : {ok}/{n} missions reussies ; pire perte d'altitude {:.1} m, pire toucher {:.2} m/s, transition la plus longue {:.1} s", max(|b| b.perte_alt), max(|b| b.choc), max(|b| b.t_transition));
    let perdus = r.iter().filter(|x| !x.5).count();
    println!("avions perdus : {perdus}/{n}");
    assert!(perdus == 0 && ok as f32 >= 0.95 * n as f32);
}
/// La page web utilise ces fonctions : on vérifie qu'elles déroulent bien la mission.
#[test]
fn passerelle_web() {
    use elanion_simulateur::web;
    web::demarre(1, 2.0, 0.0, 0.3, 1);
    let mut n = 0;
    while web::pas() == 1 && n < 12_000 {
        n += 1
    }
    println!("demo web : {:.0} s", n as f32 * 0.02);
    assert!(n > 4000 && n < 12_000)
}

/// Les élevons doivent bouger dans le même sens au sol (réglage des servos) et en vol. Négatif = bord de fuite vers le haut.
#[test]
fn sens_des_elevons() {
    let mut m = Monde::neuf(Parametres::default(), 11);
    m.avance(3.0);
    m.manches.tangage = -1.0;
    m.avance(0.1);
    assert!(m.s.elevon_d < -0.1 && m.s.elevon_g < -0.1, "au sol, manche tiré : les deux élevons montent");
    m.manches = Manches { roulis: 1.0, ..Default::default() };
    m.avance(0.1);
    assert!(m.s.elevon_d < -0.1 && m.s.elevon_g > 0.1, "au sol, manche à droite : le droit monte, le gauche descend");
    for (tangage, roulis) in [(-1.0, 0.0), (0.0, 1.0)] {
        let mut m = croisiere(Parametres::default(), 12);
        let repos = (m.s.elevon_d, m.s.elevon_g);
        m.manches.tangage = tangage;
        m.manches.roulis = roulis;
        let (mut d, mut g) = (0.0, 0.0);
        for _ in 0..150 {
            m.pas();
            d += m.s.elevon_d - repos.0;
            g += m.s.elevon_g - repos.1;
        }
        if roulis > 0.0 {
            assert!(d < 0.0 && g > 0.0, "en vol, roulis à droite : {d} {g}")
        } else {
            assert!(d < 0.0 && g < 0.0, "en vol, manche tiré : {d} {g}")
        }
    }
}

// ---------------------------------------------------------------- version 2 : position, train, voltige, retour
fn ecart(m: &Monde) -> f32 {
    m.pos.x.hypot(m.pos.y)
}
/// En avion, à environ `h` mètres.
fn en_avion(p: Parametres, g: u64, h: f32) -> Monde {
    let mut m = Monde::neuf(p, g);
    decolle(&mut m, 14.0);
    m.manches.avion = true;
    let mut t = 0.0;
    while m.vol.etat != Etat::Croisiere && t < 25.0 {
        m.avance(0.1);
        t += 0.1
    }
    assert_eq!(m.vol.etat, Etat::Croisiere);
    m.manches.tangage = -1.0;
    while m.altitude() < h && t < 90.0 {
        m.avance(0.1);
        t += 0.1
    }
    m.manches.tangage = 0.0;
    m.avance(4.0);
    m
}
#[test]
fn stationnaire_immobile() {
    for (v, lim) in [(0.0, 0.6), (3.0, 1.0), (4.0, 1.5), (5.0, 3.5)] {
        for g in [3, 8, 21, 34] {
            let mut m = Monde::neuf(vent(v, 40.0, v * 0.2), g);
            decolle(&mut m, 3.0);
            m.avance(7.0);
            let o = m.pos;
            let (mut d, mut h) = (0f32, 0f32);
            for _ in 0..300 {
                m.avance(0.1);
                d = d.max((m.pos.x - o.x).hypot(m.pos.y - o.y));
                h = h.max((m.pos.z - o.z).abs())
            }
            println!("mains lâchées 30 s, vent {v} m/s (graine {g}) : écart {d:.2} m, hauteur ±{h:.2} m");
            assert!(d < lim && h < 0.75);
        }
    }
}
#[test]
fn train_automatique() {
    let mut m = Monde::neuf(Parametres::default(), 13);
    arme(&mut m);
    assert!(m.train > 0.99);
    decolle_encore(&mut m, 14.0);
    m.avance(4.0);
    assert!(m.train < 0.01, "en hauteur, les pieds rentrent");
    m.manches.avion = true;
    m.avance(12.0);
    assert!(m.vol.etat == Etat::Croisiere && m.train < 0.01);
    m.manches.avion = false;
    m.avance(12.0);
    m.manches.gaz = 0.0;
    let mut t = 0.0;
    while m.vol.etat != Etat::Sol && t < 60.0 {
        m.avance(0.02);
        t += 0.02;
        if m.altitude() < 1.0 {
            assert!(m.train > 0.99, "pieds pas sortis à {:.1} m", m.altitude())
        }
    }
    assert_eq!(m.vol.etat, Etat::Sol);
    assert!(m.choc < 1.0);
}
fn decolle_encore(m: &mut Monde, h: f32) {
    m.manches.gaz = 0.9;
    let mut t = 0.0;
    while m.altitude() < h && t < 30.0 {
        m.avance(0.05);
        t += 0.05
    }
    m.manches.gaz = 0.5
}
/// Déroule une figure et rend (tours en roulis, tours en tangage, altitude perdue, secondes, facteur de charge maxi).
fn figure(m: &mut Monde, f: Figure) -> (f32, f32, f32, f32, f32) {
    let h = m.altitude();
    m.manches.figure = f;
    let (mut r, mut q, mut bas, mut t, mut n) = (0f32, 0f32, h, 0f32, 0f32);
    let mut calme = 0.0;
    while t < 16.0 && calme < 1.0 {
        m.pas();
        t += 0.001;
        r += m.w.x * 0.001;
        q += m.w.y * 0.001;
        bas = bas.min(m.altitude());
        n = n.max(m.facteur);
        if t > 0.5 {
            m.manches.figure = Figure::Aucune
        }
        calme = if t > 1.0
            && m.q.roulis().abs() < 0.2
            && m.q.tangage().abs() < 0.35
            && m.w.norme() < 0.6
            && (r.abs() > 6.0 || q.abs() > 5.5)
        {
            calme + 0.001
        } else {
            0.0
        }
    }
    (r / 6.2832, q / 6.2832, h - bas, t, n)
}
#[test]
fn tonneau_et_looping() {
    for (v, g) in [(0.0, 1), (3.0, 2), (5.0, 3)] {
        let mut m = en_avion(vent(v, 60.0, v * 0.2), g, 40.0);
        let (r, _, p, t, n) = figure(&mut m, Figure::Tonneau);
        println!("tonneau, vent {v} : {r:.2} tour, {p:.1} m perdus, {t:.1} s, {n:.1} g");
        assert!((r - 1.0).abs() < 0.12 && p < 9.0 && m.vol.etat == Etat::Croisiere);
        let mut m = en_avion(vent(v, 60.0, v * 0.2), g, 50.0);
        let (_, q, p, t, n) = figure(&mut m, Figure::Looping);
        println!("looping, vent {v} : {q:.2} tour, {p:.1} m perdus, {t:.1} s, {n:.1} g");
        assert!(q > 0.85 && p < 18.0 && n < 5.2 && m.vol.etat == Etat::Croisiere);
    }
}
#[test]
fn voltige_a_la_main() {
    let mut m = en_avion(vent(2.0, 0.0, 0.4), 5, 70.0);
    m.manches.acro = true;
    m.manches.gaz = 0.9;
    m.manches.roulis = 1.0;
    m.manches.tangage = 0.0;
    let mut r = 0.0;
    for _ in 0..3000 {
        m.pas();
        r += m.w.x * 0.001
    }
    println!("3 s de manche à fond : {:.1} tours", r / 6.2832);
    assert!(r / 6.2832 > 1.6);
    m.manches.roulis = 0.0;
    m.manches.acro = false;
    m.manches.gaz = 0.5;
    m.avance(4.0);
    assert!(m.q.roulis().abs() < 0.25 && m.vol.etat == Etat::Croisiere, "lâcher la voltige remet à plat");
    // sur le dos : il doit y rester tant qu'on ne touche à rien, puis se redresser quand on coupe la voltige
    let mut m = en_avion(Parametres::default(), 6, 70.0);
    m.manches.acro = true;
    m.manches.gaz = 0.8;
    m.manches.roulis = 1.0;
    let mut r = 0.0;
    while r < 2.75 {
        m.pas();
        r += m.w.x * 0.001
    }
    m.manches.roulis = 0.0;
    m.avance(1.0);
    assert!(m.q.roulis().abs() > 2.4, "sur le dos : {:.0}°", deg(m.q.roulis()));
    m.manches.acro = false;
    m.avance(5.0);
    assert!(m.q.roulis().abs() < 0.25 && m.altitude() > 8.0);
}
#[test]
fn plancher_de_voltige() {
    for g in 0..6 {
        let mut m = en_avion(vent(3.0, 60.0 * g as f32, 0.6), 40 + g, 45.0);
        m.manches.acro = true;
        m.manches.gaz = 1.0;
        m.manches.tangage = 0.7;
        let mut bas = 99f32;
        for _ in 0..90 {
            m.avance(0.1);
            bas = bas.min(m.altitude())
        }
        println!("piqué manche bloqué : point le plus bas {bas:.1} m");
        assert!(bas > 2.5)
    }
}
#[test]
fn retour_automatique_en_avion() {
    let mut m = en_avion(vent(3.0, 110.0, 0.6), 7, 40.0);
    m.avance(25.0);
    let loin = ecart(&m);
    m.def.radio_coupee = true;
    let (ok, choc, t) = jusqu_au_sol(&mut m);
    println!("radio perdue à {loin:.0} m : posé à {:.1} m du départ en {t:.0} s, {choc:.2} m/s", ecart(&m));
    assert!(loin > 300.0 && ok && ecart(&m) < 6.0 && choc < 1.0 && m.train > 0.99);
}
#[test]
fn retour_automatique_en_stationnaire() {
    let mut m = Monde::neuf(vent(2.0, 200.0, 0.4), 8);
    decolle(&mut m, 4.0);
    m.manches.tangage = 1.0;
    m.avance(13.0);
    m.manches.tangage = 0.0;
    m.avance(2.0);
    let loin = ecart(&m);
    m.def.radio_coupee = true;
    let mut haut = 0f32;
    let mut t = 0.0;
    while m.vol.etat != Etat::Desarme && t < 150.0 {
        m.avance(0.1);
        t += 0.1;
        haut = haut.max(m.altitude())
    }
    println!("radio perdue en stationnaire à {loin:.0} m : monte à {haut:.0} m, posé à {:.1} m du départ en {t:.0} s", ecart(&m));
    assert!(loin > 35.0 && haut > 10.0 && ecart(&m) < 6.0 && m.altitude() < 0.1)
}
#[test]
fn radio_revenue_pendant_le_retour() {
    let mut m = en_avion(Parametres::default(), 9, 40.0);
    m.avance(15.0);
    m.def.radio_coupee = true;
    m.avance(6.0);
    assert_eq!(m.vol.alerte, Alerte::Maison);
    m.def.radio_coupee = false;
    m.avance(1.0);
    assert!(!m.vol.rentre && m.vol.etat == Etat::Croisiere, "le pilote reprend la main tout de suite")
}
#[test]
fn sans_gps_il_se_pose_sur_place() {
    let mut m = en_avion(Parametres::default(), 10, 30.0);
    m.def.gps_mort = true;
    m.avance(3.0);
    let a = m.pos;
    m.def.radio_coupee = true;
    let (ok, choc, _) = jusqu_au_sol(&mut m);
    println!("radio et GPS perdus : posé à {:.0} m de là, {choc:.2} m/s", (m.pos.x - a.x).hypot(m.pos.y - a.y));
    assert!(ok && choc < 1.0)
}
#[test]
fn optique_en_panne() {
    let mut m = Monde::neuf(vent(3.0, 0.0, 0.6), 11);
    decolle(&mut m, 5.0);
    m.def.optique_morte = true;
    m.avance(6.0);
    let o = m.pos;
    let mut d = 0f32;
    for _ in 0..300 {
        m.avance(0.1);
        d = d.max((m.pos.x - o.x).hypot(m.pos.y - o.y))
    }
    println!("capteur optique en panne, GPS seul : écart {d:.1} m");
    assert!(d < 6.0)
}
#[test]
fn batterie_faible_il_rentre() {
    let mut m = en_avion(Parametres::default(), 12, 40.0);
    m.avance(20.0);
    m.energie = 6.1;
    m.avance(14.0);
    assert!(m.vol.rentre, "{:?} {:.1} V", m.vol.alerte, m.vol.bat.vide);
    let (ok, _, _) = jusqu_au_sol(&mut m);
    println!("batterie presque vide : rentré, posé à {:.1} m du départ, {:.1} V", ecart(&m), m.tension);
    assert!(ok || (m.vol.etat == Etat::Sol && m.altitude() < 0.1))
}
/// 160 retours automatiques avec des avions mal construits et du vent.
#[test]
fn retours_aleatoires() {
    let n = 160;
    let fils: Vec<_> = (0..8)
        .map(|k| {
            std::thread::spawn(move || {
                (k..n)
                    .step_by(8)
                    .map(|g| {
                        let p = Parametres::tire(g as u64 + 500);
                        let mut m = Monde::neuf(p, g as u64);
                        decolle(&mut m, 14.0);
                        m.manches.avion = true;
                        m.avance(20.0);
                        m.manches.roulis = (g % 5) as f32 * 0.2 - 0.4;
                        m.avance(6.0 + (g % 7) as f32 * 4.0);
                        let loin = ecart(&m);
                        m.def.radio_coupee = true;
                        let mut t = 0.0;
                        while m.vol.etat != Etat::Desarme && t < 220.0 {
                            m.avance(0.1);
                            t += 0.1
                        }
                        m.avance(1.5);
                        (
                            g,
                            loin,
                            ecart(&m),
                            m.choc,
                            m.altitude() < 0.2 && m.q.roulis().abs() < 0.25 && m.q.tangage().abs() < 0.25,
                            t,
                            p,
                            (m.altitude(), deg(m.q.roulis()), deg(m.q.tangage())),
                        )
                    })
                    .collect::<Vec<_>>()
            })
        })
        .collect();
    let r: Vec<_> = fils.into_iter().flat_map(|f| f.join().unwrap()).collect();
    for x in r.iter().filter(|x| !x.4 || x.2 > 8.0).take(10) {
        println!("RETOUR RATÉ {} : parti de {:.0} m, fini à {:.1} m, debout {} (h {:.2} r {:.0}° t {:.0}°), {:.0} s, masse {:.2} vent {:.1} {:.1} trainée {:.2} prop {:.2}", x.0, x.1, x.2, x.4, x.7 .0, x.7 .1, x.7 .2, x.5, x.6.masse, x.6.vent.x, x.6.vent.y, x.6.trainee, x.6.prop)
    }
    let ok = r.iter().filter(|x| x.4 && x.2 <= 8.0).count();
    let perdus = r.iter().filter(|x| !x.4).count();
    let m = r.iter().filter(|x| x.4).map(|x| x.2).fold(0f32, f32::max);
    println!("retours automatiques : {ok}/{n} posés à moins de 8 m (pire {m:.1} m), {perdus} perdus");
    assert!(perdus == 0 && ok as f32 >= 0.95 * n as f32);
}
/// Aucune secousse, quelle que soit la hauteur (l'optique, le laser et le GPS se passent le relais).
#[test]
fn stationnaire_doux_a_toute_hauteur() {
    for h in [2.0f32, 5.0, 8.0, 10.0, 10.8, 12.0, 20.0] {
        let mut m = Monde::neuf(vent(1.6, 200.0, 0.2), 7);
        decolle(&mut m, h);
        m.avance(6.0);
        let mut p = 0f32;
        for _ in 0..25_000 {
            m.pas();
            p = p.max(m.w.x.abs()).max(m.w.y.abs())
        }
        assert!(deg(p) < 25.0, "secousse de {:.0} °/s à {h} m", deg(p));
    }
}

// ---------------------------------------------------------------- version 3 : hélice arrière arrêtée en drone, gaz et pieds au choix
#[test]
fn helice_arriere_arretee_en_drone() {
    for (v, g) in [(0.0, 1), (4.0, 2), (6.0, 3)] {
        let mut m = Monde::neuf(vent(v, 70.0, v * 0.2), g);
        decolle(&mut m, 12.0);
        for (t, r, l) in [(1.0, 0.0, 0.0), (-1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0), (0.0, 0.0, 0.0)] {
            m.manches = Manches { tangage: t, roulis: r, lacet: l, ..m.manches };
            for _ in 0..4000 {
                m.pas();
                assert!(m.vol.etat == Etat::Stationnaire && m.s.prop == 0.0, "vent {v}, commande {:.2}", m.s.prop)
            }
        }
    }
    // et elle s'arrête aussi en revenant d'un vol d'avion
    let mut m = en_avion(vent(3.0, 0.0, 0.5), 4, 30.0);
    m.manches.avion = false;
    m.avance(10.0);
    assert!(m.vol.etat == Etat::Stationnaire && m.s.prop == 0.0 && m.prop < 0.03);
}
#[test]
fn gaz_directs_en_avion() {
    let mut avant = 0.0;
    for g in [0.0f32, 0.25, 0.5, 0.75, 1.0] {
        let mut m = en_avion(Parametres::default(), 21, 40.0);
        let h = m.altitude();
        m.manches.gaz = g;
        m.avance(25.0);
        let (mut v, mut mini, mut dh, mut c) = (0f32, 99f32, 0f32, 0f32);
        for _ in 0..100 {
            m.avance(0.1);
            v += m.v_air * 0.01;
            mini = mini.min(m.v_air);
            dh = dh.max((m.altitude() - h).abs());
            c += m.s.prop * 0.01
        }
        println!(
            "gaz {:3.0} % : {:.0} km/h (mini {:.0}), moteur {:.0} %, altitude ±{dh:.1} m, {:.1} A",
            g * 100.0,
            v * 3.6,
            mini * 3.6,
            c * 100.0,
            m.courant
        );
        assert!(m.vol.etat == Etat::Croisiere && mini > 11.5 && dh < 4.0 && v < 27.5);
        assert!(v >= avant - 0.3, "plus de gaz doit donner plus de vitesse");
        avant = v
    }
    // la réponse est immédiate : le moteur suit le manche en moins d'une seconde
    let mut m = en_avion(Parametres::default(), 22, 40.0);
    m.manches.gaz = 0.9;
    m.avance(0.8);
    assert!((m.s.prop - 0.9).abs() < 0.03, "{:.2}", m.s.prop);
}
#[test]
fn gaz_coupes_puis_retour_en_drone() {
    // les gaz restés en bas ou en haut ne doivent pas faire tomber ni grimper l'avion quand on repasse en drone
    for g in [0.0, 1.0] {
        let mut m = en_avion(vent(2.0, 0.0, 0.4), 23, 30.0);
        m.manches.gaz = g;
        m.avance(6.0);
        m.manches.avion = false;
        m.avance(10.0);
        let h = m.altitude();
        m.avance(8.0);
        println!("gaz restés à {g} : altitude {h:.1} puis {:.1} m", m.altitude());
        assert!(m.vol.etat == Etat::Stationnaire && (m.altitude() - h).abs() < 1.5);
        m.manches.gaz = 0.5;
        m.avance(0.2);
        m.manches.gaz = 0.1;
        m.avance(5.0);
        assert!(m.altitude() < h - 2.0, "une fois repassés au milieu, les gaz commandent de nouveau")
    }
}
#[test]
fn pieds_au_choix() {
    let mut m = Monde::neuf(Parametres::default(), 24);
    arme(&mut m);
    m.manches.pieds = Pieds::Rentres;
    m.avance(3.0);
    assert!(m.train > 0.99, "au sol, il refuse de rentrer les pieds");
    decolle_encore(&mut m, 5.0);
    m.avance(4.0);
    assert!(m.train < 0.01, "rentrés à 5 m, alors que l'automatisme attend 9 m");
    // il descend mais ne touche pas le sol sur le ventre
    m.manches.gaz = 0.0;
    let mut bas = 99f32;
    for _ in 0..200 {
        m.avance(0.1);
        bas = bas.min(m.altitude())
    }
    println!("pieds rentrés, manche en bas : reste à {bas:.2} m, alerte {:?}", m.vol.alerte);
    assert!(bas > 0.8 && m.vol.alerte == Alerte::Pieds);
    m.manches.pieds = Pieds::Auto;
    let mut t = 0.0;
    while m.vol.etat != Etat::Sol && t < 30.0 {
        m.avance(0.1);
        t += 0.1
    }
    assert!(m.vol.etat == Etat::Sol && m.train > 0.99 && m.choc < 1.0);
    // sortis en plein vol d'avion, puis de nouveau rentrés
    let mut m = en_avion(Parametres::default(), 25, 40.0);
    m.manches.pieds = Pieds::Sortis;
    m.avance(4.0);
    assert!(m.train > 0.99 && m.vol.etat == Etat::Croisiere);
    m.manches.pieds = Pieds::Rentres;
    m.avance(4.0);
    assert!(m.train < 0.01);
    // radio perdue avec les pieds imposés rentrés : il les sort quand même
    m.def.radio_coupee = true;
    let (ok, choc, _) = jusqu_au_sol(&mut m);
    println!("radio perdue, pieds imposés rentrés : posé {ok}, {choc:.2} m/s");
    assert!(ok && choc < 1.0 && m.train > 0.99);
}
/// Au-delà de sa limite de vent en drone, il recule mais reste sain, et il prévient.
#[test]
fn vent_trop_fort_en_drone() {
    let mut alertes = 0;
    for g in 0..6 {
        let mut m = Monde::neuf(vent(7.5, 60.0 * g as f32, 1.2), 60 + g);
        decolle(&mut m, 8.0);
        let (mut i, mut bas, mut vu) = (0f32, 99f32, false);
        for _ in 0..300 {
            m.avance(0.1);
            i = i.max(m.q.roulis().abs()).max(m.q.tangage().abs());
            bas = bas.min(m.altitude());
            vu |= m.vol.alerte == Alerte::Vent
        }
        println!("vent 7,5 m/s : recule de {:.0} m, incliné {:.0}°, plus bas {bas:.1} m, prévenu {vu}", ecart(&m), deg(i));
        assert!(m.vol.etat == Etat::Stationnaire && deg(i) < 40.0 && bas > 2.0);
        alertes += vu as u32
    }
    assert!(alertes >= 5);
}
