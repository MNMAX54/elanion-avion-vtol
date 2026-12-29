//! ÉLANION — programme de la carte de vol (Raspberry Pi Pico 2, RP2350).
//!
//! Coeur 1 : la régulation seule, 1000 fois par seconde. Coeur 0 : radio, GPS, boussole, capteur optique, baromètre, pitot, batterie, console USB.
//! Si le coeur 0 se bloque, le coeur 1 n'a plus ni radio, ni hauteur, ni GPS : il descend à la poussée apprise en vol, sans rien voir.
#![no_std]
#![no_main]
mod centrale;
mod console;
mod memoire;
mod moteurs;
mod serie;
mod servos;
use centrale::Centrale;
use core::cell::RefCell;
use elanion_noyau::{boussole, capteurs, crsf, flux, gps, Alerte, Entrees, Etat, Figure, Manches, Mode, Pieds, Vol, V3};
use embassy_executor::{Executor, Spawner};
use embassy_rp::{
    adc, bind_interrupts,
    gpio::{Level, Output},
    i2c,
    multicore::{spawn_core1, Stack},
    peripherals::{I2C0, PIO0, PIO1, PIO2, UART0, USB},
    pio,
    pio_programs::uart::{PioUartRx, PioUartRxProgram},
    pwm::Pwm,
    spi, uart, usb,
    watchdog::Watchdog,
};
use embassy_sync::{
    blocking_mutex::{raw::CriticalSectionRawMutex as Cs, Mutex},
    channel::Channel,
    signal::Signal,
};
use embassy_time::{with_timeout, Duration, Instant, Ticker, Timer};
use memoire::{Calibrage, Memoire};
use panic_halt as _;
use portable_atomic::{AtomicU32, Ordering::Relaxed};
use static_cell::StaticCell;

bind_interrupts!(struct Irqs {
    PIO0_IRQ_0 => pio::InterruptHandler<PIO0>; PIO1_IRQ_0 => pio::InterruptHandler<PIO1>; PIO2_IRQ_0 => pio::InterruptHandler<PIO2>; UART0_IRQ => uart::BufferedInterruptHandler<UART0>;
    I2C0_IRQ => i2c::InterruptHandler<I2C0>; USBCTRL_IRQ => usb::InterruptHandler<USB>; ADC_IRQ_FIFO => adc::InterruptHandler;
});
/// Tout ce que la console et la télémétrie ont le droit de voir.
#[derive(Clone, Copy)]
pub struct Tableau {
    pub etat: Etat,
    pub alerte: Alerte,
    pub roulis: f32,
    pub tangage: f32,
    pub lacet: f32,
    pub alt: f32,
    pub hauteur: f32,
    pub v_air: f32,
    pub calcul_us: u32,
    pub centrale: bool,
    pub manches: Manches,
    pub maison: bool,
    pub optique: bool,
    pub train: f32,
    pub courant: f32,
    pub mah: f32,
    pub vide: f32,
    pub fix: gps::Fix,
    pub etal: u8,
}
/// Ordres de l'atelier (console USB), acceptés uniquement avion désarmé.
pub enum Ordre {
    Horizon,
    Calibrage(Calibrage),
    Servo(usize, u16),
    Essai(usize, f32),
    Pieds(f32),
    Volets(f32),
    Relache,
    Boussole,
    Flux,
}
/// Résultat d'un étalonnage long.
#[derive(Clone, Copy)]
pub enum Resultat {
    Horizon(Option<V3>),
    Boussole(Option<boussole::Boussole>),
    Flux(Option<u8>),
}
static MANCHES: Signal<Cs, Manches> = Signal::new();
static BARO: Signal<Cs, f32> = Signal::new();
static PITOT: Signal<Cs, f32> = Signal::new();
static MAG: Signal<Cs, V3> = Signal::new();
static GPS: Signal<Cs, gps::Fix> = Signal::new();
static FLUX: Signal<Cs, flux::Brut> = Signal::new();
pub static TENSION: AtomicU32 = AtomicU32::new(0);
/// bits : 1 baromètre, 2 pitot, 3 boussole, 4 GPS, 5 capteur optique
pub static CAPTEURS: AtomicU32 = AtomicU32::new(0);
pub static ORDRES: Channel<Cs, Ordre, 4> = Channel::new();
pub static RESULTAT: Signal<Cs, Resultat> = Signal::new();
pub static TABLEAU: Mutex<Cs, RefCell<Option<Tableau>>> = Mutex::new(RefCell::new(None));
static PILE: StaticCell<Stack<65536>> = StaticCell::new();
static EXE1: StaticCell<Executor> = StaticCell::new();

#[embassy_executor::main]
async fn main(sp: Spawner) {
    let p = embassy_rp::init(Default::default());
    let mut mem: Memoire = embassy_rp::flash::Flash::new_blocking(p.FLASH);
    let cal = Calibrage::lit(&mut mem).unwrap_or_default();
    // --- moteurs : GP2 AV droite, GP3 AR gauche, GP4 AV gauche, GP5 AR droite, GP6 propulsion
    let mut p0 = pio::Pio::new(p.PIO0, Irqs);
    let mut p1 = pio::Pio::new(p.PIO1, Irqs);
    let (g0, g1) = (moteurs::programme(&mut p0.common), moteurs::programme(&mut p1.common));
    let b = [
        p0.common.make_pio_pin(p.PIN_2),
        p0.common.make_pio_pin(p.PIN_3),
        p0.common.make_pio_pin(p.PIN_4),
        p0.common.make_pio_pin(p.PIN_5),
    ];
    let bp = p1.common.make_pio_pin(p.PIN_6);
    moteurs::prepare(&mut p0.sm0, &g0, &b[0]);
    moteurs::prepare(&mut p0.sm1, &g0, &b[1]);
    moteurs::prepare(&mut p0.sm2, &g0, &b[2]);
    moteurs::prepare(&mut p0.sm3, &g0, &b[3]);
    moteurs::prepare(&mut p1.sm0, &g1, &bp);
    let mot = moteurs::Moteurs { a: p0.sm0, b: p0.sm1, c: p0.sm2, d: p0.sm3, p: p1.sm0 };
    // --- servos : GP8 à GP11 volets (même ordre), GP12 et GP13 élevons droit et gauche, GP14 GP15 GP22 pieds nez, droite, gauche
    let k = servos::config;
    let ser = servos::Servos::neuf([
        Pwm::new_output_ab(p.PWM_SLICE4, p.PIN_8, p.PIN_9, k()),
        Pwm::new_output_ab(p.PWM_SLICE5, p.PIN_10, p.PIN_11, k()),
        Pwm::new_output_ab(p.PWM_SLICE6, p.PIN_12, p.PIN_13, k()),
        Pwm::new_output_ab(p.PWM_SLICE7, p.PIN_14, p.PIN_15, k()),
        Pwm::new_output_a(p.PWM_SLICE3, p.PIN_22, k()),
    ]);
    // --- centrale inertielle : GP16 MISO, GP17 CS, GP18 SCK, GP19 MOSI
    let mut sc = spi::Config::default();
    sc.frequency = 8_000_000;
    let cen = Centrale {
        spi: spi::Spi::new_blocking(p.SPI0, p.PIN_18, p.PIN_19, p.PIN_16, sc),
        cs: Output::new(p.PIN_17, Level::High),
        ok: false,
    };
    let chien = Watchdog::new(p.WATCHDOG);
    spawn_core1(p.CORE1, PILE.init(Stack::new()), move || {
        let e = EXE1.init(Executor::new());
        e.run(|s| s.spawn(regulation(cen, mot, ser, cal, chien).unwrap()))
    });
    // --- radio ExpressLRS : GP0 TX, GP1 RX
    static TX: StaticCell<[u8; 128]> = StaticCell::new();
    static RX: StaticCell<[u8; 256]> = StaticCell::new();
    let mut uc = uart::Config::default();
    uc.baudrate = 420_000;
    sp.spawn(radio(uart::BufferedUart::new(p.UART0, p.PIN_0, p.PIN_1, Irqs, TX.init([0; 128]), RX.init([0; 256]), uc)).unwrap());
    // --- GPS : GP27 reçoit, GP28 envoie. Capteur optique : GP7 reçoit
    let mut p2 = pio::Pio::new(p.PIO2, Irqs);
    let g = PioUartRxProgram::new(&mut p2.common);
    let (rg, rf) = (
        PioUartRx::new(115_200, &mut p2.common, p2.sm0, p.PIN_27, &g),
        PioUartRx::new(115_200, &mut p2.common, p2.sm1, p.PIN_7, &g),
    );
    let pt = p2.common.make_pio_pin(p.PIN_28);
    let tg = serie::Emetteur::neuf(&mut p2.common, p2.sm2, &pt);
    sp.spawn(satellites(rg, tg).unwrap());
    sp.spawn(optique(rf).unwrap());
    // --- baromètre, pitot et boussole : GP20 SDA, GP21 SCL
    let mut ic = i2c::Config::default();
    ic.frequency = 400_000;
    sp.spawn(air(i2c::I2c::new_async(p.I2C0, p.PIN_21, p.PIN_20, Irqs, ic)).unwrap());
    sp.spawn(
        batterie(
            adc::Adc::new(p.ADC, Irqs, adc::Config::default()),
            adc::Channel::new_pin(p.PIN_26, embassy_rp::gpio::Pull::None),
            Output::new(p.PIN_25, Level::Low),
        )
        .unwrap(),
    );
    console::demarre(&sp, usb::Driver::new(p.USB, Irqs), mem, cal);
}

/// La boucle de vol. Rien d'autre ne tourne sur ce coeur.
#[embassy_executor::task]
async fn regulation(
    mut cen: Centrale,
    mut mot: moteurs::Moteurs,
    mut ser: servos::Servos,
    mut cal: Calibrage,
    mut chien: Watchdog,
) {
    static VOL: StaticCell<Vol> = StaticCell::new();
    static ETB: StaticCell<boussole::Etalonnage> = StaticCell::new();
    let vol = VOL.init(Vol::default());
    let etb = ETB.init(Default::default());
    vol.att.horizon = cal.horizon;
    for _ in 0..500 {
        mot.envoie([0.0; 5]);
        Timer::after_millis(1).await
    }
    cen.demarre().await;
    let mut prochain = Instant::now();
    let mut avant = Instant::now();
    let mut n = 0u32;
    // un servo commandé depuis la console garde sa position ; les autres (élevons surtout) suivent toujours la radio
    let mut manuel = [None::<u16>; servos::NB];
    let mut essai: Option<(usize, f32, Instant)> = None;
    let mut man = Manches::default();
    let mut vu = Instant::now();
    let mut a_vole = false;
    let mut etf = flux::Etalonnage::default();
    let mut fin_etal: Option<(bool, Instant)> = None;
    let mut dernier = gps::Fix::default();
    chien.start(Duration::from_millis(600));
    loop {
        // attente active : l'alarme d'embassy est servie par le coeur 0, et ce coeur-ci doit continuer même si l'autre plante
        prochain = (prochain + Duration::from_millis(1)).max(Instant::now());
        while Instant::now() < prochain {
            core::hint::spin_loop()
        }
        let t0 = Instant::now();
        let dt = (t0 - avant).as_micros() as f32 * 1e-6;
        avant = t0;
        chien.feed(Duration::from_millis(600));
        let (acc, gyro) = cen.mesure().unwrap_or_default();
        let m = MANCHES.try_take();
        if let Some(x) = m {
            man = x;
            vu = t0
        }
        let brut_mag = MAG.try_take();
        let brut_flux = FLUX.try_take();
        let fix = GPS.try_take();
        if let Some(f) = fix {
            dernier = f
        }
        // pendant un nouvel étalonnage, l'ancien ne doit plus tirer sur le cap : il ferait refuser le nouveau
        let mesure_bous = matches!(fin_etal, Some((true, _)));
        let mag = if cal.boussole.faite && !mesure_bous { brut_mag.map(|b| cal.boussole.corrige(b)) } else { None };
        let fl =
            brut_flux.map(|b| flux::Flux { h: b.h, f: if cal.flux < 8 { b.f.map(|f| flux::pose(cal.flux, f)) } else { None } });
        let s = vol.pas(&Entrees {
            dt,
            gyro,
            acc,
            baro: BARO.try_take(),
            pitot: PITOT.try_take(),
            tension: f32::from_bits(TENSION.load(Relaxed)),
            flux: fl,
            gps: fix,
            mag,
            manches: m,
        });
        let repos = s.etat == Etat::Desarme && !man.arme;
        if !repos {
            manuel = Default::default();
            essai = None;
            fin_etal = None
        }
        if s.etat as u8 >= Etat::Stationnaire as u8 {
            a_vole = true
        }
        // étalonnages : on bouge l'avion à la main pendant que la carte apprend
        if let Some((bous, fin)) = fin_etal {
            if bous {
                if let Some(b) = brut_mag {
                    etb.ajoute(b, vol.att.q)
                }
            } else if let Some(f) = brut_flux.and_then(|b| b.f) {
                etf.ajoute(f, vol.att.taux)
            }
            if t0 > fin || (bous && etb.n >= boussole::NB) {
                fin_etal = None;
                RESULTAT.signal(if bous { Resultat::Boussole(etb.calcule()) } else { Resultat::Flux(etf.calcule()) })
            }
        }
        while let Ok(o) = ORDRES.try_receive() {
            if repos {
                match o {
                    Ordre::Horizon => RESULTAT.signal(Resultat::Horizon(vol.att.calibre_horizon())),
                    Ordre::Calibrage(c) => {
                        cal = c;
                        vol.att.horizon = c.horizon;
                        manuel[4..6].fill(None) // un élevon qu'on vient de régler suit de nouveau la radio
                    }
                    Ordre::Servo(i, u) => {
                        if i < servos::NB {
                            manuel[i] = Some(u.clamp(700, 2300))
                        }
                    }
                    Ordre::Pieds(k) => {
                        let v = servos::traduit(&cal, 0.0, [0.0; 2], k);
                        (6..9).for_each(|i| manuel[i] = Some(v[i]))
                    }
                    Ordre::Volets(k) => {
                        let v = servos::traduit(&cal, k, [0.0; 2], 1.0);
                        (0..4).for_each(|i| manuel[i] = Some(v[i]))
                    }
                    Ordre::Essai(i, c) => essai = Some((i.min(4), c.clamp(0.0, 0.15), t0 + Duration::from_millis(1200))),
                    Ordre::Relache => {
                        manuel = Default::default();
                        essai = None
                    }
                    Ordre::Boussole => {
                        etb.n = 0;
                        fin_etal = Some((true, t0 + Duration::from_secs(45)))
                    }
                    Ordre::Flux => {
                        etf = Default::default();
                        fin_etal = Some((false, t0 + Duration::from_secs(12)))
                    }
                }
            }
        }
        let mut c = [s.vents[0], s.vents[1], s.vents[2], s.vents[3], s.prop];
        if let Some((i, v, fin)) = essai {
            c = [0.0; 5];
            if t0 < fin {
                c[i] = v
            } else {
                essai = None
            }
        }
        n = n.wrapping_add(1);
        let perdu = a_vole && s.etat == Etat::Desarme && t0 - vu > Duration::from_secs(8);
        if perdu && n % 1500 < 12 {
            mot.bipe()
        } else {
            mot.envoie(c)
        }
        if n % 10 == 0 {
            let auto = servos::traduit(&cal, s.volets, [s.elevon_d, s.elevon_g], s.train);
            ser.impulsions(core::array::from_fn(|i| manuel[i].unwrap_or(auto[i])))
        }
        if n % 20 == 0 {
            let q = vol.att.q;
            let t = Tableau {
                etat: s.etat,
                alerte: s.alerte,
                roulis: q.roulis(),
                tangage: q.tangage(),
                lacet: q.lacet(),
                alt: vol.vert.alt - vol.alt_sol,
                hauteur: vol.hauteur(),
                v_air: vol.v_air,
                calcul_us: (Instant::now() - t0).as_micros() as u32,
                centrale: cen.ok,
                manches: man,
                maison: vol.maison(),
                optique: vol.pos.optique(),
                train: vol.train,
                courant: vol.bat.courant,
                mah: vol.bat.mah,
                vide: vol.bat.vide,
                fix: dernier,
                etal: fin_etal
                    .map_or(0, |(b, _)| if b { (etb.n * 100 / boussole::NB) as u8 } else { (etf.n / 3).min(100) as u8 }),
            };
            TABLEAU.lock(|x| *x.borrow_mut() = Some(t))
        }
    }
}
/// Voies : 1 roulis, 2 profondeur, 3 gaz, 4 lacet, 5 armement, 6 mode avion, 7 voltige, 8 figure (bas tonneau, haut looping), 9 pieds, 10 mode (bas manuel, milieu assisté, haut économique).
#[embassy_executor::task]
async fn radio(u: uart::BufferedUart) {
    use embedded_io_async::{Read, Write};
    let (mut tx, mut rx) = u.split();
    let mut l = crsf::Lecteur::default();
    let mut b = [0u8; 64];
    let mut n = 0u32;
    let mut out = [0u8; 64];
    loop {
        let Ok(k) = rx.read(&mut b).await else { continue };
        for o in &b[..k] {
            if let Some(v) = l.octet(*o) {
                let f = |i: usize| crsf::normalise(v[i]);
                let fig = if v[7] < 100 {
                    Figure::Aucune
                } else if f(7) > 0.5 {
                    Figure::Looping
                } else if f(7) < -0.5 {
                    Figure::Tonneau
                } else {
                    Figure::Aucune
                };
                MANCHES.signal(Manches {
                    roulis: f(0),
                    tangage: f(1),
                    gaz: (f(2) + 1.0) * 0.5,
                    lacet: f(3),
                    arme: f(4) > 0.3,
                    avion: f(5) > 0.3,
                    acro: f(6) > 0.3,
                    figure: fig,
                    // interrupteur à 3 positions ; non réglé dans la radio, il vaut « milieu » : automatique
                    pieds: if f(8) < -0.5 {
                        Pieds::Rentres
                    } else if f(8) > 0.5 {
                        Pieds::Sortis
                    } else {
                        Pieds::Auto
                    },
                    // pareil : non réglé dans la radio, il vaut « milieu », donc assisté
                    mode: if f(9) < -0.5 && v[9] >= 100 {
                        Mode::Manuel
                    } else if f(9) > 0.5 {
                        Mode::Eco
                    } else {
                        Mode::Assiste
                    },
                });
                n += 1;
                let Some(t) = TABLEAU.lock(|x| *x.borrow()) else { continue };
                let k = match n % 40 {
                    0 => {
                        let r = (100.0 - 100.0 * t.mah / 8000.0).clamp(0.0, 100.0) as u8;
                        crsf::batterie(f32::from_bits(TENSION.load(Relaxed)), t.courant, t.mah as u32, r, &mut out)
                    }
                    14 => crsf::trame(0x21, console::nom(&t).as_bytes(), &mut out),
                    27 => {
                        let g = t.fix;
                        let mut c = [0u8; 15];
                        c[..4].copy_from_slice(&g.lat.to_be_bytes());
                        c[4..8].copy_from_slice(&g.lon.to_be_bytes());
                        let vs = libm::sqrtf(g.vn * g.vn + g.ve * g.ve);
                        c[8..10].copy_from_slice(&((vs * 36.0) as u16).to_be_bytes());
                        let cap = t.lacet.to_degrees();
                        c[10..12].copy_from_slice(&(((if cap < 0.0 { cap + 360.0 } else { cap }) * 100.0) as u16).to_be_bytes());
                        c[12..14].copy_from_slice(&((t.alt + 1000.0) as u16).to_be_bytes());
                        c[14] = g.sats;
                        crsf::trame(0x02, &c, &mut out)
                    }
                    _ => 0,
                };
                if k > 0 {
                    let _ = tx.write_all(&out[..k]).await;
                }
            }
        }
    }
}
fn vu(bit: u32, ok: bool) {
    if ok {
        CAPTEURS.fetch_or(1 << bit, Relaxed);
    } else {
        CAPTEURS.fetch_and(!(1 << bit), Relaxed);
    }
}
#[embassy_executor::task]
async fn satellites(mut rx: PioUartRx<'static, PIO2, 0>, mut tx: serie::Emetteur<PIO2, 2>) {
    let mut o = [0u8; 64];
    let n = gps::configuration(&mut o);
    let mut l = gps::Lecteur::default();
    Timer::after_millis(800).await;
    loop {
        // tant qu'il ne répond pas comme prévu, on lui redit quoi faire, à chaque vitesse possible
        for b in [115_200, 38_400, 9_600, 57_600] {
            tx.envoie(b, &o[..n]).await;
            Timer::after_millis(120).await
        }
        while let Ok(f) = with_timeout(Duration::from_millis(1500), async {
            loop {
                if let Some(f) = l.octet(rx.read_u8().await) {
                    break f;
                }
            }
        })
        .await
        {
            vu(4, true);
            GPS.signal(f)
        }
        vu(4, false)
    }
}
#[embassy_executor::task]
async fn optique(mut rx: PioUartRx<'static, PIO2, 1>) {
    let mut l = flux::Lecteur::default();
    loop {
        match with_timeout(Duration::from_millis(500), rx.read_u8()).await {
            Ok(b) => {
                if let Some(f) = l.octet(b) {
                    vu(5, true);
                    FLUX.signal(f)
                }
            }
            Err(_) => vu(5, false),
        }
    }
}
#[embassy_executor::task]
async fn air(mut b: i2c::I2c<'static, I2C0, i2c::Async>) {
    const BMP: u16 = 0x76;
    const PIT: u16 = 0x28;
    const QL: u16 = 0x0D;
    const QP: u16 = 0x2C;
    Timer::after_millis(100).await;
    let mut c = [0u8; 24];
    let mut cal = None;
    let mut p0 = 0f32;
    let mut n0 = 0u32;
    let (mut brut, mut pareil) = ([0u8; 6], 0u32);
    let mut puce = 0u16;
    let mut tic = Ticker::every(Duration::from_millis(20));
    let d = Duration::from_millis(6);
    let mut n = 0u32;
    loop {
        tic.next().await;
        n += 1;
        if cal.is_none() {
            if let Ok(Ok(())) = with_timeout(d, b.write_read_async(BMP, [0x88u8], &mut c)).await {
                cal = Some(capteurs::Bmp280::lit(&c));
                let _ = with_timeout(d, b.write_async(BMP, [0xF5u8, 0x08])).await;
                let _ = with_timeout(d, b.write_async(BMP, [0xF4u8, 0x33])).await;
                continue;
            }
        }
        if let Some(k) = cal {
            let mut r = [0u8; 6];
            if let Ok(Ok(())) = with_timeout(d, b.write_read_async(BMP, [0xF7u8], &mut r)).await {
                let v = |i: usize| (r[i] as i32) << 12 | (r[i + 1] as i32) << 4 | (r[i + 2] as i32) >> 4;
                let (_, p) = k.convertit(v(3), v(0));
                pareil = if r == brut { pareil + 1 } else { 0 };
                brut = r;
                if v(0) == 0x80000 || pareil >= 25 {
                    // 0x80000 : rien n'est encore mesuré, ou la puce a redémarré ; 25 lectures identiques : elle est figée.
                    // Mesure jetée, puce reconfigurée au tour suivant.
                    vu(1, false);
                    cal = None
                } else if (50_000.0..110_000.0).contains(&p) {
                    vu(1, true);
                    if n0 < 50 {
                        n0 += 1;
                        p0 += (p - p0) / n0 as f32
                    }
                    BARO.signal(capteurs::altitude(p, p0))
                }
            } else {
                vu(1, false)
            }
        }
        let mut r = [0u8; 4];
        if let Ok(Ok(())) = with_timeout(d, b.read_async(PIT, &mut r)).await {
            if let Some(p) = capteurs::ms4525(&r) {
                vu(2, true);
                PITOT.signal(p)
            }
        } else {
            vu(2, false)
        }
        // boussole : QMC5883L (0x0D) ou QMC5883P (0x2C), selon le module GPS
        if puce == 0 {
            if n % 25 == 1 {
                if let Ok(Ok(())) = with_timeout(d, b.write_async(QL, [0x0Bu8, 0x01])).await {
                    if let Ok(Ok(())) = with_timeout(d, b.write_async(QL, [0x09u8, 0x1D])).await {
                        puce = QL
                    }
                } else if let Ok(Ok(())) = with_timeout(d, b.write_async(QP, [0x29u8, 0x06])).await {
                    let _ = with_timeout(d, b.write_async(QP, [0x0Bu8, 0x08])).await;
                    if let Ok(Ok(())) = with_timeout(d, b.write_async(QP, [0x0Au8, 0xCD])).await {
                        puce = QP
                    }
                }
            }
        } else {
            let mut r = [0u8; 6];
            let (reg, k) = if puce == QL { (0x00u8, 1.0 / 3000.0) } else { (0x01, 1.0 / 3750.0) };
            if let Ok(Ok(())) = with_timeout(d, b.write_read_async(puce, [reg], &mut r)).await {
                let v = |i: usize| i16::from_le_bytes([r[i], r[i + 1]]) as f32 * k;
                if r != [0; 6] {
                    vu(3, true);
                    MAG.signal(V3 { x: v(0), y: v(2), z: v(4) })
                }
            } else {
                vu(3, false);
                puce = 0
            }
        }
    }
}
#[embassy_executor::task]
async fn batterie(mut a: adc::Adc<'static, adc::Async>, mut cv: adc::Channel<'static>, mut led: Output<'static>) {
    let mut n = 0u32;
    loop {
        let mut s = 0u32;
        for _ in 0..8 {
            s += a.read(&mut cv).await.unwrap_or(0) as u32
        }
        TENSION.store((s as f32 / 8.0 * 3.3 / 4096.0 * 5.7).to_bits(), Relaxed); // pont 47k/10k
        n += 1;
        let arme = TABLEAU.lock(|x| x.borrow().is_some_and(|t| t.etat != Etat::Desarme));
        if n % if arme { 5 } else { 50 } < if arme { 3 } else { 4 } {
            led.set_high()
        } else {
            led.set_low()
        }
        Timer::after_millis(20).await
    }
}
