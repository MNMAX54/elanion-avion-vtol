//! Pannes de capteurs et erreurs de pilotage : chaque essai échoue sur le programme d'avant la révision.
use elanion_noyau::{maths::*, Alerte, Etat, Figure, Manches};
use elanion_simulateur::{Monde, Parametres};
fn neuf(g: u64) -> Monde {
    Monde::neuf(Parametres { vent: v3(-1.5, -0.5, 0.0), rafale: 0.3, ..Default::default() }, g)
}
fn arme(m: &mut Monde) -> bool {
    m.avance(4.0);
    m.manches = Manches { arme: true, ..Default::default() };
    m.avance(1.5);
    m.vol.etat == Etat::Sol
}
fn decolle(m: &mut Monde, h: f32) {
    assert!(arme(m), "{:?}", m.vol.alerte);
    m.manches.gaz = 0.9;
    let mut t = 0.0;
    while m.altitude() < h && t < 30.0 {
        m.avance(0.05);
        t += 0.05
    }
    m.manches.gaz = 0.5;
    m.avance(2.0)
}
fn en_avion(g: u64, h: f32) -> Monde {
    let mut m = neuf(g);
    decolle(&mut m, 14.0);
    m.manches.avion = true;
    let mut t = 0.0;
    while (m.vol.etat != Etat::Croisiere || m.altitude() < h) && t < 90.0 {
        m.manches.tangage = if m.vol.etat == Etat::Croisiere { -1.0 } else { 0.0 };
        m.avance(0.1);
        t += 0.1
    }
    m.manches.tangage = 0.0;
    m.avance(4.0);
    m
}
fn loin(m: &Monde) -> f32 {
    m.pos.x.hypot(m.pos.y)
}
fn avance_de(m: &mut Monde, d: f32) {
    m.manches.tangage = 1.0;
    let mut t = 0.0;
    while loin(m) < d && t < 80.0 {
        m.avance(0.05);
        t += 0.05
    }
    m.manches.tangage = 0.0;
    m.avance(2.0)
}
/// Point le plus bas pendant `t` secondes.
fn plus_bas(m: &mut Monde, t: f32) -> f32 {
    let mut b = 999f32;
    for _ in 0..(t / 0.05) as u32 {
        m.avance(0.05);
        b = b.min(m.altitude())
    }
    b
}
fn pose(m: &mut Monde, max: f32) -> f32 {
    let mut t = 0.0;
    while m.vol.etat != Etat::Desarme && t < max {
        m.avance(0.1);
        t += 0.1
    }
    t
}
#[test]
fn retour_apres_un_long_stationnaire() {
    let mut m = neuf(1);
    decolle(&mut m, 5.0);
    avance_de(&mut m, 42.0);
    m.avance(90.0);
    m.def.radio_coupee = true;
    pose(&mut m, 150.0);
    assert!(loin(&m) < 6.0, "posé à {:.0} m", loin(&m))
}
#[test]
fn n_arme_pas_sans_barometre_ni_centrale() {
    for k in 0..3 {
        let mut m = neuf(2);
        m.def.baro_muet = k == 0;
        m.avance(3.0);
        m.def.imu_morte = k == 1;
        m.def.imu_figee = k == 2;
        assert!(!arme(&mut m) && m.vol.alerte == Alerte::Capteurs, "cas {k} : {:?} {:?}", m.vol.etat, m.vol.alerte)
    }
}
#[test]
fn barometre_perdu_en_vol() {
    for g in 1..4 {
        let mut m = neuf(g);
        decolle(&mut m, 25.0);
        let h = m.altitude();
        m.def.baro_muet = true;
        m.avance(60.0);
        assert!(
            (m.altitude() - h).abs() < 5.0 && m.vol.alerte == Alerte::Capteurs,
            "{h:.0} -> {:.0} m, {:?}",
            m.altitude(),
            m.vol.alerte
        )
    }
    let mut m = en_avion(1, 45.0);
    m.def.baro_ecart = 1690.0; // puce redémarrée
    assert!(plus_bas(&mut m, 20.0) > 25.0)
}
#[test]
fn pitot_bouche_puis_retour_en_drone() {
    let mut m = en_avion(1, 45.0);
    m.def.pitot_fige = Some(0.5 * RHO * m.v_air * m.v_air);
    m.manches.avion = false;
    let b = plus_bas(&mut m, 30.0);
    assert!(b > 25.0, "descend à {b:.0} m")
}
#[test]
fn fil_de_mesure_de_tension_coupe() {
    let mut m = neuf(1);
    decolle(&mut m, 5.0);
    m.def.tension_nulle = true;
    m.avance(4.0);
    assert!(m.altitude() < 7.0 && m.vol.alerte == Alerte::Batterie, "{:.1} m {:?}", m.altitude(), m.vol.alerte)
}
#[test]
fn laser_bouche_au_decollage() {
    let mut m = neuf(1);
    m.def.laser_bloque = Some(0.05);
    assert!(arme(&mut m));
    m.manches.gaz = 0.8;
    m.avance(3.0);
    m.manches.gaz = 0.5;
    m.avance(8.0);
    m.manches.gaz = 0.1;
    m.choc = 0.0;
    let mut t = 0.0;
    while m.vol.etat != Etat::Sol && t < 60.0 {
        m.avance(0.05);
        t += 0.05
    }
    assert!(m.altitude() < 0.3 && m.choc < 1.0, "déclaré posé à {:.1} m, choc {:.1}", m.altitude(), m.choc)
}
#[test]
fn sans_boussole_pas_de_retour_promis() {
    let mut m = neuf(1);
    m.def.mag_morte = true;
    m.q = Quat::euler(0.0, 0.0, 2.0);
    decolle(&mut m, 5.0);
    assert!(!m.vol.maison())
}
#[test]
fn une_figure_ne_repart_jamais_seule() {
    for (reste, coupure) in [(true, 0.7), (false, 20.0)] {
        let mut m = en_avion(1, 60.0);
        m.manches.figure = Figure::Looping;
        m.avance(if reste { 12.0 } else { 0.8 });
        if !reste {
            m.manches.figure = Figure::Aucune
        }
        m.def.radio_coupee = true;
        m.avance(coupure);
        m.def.radio_coupee = false;
        let mut q = 0f32;
        for _ in 0..12_000 {
            m.pas();
            q += m.w.y * 0.001
        }
        assert!(q.abs() < 1.0, "{:.1} tour", q / 6.283)
    }
}
#[test]
fn pas_de_depart_en_avion_pres_du_sol() {
    let mut m = en_avion(2, 40.0);
    m.avance(10.0);
    m.def.radio_coupee = true;
    let mut t = 0.0;
    while !(m.vol.etat == Etat::Stationnaire && m.altitude() < 2.5) && t < 200.0 {
        m.avance(0.05);
        t += 0.05
    }
    m.def.radio_coupee = false;
    m.avance(3.0);
    assert!(m.vol.etat == Etat::Stationnaire && m.s.prop == 0.0, "{:?}", m.vol.etat);
    let mut m = neuf(4);
    arme(&mut m);
    m.manches.avion = true;
    m.manches.gaz = 0.9;
    m.avance(4.0);
    assert!(m.vol.etat == Etat::Sol && m.vol.alerte == Alerte::Gaz)
}
#[test]
fn batterie_critique_le_reste() {
    let mut m = Monde::neuf(Parametres::default(), 12);
    m.pack.1 = 0.018;
    decolle(&mut m, 14.0);
    m.manches.avion = true;
    m.avance(35.0);
    m.energie = 6.0;
    let (mut vu, mut n, mut e, mut t) = (false, 0, m.vol.etat, 0.0);
    let mut rendu = false;
    while !(vu && matches!(m.vol.etat, Etat::Sol | Etat::Desarme)) && t < 400.0 {
        m.avance(0.05);
        t += 0.05;
        vu |= m.vol.rentre;
        rendu |= vu && !m.vol.rentre && !matches!(m.vol.etat, Etat::Sol | Etat::Desarme);
        if m.vol.etat != e {
            e = m.vol.etat;
            n += (vu && e == Etat::Transition) as u32
        }
    }
    assert!(vu && n == 0 && !rendu, "{n} nouvelles transitions, main rendue en vol : {rendu}")
}
#[test]
fn laser_perdu_apres_une_pente() {
    let mut m = neuf(1);
    m.def.pente = 0.08;
    decolle(&mut m, 3.5);
    avance_de(&mut m, 80.0);
    m.def.optique_morte = true;
    m.choc = 0.0;
    m.avance(12.0);
    assert!(m.choc < 1.5, "choc {:.1} m/s", m.choc)
}
#[test]
fn ficelles_puis_manche_en_bas() {
    let mut m = neuf(1);
    arme(&mut m);
    m.def.ficelles = true;
    m.manches.gaz = 0.7;
    m.avance(5.0);
    m.manches.gaz = 0.0;
    m.avance(5.0);
    assert_eq!(m.vol.etat, Etat::Sol)
}
#[test]
fn elevon_bloque_les_helices_le_rattrapent() {
    for c in 0..2 {
        let mut m = en_avion(5, 65.0);
        m.def.elevon_bloque = Some((c, 5f32.to_radians()));
        let b = plus_bas(&mut m, 30.0);
        assert!(b > 5.0 && m.vol.etat == Etat::Stationnaire, "élevon {c} : {b:.0} m")
    }
}
#[test]
fn retour_de_loin_sans_pitot() {
    let mut m = neuf(1);
    m.def.pitot_mort = true;
    decolle(&mut m, 6.0);
    avance_de(&mut m, 108.0);
    m.def.radio_coupee = true;
    pose(&mut m, 200.0);
    assert!(loin(&m) < 8.0, "posé à {:.0} m", loin(&m))
}
#[test]
fn centrale_perdue_les_moteurs_s_arretent() {
    let mut m = neuf(1);
    decolle(&mut m, 5.0);
    m.def.imu_morte = true;
    m.avance(10.0);
    assert!(m.vol.etat == Etat::Desarme && m.s.vents == [0.0; 4]);
    // mais une courte coupure se rattrape
    let mut m = en_avion(3, 50.0);
    m.def.imu_morte = true;
    m.avance(1.5);
    m.def.imu_morte = false;
    m.avance(8.0);
    assert!(m.vol.etat == Etat::Croisiere && m.altitude() > 40.0)
}
#[test]
fn pas_de_calibration_en_tournant_lentement() {
    let mut a = elanion_noyau::attitude::Attitude::default();
    for _ in 0..8000 {
        a.calibre_sol(v3(0.0, 0.0, 0.09), v3(0.0, 0.0, -G), 0.001)
    }
    assert!(!a.calibre)
}
#[test]
fn hauteur_de_retour_malgre_la_meteo() {
    let mut m = neuf(2);
    decolle(&mut m, 14.0);
    avance_de(&mut m, 42.0);
    for _ in 0..60 {
        m.def.baro_ecart += 0.14;
        m.avance(0.8)
    }
    m.manches.gaz = 0.2;
    while m.altitude() > 5.0 {
        m.avance(0.05)
    }
    m.manches.gaz = 0.5;
    m.avance(1.0);
    m.manches.tangage = 0.0;
    m.def.radio_coupee = true;
    let mut h = 0f32;
    for _ in 0..200 {
        m.avance(0.1);
        h = h.max(m.altitude())
    }
    assert!(h > 9.5, "ne monte qu'à {h:.1} m")
}
#[test]
fn coeur_0_arrete_il_se_pose() {
    let n = (0..12u64)
        .filter(|g| {
            let mut m = Monde::neuf(Parametres::tire(g + 900), *g);
            decolle(&mut m, 5.0);
            m.avance(5.0);
            m.def.coeur0 = true;
            pose(&mut m, 180.0);
            m.vol.etat == Etat::Desarme && m.altitude() < 0.5 && m.q.roulis().abs() < 0.3 && m.q.tangage().abs() < 0.3
        })
        .count();
    assert!(n >= 11, "{n}/12")
}
#[test]
fn surface_qui_bouge_et_saut_du_gps() {
    let mut m = neuf(3);
    decolle(&mut m, 3.0);
    m.avance(5.0);
    let p = m.pos;
    m.def.eau = [0.0, 1.0];
    m.avance(60.0);
    let a = (m.pos.x - p.x).hypot(m.pos.y - p.y);
    let mut m = neuf(3);
    decolle(&mut m, 15.0);
    m.avance(5.0);
    let p = m.pos;
    m.def.gps_saut = [30.0, 0.0];
    m.avance(15.0);
    let b = (m.pos.x - p.x).hypot(m.pos.y - p.y);
    assert!(a < 8.0 && b < 6.0, "dérive {a:.0} m, saut {b:.0} m")
}
#[test]
fn le_souffle_au_sol_ne_condamne_pas_le_laser() {
    for s in [-3.0, 3.0] {
        let mut m = neuf(2);
        m.def.souffle = s;
        decolle(&mut m, 4.0);
        assert!(
            !m.vol.vert.laser_mort && (m.altitude() - 4.0).abs() < 1.5,
            "souffle {s} : {:.1} m, {:?}",
            m.altitude(),
            m.vol.alerte
        )
    }
}
#[test]
fn radio_revenue_il_s_arrete_sur_place() {
    let mut m = neuf(1);
    decolle(&mut m, 14.0);
    avance_de(&mut m, 60.0);
    m.def.radio_coupee = true;
    m.avance(6.0);
    m.def.radio_coupee = false;
    m.avance(0.5);
    let p = m.pos;
    m.avance(15.0);
    let d = (m.pos.x - p.x).hypot(m.pos.y - p.y);
    assert!(!m.vol.rentre && d < 9.0, "continue sur {d:.0} m")
}
#[test]
fn une_coupure_ne_libere_pas_les_gaz() {
    let mut m = en_avion(1, 35.0);
    m.manches.gaz = 0.0;
    m.manches.avion = false;
    m.avance(12.0);
    let h = m.altitude();
    m.def.radio_coupee = true;
    m.avance(0.8);
    m.def.radio_coupee = false;
    m.avance(8.0);
    assert!((m.altitude() - h).abs() < 3.0, "{h:.0} -> {:.0} m", m.altitude())
}
#[test]
fn baisser_l_interrupteur_arrete_la_voltige() {
    let mut m = en_avion(1, 60.0);
    m.manches.acro = true;
    m.avance(1.0);
    m.manches.avion = false;
    let b = plus_bas(&mut m, 12.0);
    assert!(m.vol.etat == Etat::Stationnaire && b > 30.0, "{:?} {b:.0} m", m.vol.etat)
}
#[test]
fn la_jauge_de_batterie_ne_derive_pas() {
    let r = elanion_noyau::reglages::Reglages::DEFAUT;
    let mut b = elanion_noyau::batterie::Batterie::default();
    b.mah = 5000.0;
    for _ in 0..200_000 {
        b.avance(&[0.0; 4], 0.535, 15.0, &r, 0.001) // environ 4,3 A, la croisière
    }
    let vrai = b.courant * 200.0 / 3.6;
    assert!((b.mah - 5000.0 - vrai).abs() < 0.03 * vrai, "{:.0} mAh au lieu de {vrai:.0}", b.mah - 5000.0)
}
// --- les protections ne doivent pas se déclencher sur un avion sain
#[test]
fn sortie_de_voltige_plus_bas_reste_en_avion() {
    for g in 1..9 {
        let mut m = en_avion(g, 80.0);
        m.manches.acro = true;
        let h = m.altitude();
        let mut t = 0.0;
        while m.altitude() > h - 25.0 && t < 10.0 {
            m.manches.tangage = if m.q.tangage() > -0.6 { 0.4 } else { 0.0 };
            m.avance(0.02);
            t += 0.02
        }
        m.manches.tangage = 0.0;
        m.manches.acro = false;
        let mut sorti = false;
        for _ in 0..80 {
            m.avance(0.05);
            sorti |= m.vol.etat != Etat::Croisiere
        }
        assert!(t < 10.0 && !sorti, "graine {g} : éjecté du mode avion après une descente voulue")
    }
}
#[test]
fn un_obstacle_ne_condamne_pas_le_laser_mais_la_boue_si() {
    for g in 1..9 {
        let mut m = neuf(g);
        decolle(&mut m, 1.1);
        let x = m.pos.x;
        m.def.obstacle = [x + 1.0, x + 3.0, m.altitude() - 0.15]; // il passe à 15 cm dessous
        m.manches.tangage = 0.25;
        for _ in 0..80 {
            m.avance(0.05);
            assert!(!m.vol.vert.laser_mort, "graine {g} : laser condamné par un obstacle")
        }
    }
    let mut m = neuf(1);
    decolle(&mut m, 5.0);
    m.def.laser_bloque = Some(0.05);
    m.avance(1.0);
    assert!(m.vol.vert.laser_mort)
}
#[test]
fn un_gps_qui_ment_puis_se_tait_ne_prive_pas_de_l_optique() {
    let mut pire = 0f32;
    for g in 1..9 {
        let mut m = neuf(g);
        decolle(&mut m, 3.0);
        m.avance(4.0);
        m.def.gps_v = [1.2, 0.0];
        m.avance(4.0);
        m.def.gps_v = [0.0; 2];
        m.def.gps_mort = true;
        let p = m.pos;
        m.avance(30.0);
        pire = pire.max((m.pos.x - p.x).hypot(m.pos.y - p.y))
    }
    assert!(pire < 8.0, "dérive de {pire:.0} m")
}
