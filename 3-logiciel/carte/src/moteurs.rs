//! DShot300 vers les cinq contrôleurs moteur, fabriqué par les machines PIO (aucune charge pour le processeur).
use elanion_noyau::dshot;
use embassy_rp::{
    gpio::Level,
    peripherals::{PIO0, PIO1},
    pio::{program::pio_asm, Common, Config, Direction, Instance, LoadedProgram, Pin, ShiftConfig, ShiftDirection, StateMachine},
};
/// 8 cycles par bit : 1 = haut pendant 6/8, 0 = haut pendant 3/8. À 300 kbit/s : horloge à 2,4 MHz.
pub fn programme<'d, P: Instance>(c: &mut Common<'d, P>) -> LoadedProgram<'d, P> {
    let p = pio_asm!(
        ".side_set 1",
        ".wrap_target",
        "bit:",
        "out x, 1 side 0 [1]",
        "jmp !x zero side 1 [2]",
        "jmp bit side 1 [2]",
        "zero:",
        "nop side 0 [2]",
        ".wrap"
    );
    c.load_program(&p.program)
}
/// Le bon diviseur à 150 MHz est 62,5 (0x3E80 en 1/256) : vérifié à la compilation, parce qu'un débordement ici ne se voit qu'au banc.
const _: () = assert!(
    embassy_rp::pio_programs::clock_divider::calculate_pio_clock_divider_value(150_000_000, 2_400_000).to_bits() == 0x3E80
);
pub fn prepare<'d, P: Instance, const N: usize>(sm: &mut StateMachine<'d, P, N>, prg: &LoadedProgram<'d, P>, pin: &Pin<'d, P>) {
    let mut c = Config::default();
    c.use_program(prg, &[pin]);
    // surtout pas U24F8::from_num(150 MHz) : il déborde (16,7 millions au plus) et le DShot part 9,5 fois trop vite
    c.clock_divider = embassy_rp::pio_programs::clock_divider::calculate_pio_clock_divider(2_400_000);
    c.shift_out = ShiftConfig { auto_fill: true, threshold: 16, direction: ShiftDirection::Left };
    sm.set_config(&c);
    sm.set_pins(Level::Low, &[pin]);
    sm.set_pin_dirs(Direction::Out, &[pin]);
    sm.set_enable(true);
}
pub struct Moteurs {
    pub a: StateMachine<'static, PIO0, 0>,
    pub b: StateMachine<'static, PIO0, 1>,
    pub c: StateMachine<'static, PIO0, 2>,
    pub d: StateMachine<'static, PIO0, 3>,
    pub p: StateMachine<'static, PIO1, 0>,
}
impl Moteurs {
    /// Commandes 0..1 : AV droite, AR gauche, AV gauche, AR droite, propulsion.
    pub fn envoie(&mut self, c: [f32; 5]) {
        let t = |x: f32| (dshot::trame(dshot::valeur(x), false) as u32) << 16;
        self.a.tx().try_push(t(c[0]));
        self.b.tx().try_push(t(c[1]));
        self.c.tx().try_push(t(c[2]));
        self.d.tx().try_push(t(c[3]));
        self.p.tx().try_push(t(c[4]));
    }
    /// Les moteurs à l'arrêt sifflent (ordre spécial DShot n° 3) : pour retrouver l'avion dans l'herbe, sans buzzer.
    pub fn bipe(&mut self) {
        let t = (dshot::trame(3, true) as u32) << 16;
        self.a.tx().try_push(t);
        self.b.tx().try_push(t);
        self.c.tx().try_push(t);
        self.d.tx().try_push(t);
        self.p.tx().try_push(t);
    }
}
