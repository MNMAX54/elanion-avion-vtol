//! Centrale inertielle ICM-42688-P en SPI.
use elanion_noyau::{capteurs::icm42688, V3};
use embassy_rp::{
    gpio::Output,
    peripherals::SPI0,
    spi::{Blocking, Spi},
};
use embassy_time::Timer;
pub struct Centrale {
    pub spi: Spi<'static, SPI0, Blocking>,
    pub cs: Output<'static>,
    pub ok: bool,
}
impl Centrale {
    fn ecrit(&mut self, r: u8, v: u8) {
        self.cs.set_low();
        let _ = self.spi.blocking_write(&[r, v]);
        self.cs.set_high()
    }
    fn lit(&mut self, r: u8) -> u8 {
        let mut b = [r | 0x80, 0];
        self.cs.set_low();
        let _ = self.spi.blocking_transfer_in_place(&mut b);
        self.cs.set_high();
        b[1]
    }
    pub async fn demarre(&mut self) {
        for _ in 0..5 {
            self.ecrit(0x11, 0x01);
            Timer::after_millis(5).await; // remise à zéro
            self.ok = self.lit(0x75) == 0x47; // identité attendue de la puce
            if self.ok {
                self.ecrit(0x4E, 0x0F);
                Timer::after_millis(1).await; // gyro + accéléro en mode précis
                self.ecrit(0x4F, 0x06);
                self.ecrit(0x50, 0x06); // ±2000 °/s et ±16 g, 1000 mesures/s
                self.ecrit(0x52, 0x11);
                Timer::after_millis(50).await;
                return;
            } // filtre interne à 250 Hz
            Timer::after_millis(50).await;
        }
    }
    pub fn mesure(&mut self) -> Option<(V3, V3)> {
        if !self.ok {
            return None;
        }
        let mut b = [0u8; 13];
        b[0] = 0x1F | 0x80;
        self.cs.set_low();
        let r = self.spi.blocking_transfer_in_place(&mut b);
        self.cs.set_high();
        r.ok()?;
        let mut d = [0u8; 12];
        d.copy_from_slice(&b[1..]);
        if d.iter().all(|x| *x == 0) || d.iter().all(|x| *x == 0xFF) {
            None
        } else {
            Some(icm42688(&d))
        }
    }
}
