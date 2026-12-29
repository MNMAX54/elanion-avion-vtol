//! DShot : protocole numérique des contrôleurs moteur (ESC).
/// Trame de 16 bits : 11 bits de valeur, 1 bit de télémétrie, 4 bits de contrôle.
pub const fn trame(valeur: u16, telemetrie: bool) -> u16 {
    let v = ((valeur & 0x7FF) << 1) | telemetrie as u16;
    (v << 4) | ((v ^ (v >> 4) ^ (v >> 8)) & 0xF)
}
/// Commande 0..1 -> valeur DShot. 0 = arrêt ; 1 à 47 sont des ordres spéciaux qu'on n'envoie jamais.
pub fn valeur(c: f32) -> u16 {
    if c > 0.001 {
        48 + (crate::maths::borne(c, 0.0, 1.0) * 1999.0) as u16
    } else {
        0
    }
}
#[cfg(test)]
mod essais {
    use super::*;
    #[test]
    fn trame_de_reference() {
        assert_eq!(trame(1046, false), 0x82C6)
    }
    #[test]
    fn bornes() {
        assert_eq!(valeur(0.0), 0);
        assert_eq!(valeur(f32::NAN), 0);
        assert_eq!(valeur(9.0), 2047);
        assert!(valeur(0.002) >= 48)
    }
}
