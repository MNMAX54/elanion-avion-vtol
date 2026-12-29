//! Simulateur 6 degrés de liberté de l'ÉLANION. Il fait voler le VRAI programme de vol (crate `elanion-noyau`).
pub mod mission;
pub mod physique;
pub mod web;
pub use physique::{Defauts, Monde, Parametres};
