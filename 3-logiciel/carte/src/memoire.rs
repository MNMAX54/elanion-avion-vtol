//! Calibrages gardés dans les 4 derniers Ko de la flash.
use elanion_noyau::{boussole::Boussole, crsf::crc8, maths::V3};
use embassy_rp::{
    flash::{Blocking, Flash, ERASE_SIZE},
    peripherals::FLASH,
};
pub const TAILLE: usize = 4 * 1024 * 1024;
const ICI: u32 = (TAILLE - ERASE_SIZE) as u32;
const N: usize = 80;
#[derive(Clone, Copy)]
pub struct Calibrage {
    pub horizon: V3,
    /// [fermé, ouvert] en microsecondes : AV droite, AR gauche, AV gauche, AR droite
    pub volets: [[u16; 2]; 4],
    pub elevon_centre: [u16; 2],
    pub elevon_inverse: [u8; 2],
    /// [rentré, sorti] : nez, droite, gauche
    pub train: [[u16; 2]; 3],
    pub boussole: Boussole,
    /// sens de montage du capteur optique (0 à 7), 255 = jamais étalonné
    pub flux: u8,
}
impl Default for Calibrage {
    fn default() -> Self {
        Calibrage {
            horizon: V3 { x: 0.0, y: 0.0, z: 0.0 },
            volets: [[1350, 1650], [1650, 1350], [1650, 1350], [1350, 1650]],
            elevon_centre: [1500; 2],
            elevon_inverse: [0, 1],
            train: [[2050, 950], [2050, 950], [950, 2050]],
            boussole: Boussole::default(),
            flux: 255,
        }
    }
}
pub type Memoire = Flash<'static, FLASH, Blocking, TAILLE>;
impl Calibrage {
    fn octets(&self) -> [u8; N] {
        let mut b = [0u8; N];
        b[..4].copy_from_slice(b"ELA2");
        let c = self.boussole.centre;
        for (i, v) in [self.horizon.x, self.horizon.y, self.horizon.z, c.x, c.y, c.z].iter().enumerate() {
            b[4 + 4 * i..8 + 4 * i].copy_from_slice(&v.to_le_bytes())
        }
        let mut k = 28;
        for v in self.volets.iter().chain(self.train.iter()).flatten().chain(self.elevon_centre.iter()) {
            b[k..k + 2].copy_from_slice(&v.to_le_bytes());
            k += 2
        }
        b[60] = self.elevon_inverse[0];
        b[61] = self.elevon_inverse[1];
        b[62] = self.boussole.pose;
        b[63] = self.boussole.faite as u8;
        b[64] = self.flux;
        b[N - 1] = crc8(&b[..N - 1]);
        b
    }
    pub fn lit(f: &mut Memoire) -> Option<Self> {
        let mut b = [0u8; N];
        f.blocking_read(ICI, &mut b).ok()?;
        if &b[..4] != b"ELA2" || crc8(&b[..N - 1]) != b[N - 1] {
            return None;
        }
        let r = |i: usize| f32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
        let u = |i: usize| u16::from_le_bytes([b[28 + 2 * i], b[29 + 2 * i]]);
        let v = |i: usize| V3 { x: r(i), y: r(i + 4), z: r(i + 8) };
        Some(Calibrage {
            horizon: v(4),
            volets: core::array::from_fn(|i| [u(2 * i), u(2 * i + 1)]),
            train: core::array::from_fn(|i| [u(8 + 2 * i), u(9 + 2 * i)]),
            elevon_centre: [u(14), u(15)],
            elevon_inverse: [b[60], b[61]],
            boussole: Boussole { centre: v(16), pose: b[62] % 24, faite: b[63] == 1 },
            flux: b[64],
        })
    }
    pub fn ecrit(&self, f: &mut Memoire) -> bool {
        f.blocking_erase(ICI, ICI + ERASE_SIZE as u32).is_ok() && f.blocking_write(ICI, &self.octets()).is_ok()
    }
}
