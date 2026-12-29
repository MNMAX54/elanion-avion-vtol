//! Neuf servos analogiques à 50 Hz : quatre pour les volets, deux pour les élevons, trois pour le train.
use crate::memoire::Calibrage;
use embassy_rp::pwm::{Config, Pwm};
pub const NB: usize = 9;
/// Quatre paires de sorties ; la dernière paire n'utilise que sa première voie.
pub struct Servos {
    pub p: [Pwm<'static>; 5],
    cfg: [Config; 5],
}
pub fn config() -> Config {
    let mut c = Config::default();
    let hz = embassy_rp::clocks::clk_sys_freq();
    c.divider = fixed::types::U12F4::from_num(hz / 1_000_000);
    c.top = 19_999;
    c.compare_a = 0;
    c.compare_b = 0;
    c
}
impl Servos {
    pub fn neuf(p: [Pwm<'static>; 5]) -> Self {
        Servos { p, cfg: [config(), config(), config(), config(), config()] }
    }
    /// Largeurs d'impulsion en microsecondes.
    pub fn impulsions(&mut self, us: [u16; NB]) {
        for i in 0..5 {
            self.cfg[i].compare_a = us[2 * i].min(2500);
            if 2 * i + 1 < NB {
                self.cfg[i].compare_b = us[2 * i + 1].min(2500)
            }
            self.p[i].set_config(&self.cfg[i])
        }
    }
}
/// Ordres de vol -> microsecondes. `volets` 0..1, élevons en radians (positif = vers le bas), `train` 0 rentré, 1 sorti.
pub fn traduit(c: &Calibrage, volets: f32, el: [f32; 2], train: f32) -> [u16; NB] {
    let mut u = [0u16; NB];
    let entre = |a: [u16; 2], k: f32| (a[0] as f32 + (a[1] as f32 - a[0] as f32) * k.clamp(0.0, 1.0)) as u16;
    for i in 0..4 {
        u[i] = entre(c.volets[i], volets)
    }
    for i in 0..2 {
        let k = if c.elevon_inverse[i] != 0 { -1.0 } else { 1.0 };
        u[4 + i] = (c.elevon_centre[i] as f32 + k * el[i] * 57.296 * 10.3).clamp(900.0, 2100.0) as u16
    }
    for i in 0..3 {
        u[6 + i] = entre(c.train[i], train)
    }
    u
}
