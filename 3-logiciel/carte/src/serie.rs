//! Deux ports série de plus, fabriqués par le bloc PIO2 : GPS (aller-retour) et capteur optique (retour).
use embassy_rp::{
    gpio::Level,
    pio::{program::pio_asm, Common, Config, Direction, Instance, Pin, ShiftConfig, ShiftDirection, StateMachine},
};
/// Émetteur 8N1 dont on peut changer la vitesse : un GPS neuf parle à 9600, 38400 ou 115200 bauds selon le vendeur.
pub struct Emetteur<P: Instance + 'static, const N: usize> {
    sm: StateMachine<'static, P, N>,
}
impl<P: Instance, const N: usize> Emetteur<P, N> {
    pub fn neuf(c: &mut Common<'static, P>, mut sm: StateMachine<'static, P, N>, pin: &Pin<'static, P>) -> Self {
        let p = pio_asm!(
            ".side_set 1 opt",
            ".wrap_target",
            "pull side 1 [7]",
            "set x, 7 side 0 [7]",
            "bit:",
            "out pins, 1",
            "jmp x-- bit [6]",
            ".wrap"
        );
        let g = c.load_program(&p.program);
        sm.set_pins(Level::High, &[pin]);
        sm.set_pin_dirs(Direction::Out, &[pin]);
        let mut k = Config::default();
        k.set_out_pins(&[pin]);
        k.use_program(&g, &[pin]);
        k.shift_out = ShiftConfig { auto_fill: false, threshold: 32, direction: ShiftDirection::Right };
        k.clock_divider = Self::div(115_200);
        sm.set_config(&k);
        sm.set_enable(true);
        Emetteur { sm }
    }
    fn div(b: u32) -> fixed::types::U24F8 {
        embassy_rp::pio_programs::clock_divider::calculate_pio_clock_divider(8 * b)
    }
    pub async fn envoie(&mut self, bauds: u32, d: &[u8]) {
        self.sm.set_clock_divider(Self::div(bauds));
        for o in d {
            self.sm.tx().wait_push(*o as u32).await
        }
        embassy_time::Timer::after_micros(60_000_000 / bauds as u64).await
    }
}
