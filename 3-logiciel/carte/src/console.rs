//! Console USB : l'avion apparaît comme un port série. Taper « aide ».
use crate::{
    memoire::{Calibrage, Memoire},
    Ordre, Resultat, Tableau, CAPTEURS, ORDRES, RESULTAT, TABLEAU, TENSION,
};
use core::fmt::Write;
use elanion_noyau::{maths::deg, Alerte, Etat, Mode};
use embassy_executor::Spawner;
use embassy_rp::{peripherals::USB, usb::Driver};
use embassy_time::{with_timeout, Duration, Timer};
use embassy_usb::{
    class::cdc_acm::{CdcAcmClass, State},
    UsbDevice,
};
use heapless::String;
use portable_atomic::Ordering::Relaxed;
use static_cell::StaticCell;
type D = Driver<'static, USB>;
type K = CdcAcmClass<'static, D>;
/// Texte affiché (et annoncé) par la radio.
pub fn nom(t: &Tableau) -> &'static str {
    match (t.alerte, t.etat) {
        (Alerte::Maison, _) => "RETOUR MAISON\0",
        (Alerte::Plancher, _) => "TROP BAS\0",
        (Alerte::Decrochage, _) => "DECROCHAGE\0",
        (Alerte::Pieds, _) => "SORS LES PIEDS\0",
        (Alerte::Vent, _) => "VENT TROP FORT\0",
        (Alerte::Calibration, _) => "NE PAS BOUGER\0",
        (Alerte::Radio, _) => "RADIO\0",
        (Alerte::Batterie, _) => "BATTERIE\0",
        (Alerte::Pitot, _) => "PITOT\0",
        (Alerte::Gaz, _) => "GAZ EN BAS\0",
        (Alerte::Inclinaison, _) => "INCLINE\0",
        (Alerte::Capteurs, _) => "CAPTEURS\0",
        (Alerte::Secours, _) => "SECOURS\0",
        (Alerte::TransitionRatee, _) => "TRANSIT RATEE\0",
        (_, Etat::Desarme) => {
            if t.fix.ok && t.fix.sats >= 7 && t.fix.prec < 3.5 {
                "PRET GPS OK\0"
            } else {
                "PRET SANS GPS\0"
            }
        }
        (_, Etat::Sol) => {
            if t.maison {
                "ARME\0"
            } else {
                "ARME SANS GPS\0"
            }
        }
        (_, Etat::Stationnaire) => {
            if t.manches.mode == Mode::Manuel {
                "DRONE MANUEL\0"
            } else {
                "STATIONNAIRE\0"
            }
        }
        (_, Etat::Transition) => "TRANSITION\0",
        (_, Etat::Croisiere) => {
            if t.manches.mode == Mode::Manuel {
                "AVION MANUEL\0"
            } else if t.manches.acro {
                "VOLTIGE\0"
            } else if t.manches.mode == Mode::Eco {
                "AVION ECO\0"
            } else {
                "AVION\0"
            }
        }
        (_, Etat::Retour) => "RETOUR\0",
    }
}
pub fn demarre(sp: &Spawner, d: D, mem: Memoire, cal: Calibrage) {
    let mut c = embassy_usb::Config::new(0xc0de, 0xcafe);
    c.manufacturer = Some("ELANION");
    c.product = Some("Controleur de vol");
    c.max_power = 100;
    static A: StaticCell<[u8; 256]> = StaticCell::new();
    static B: StaticCell<[u8; 256]> = StaticCell::new();
    static M: StaticCell<[u8; 64]> = StaticCell::new();
    static S: StaticCell<State> = StaticCell::new();
    let mut b = embassy_usb::Builder::new(d, c, A.init([0; 256]), B.init([0; 256]), &mut [], M.init([0; 64]));
    let k = CdcAcmClass::new(&mut b, S.init(State::new()), 64);
    sp.spawn(usb(b.build()).unwrap());
    sp.spawn(console(k, mem, cal).unwrap());
}
#[embassy_executor::task]
async fn usb(mut d: UsbDevice<'static, D>) -> ! {
    d.run().await
}
async fn dit(k: &mut K, s: &str) {
    for m in s.as_bytes().chunks(63) {
        if !matches!(with_timeout(Duration::from_millis(300), k.write_packet(m)).await, Ok(Ok(()))) {
            return;
        }
    }
}
const AIDE: &str = "\r\nELANION - commandes (avion desarme) :\r\n  etat                  capteurs, attitude, radio\r\n  horizon               avion a plat et immobile\r\n  boussole              45 s : tourne l'avion dans TOUS les sens, dehors, loin du metal\r\n  flux                  12 s : balance l'avion a la main, a 50 cm d'un sol avec des motifs\r\n  servo N US            bouge un servo (0-3 volets AVD ARG AVG ARD, 4-5 elevons D G, 6-8 pieds nez D G)\r\n  ferme N US / ouvre N US     butees d'un volet (0 a 3)\r\n  rentre N US / sorti N US    butees d'un pied (0 nez, 1 droite, 2 gauche)\r\n  pieds 0|1   volets 0|1      essaie le mouvement complet\r\n  centre N US   inverse N     elevons (0 droite, 1 gauche)\r\n  essai N %             tourne un moteur 1 s (0 AVD 1 ARG 2 AVG 3 ARD 4 propulsion), 15 % max, HELICES RETIREES\r\n  enregistre   relache\r\n";
#[embassy_executor::task]
async fn console(mut k: K, mut mem: Memoire, mut cal: Calibrage) {
    let mut l: String<64> = String::new();
    let mut b = [0u8; 64];
    let mut confirme = false;
    loop {
        k.wait_connection().await;
        dit(&mut k, "\r\nELANION pret. Taper aide.\r\n> ").await;
        while let Ok(n) = k.read_packet(&mut b).await {
            for c in &b[..n] {
                match *c {
                    b'\r' | b'\n' => {
                        if !l.is_empty() {
                            let t = l.clone();
                            l.clear();
                            let r = ordre(&t, &mut k, &mut mem, &mut cal, &mut confirme).await;
                            dit(&mut k, "\r\n").await;
                            dit(&mut k, &r).await;
                            dit(&mut k, "\r\n> ").await
                        }
                    }
                    8 | 127 => {
                        l.pop();
                    }
                    c if (32..127).contains(&c) => {
                        let _ = l.push(c as char);
                        dit(&mut k, core::str::from_utf8(&[c]).unwrap_or("")).await
                    }
                    _ => {}
                }
            }
        }
    }
}
fn tableau() -> Option<Tableau> {
    TABLEAU.lock(|x| *x.borrow())
}
/// Attend la fin d'un étalonnage en affichant sa progression.
async fn attend(k: &mut K, s: u64) -> Option<Resultat> {
    for _ in 0..s {
        if let Ok(r) = with_timeout(Duration::from_secs(1), RESULTAT.wait()).await {
            return Some(r);
        }
        let mut t: String<24> = String::new();
        let _ = write!(t, "\r{} %   ", tableau().map_or(0, |t| t.etal));
        dit(k, &t).await
    }
    None
}
async fn ordre(t: &str, k: &mut K, mem: &mut Memoire, cal: &mut Calibrage, confirme: &mut bool) -> String<1800> {
    let mut r: String<1800> = String::new();
    let mut m = t.split_whitespace();
    let c = m.next().unwrap_or("");
    let a: Option<usize> = m.next().and_then(|x| x.parse().ok());
    let v: Option<u16> = m.next().and_then(|x| x.parse().ok());
    let us = v.filter(|u| (700..=2300).contains(u));
    let tab = tableau();
    let repos = tab.is_some_and(|t| t.etat == Etat::Desarme && !t.manches.arme);
    if c == "aide" {
        let _ = r.push_str(AIDE);
        return r;
    }
    if c == "etat" {
        if let Some(t) = tab {
            let s = CAPTEURS.load(Relaxed);
            let o = |b: u32| oui(s >> b & 1 != 0);
            let _ = write!(r, "{:?} / {:?}\r\ncentrale {} | barometre {} | pitot {} | boussole {} (etalonnee {}) | optique {} (etalonnee {}) | GPS {} : {} satellites, {:.1} m\r\nbatterie {:.1} V | calcul {} us\r\nroulis {:.1}  tangage {:.1}  cap {:.0} deg | hauteur {:.2} m | vitesse {:.1} m/s\r\nmanches R{:.2} T{:.2} L{:.2} gaz {:.2} arme {} avion {} voltige {} mode {:?}", t.etat, t.alerte, oui(t.centrale), o(1), o(2), o(3), oui(cal.boussole.faite), o(5), oui(cal.flux < 8), o(4), t.fix.sats, t.fix.prec, f32::from_bits(TENSION.load(Relaxed)), t.calcul_us, deg(t.roulis), deg(t.tangage), deg(t.lacet), t.hauteur, t.v_air, t.manches.roulis, t.manches.tangage, t.manches.lacet, t.manches.gaz, oui(t.manches.arme), oui(t.manches.avion), oui(t.manches.acro), t.manches.mode);
        }
        return r;
    }
    if !repos {
        let _ = r.push_str("refuse : desarme d'abord l'avion");
        return r;
    }
    if matches!(c, "horizon" | "boussole" | "flux") {
        RESULTAT.reset();
        ORDRES
            .send(match c {
                "horizon" => Ordre::Horizon,
                "boussole" => Ordre::Boussole,
                _ => Ordre::Flux,
            })
            .await;
        let ok = match attend(
            k,
            if c == "boussole" {
                47
            } else if c == "flux" {
                14
            } else {
                1
            },
        )
        .await
        {
            Some(Resultat::Horizon(Some(h))) => {
                cal.horizon = h;
                true
            }
            Some(Resultat::Boussole(Some(b))) => {
                cal.boussole = b;
                true
            }
            Some(Resultat::Flux(Some(f))) => {
                cal.flux = f;
                true
            }
            _ => false,
        };
        if ok {
            ORDRES.send(Ordre::Calibrage(*cal)).await;
            let g = cal.ecrit(mem);
            let _ = write!(r, "{c} {}", if g { "enregistre" } else { "NON enregistre" });
        } else {
            let _ = r.push_str(match c {
                "horizon" => "impossible : avion pas immobile, ou incline de plus de 9 degres",
                "boussole" => "rate : tourne-le vraiment dans tous les sens, dehors, loin du metal",
                _ => "rate : sol trop uni, trop sombre, ou avion pas assez balance",
            });
        }
        return r;
    }
    let ok = match (c, a) {
        ("servo", Some(i)) if i < 9 && us.is_some() => {
            ORDRES.send(Ordre::Servo(i, us.unwrap())).await;
            true
        }
        ("pieds", Some(i)) if i < 2 => {
            ORDRES.send(Ordre::Pieds(i as f32)).await;
            true
        }
        ("volets", Some(i)) if i < 2 => {
            ORDRES.send(Ordre::Volets(i as f32)).await;
            true
        }
        ("ferme", Some(i)) if i < 4 && us.is_some() => {
            cal.volets[i][0] = us.unwrap();
            true
        }
        ("ouvre", Some(i)) if i < 4 && us.is_some() => {
            cal.volets[i][1] = us.unwrap();
            true
        }
        ("rentre", Some(i)) if i < 3 && us.is_some() => {
            cal.train[i][0] = us.unwrap();
            true
        }
        ("sorti", Some(i)) if i < 3 && us.is_some() => {
            cal.train[i][1] = us.unwrap();
            true
        }
        ("centre", Some(i)) if i < 2 && us.is_some() => {
            cal.elevon_centre[i] = us.unwrap();
            true
        }
        ("inverse", Some(i)) if i < 2 => {
            cal.elevon_inverse[i] ^= 1;
            true
        }
        ("relache", _) => {
            ORDRES.send(Ordre::Relache).await;
            true
        }
        ("enregistre", _) => {
            let g = cal.ecrit(mem);
            let _ = r.push_str(if g { "enregistre" } else { "echec d'ecriture" });
            return r;
        }
        ("essai", Some(i)) if i < 5 && v.is_some_and(|x| x <= 15) => {
            if !*confirme {
                *confirme = true;
                let _ = r.push_str("RETIRE TOUTES LES HELICES, puis retape la commande.");
                return r;
            }
            ORDRES.send(Ordre::Essai(i, v.unwrap() as f32 / 100.0)).await;
            true
        }
        _ => false,
    };
    if ok && matches!(c, "ferme" | "ouvre" | "rentre" | "sorti" | "centre" | "inverse") {
        ORDRES.send(Ordre::Calibrage(*cal)).await
    }
    Timer::after_millis(5).await;
    let _ = r.push_str(if ok { "ok" } else { "commande inconnue ou valeur hors limites (aide)" });
    r
}
fn oui(b: bool) -> &'static str {
    if b {
        "oui"
    } else {
        "NON"
    }
}
