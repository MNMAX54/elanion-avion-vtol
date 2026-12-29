//! ÉLANION — cœur du contrôleur de vol.
//!
//! Ce module ne connaît ni la carte ni le simulateur : on lui donne des mesures, il rend des commandes.
//! Le même code tourne donc dans l'avion, dans les essais simulés et dans la page web.
//!
//! Repères : avion = x vers l'avant, y vers l'aile droite, z vers le bas. Unités SI, angles en radians.
#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]
#![allow(clippy::needless_range_loop)]
pub mod attitude;
pub mod batterie;
pub mod boussole;
pub mod capteurs;
pub mod crsf;
pub mod dshot;
pub mod flux;
pub mod geometrie;
pub mod gps;
pub mod maths;
pub mod melangeur;
pub mod position;
pub mod reglages;
pub mod vertical;
pub mod vol;
pub use maths::{Quat, V3};
pub use vol::{Alerte, Entrees, Etat, Figure, Manches, Mode, Pieds, Sorties, Vol};
