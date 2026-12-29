//! Tous les réglages de l'avion au même endroit.
use crate::maths::V3;
#[derive(Clone, Copy)]
pub struct Reglages {
    /// Poussée maxi d'UNE hélice de sustentation, volets ouverts, à la tension de référence (N). À mesurer au peson !
    pub poussee_vent: f32,
    pub tension_ref: f32,
    /// Couple de réaction / poussée (m) des hélices de 5 pouces.
    pub k_couple: f32,
    pub ralenti: f32,
    // --- stationnaire ---
    pub incl_max: f32,
    pub lacet_max: f32,
    pub montee_max: f32,
    pub descente_max: f32,
    /// Tenue de position : rappel (1/s), vitesse (1/s), mémoire du vent (1/s²), vitesse maxi (m/s).
    pub kp_pos: f32,
    pub kp_vh: f32,
    pub ki_vh: f32,
    pub vh_max: f32,
    /// Inclinaison maxi pour tenir contre le vent (rad).
    pub incl_vent: f32,
    /// Poussée au point fixe de l'hélice arrière (N).
    pub poussee_prop: f32,
    // --- vol d'avion ---
    pub v_decroche: f32,
    pub v_transition: f32,
    pub v_secours: f32,
    pub v_mini: f32,
    pub v_maxi: f32,
    pub tangage_transition: f32,
    pub gite_max: f32,
    pub vz_croisiere: f32,
    /// Hauteur (m) sous laquelle il refuse de descendre en vol d'avion : pour se poser, on repasse en drone.
    pub h_mini_avion: f32,
    pub elevon_max: f32,
    pub duree_transition_max: f32,
    // --- voltige : vitesses de rotation (rad/s) à fond de manche, facteur de charge maxi (g)
    pub acro_roulis: f32,
    pub acro_tangage: f32,
    pub n_max: f32,
    // --- mode économique : vitesse visée en ligne droite par air calme (m/s), marge par m/s d'agitation, inclinaison et montée maxi
    pub v_eco: f32,
    pub k_rafale: f32,
    pub gite_eco: f32,
    pub montee_eco: f32,
    // --- pilotage manuel en drone : vitesse de rotation (rad/s) à fond de manche ; en avion, ce sont celles de la voltige
    pub fpv_taux: f32,
    /// Rappel vers l'inclinaison demandée (1/s), plus ferme qu'en assisté.
    pub kp_fpv: V3,
    // --- train rentrant : durée du mouvement (s)
    pub t_train: f32,
    // --- retour automatique : hauteurs (m) en stationnaire et en avion, distance (m) au-delà de laquelle il rentre en avion
    pub h_retour: f32,
    pub h_retour_avion: f32,
    pub d_avion: f32,
    /// Temps d'ouverture complète des volets (s).
    pub t_volets: f32,
    // --- boucles (1/s) ---
    pub kp_angle: V3,
    pub kp_taux: V3,
    pub ki_taux: V3,
    pub kd_taux: V3,
    pub kp_taux_av: V3,
    pub ki_taux_av: V3,
    pub kp_alt: f32,
    pub kp_vz: f32,
    pub ki_vz: f32,
    // --- alarmes ---
    /// Tensions À VIDE (estimées) : il faut rentrer, puis il rentre tout seul.
    pub v_alerte: f32,
    pub v_critique: f32,
    /// Résistance de la batterie et des fils (ohm), capacité (mAh), correction du courant estimé.
    pub r_pack: f32,
    pub capacite: f32,
    pub conso: f32,
    /// Déclinaison magnétique (rad) : +2° en France.
    pub declinaison: f32,
    pub perte_radio: f32,
}
impl Reglages {
    pub const DEFAUT: Reglages = Reglages {
        poussee_vent: 11.5,
        tension_ref: 15.6,
        k_couple: 0.014,
        ralenti: 0.07,
        incl_max: 0.35,
        lacet_max: 1.2,
        montee_max: 2.0,
        descente_max: 1.2,
        kp_pos: 0.95,
        kp_vh: 2.3,
        ki_vh: 0.9,
        vh_max: 5.0,
        incl_vent: 0.36,
        poussee_prop: 16.5,
        v_decroche: 10.0,
        v_transition: 12.4,
        v_secours: 10.5,
        v_mini: 14.0,
        v_maxi: 24.0,
        tangage_transition: 0.17,
        gite_max: 0.70,
        vz_croisiere: 3.0,
        h_mini_avion: 8.0,
        elevon_max: 0.44,
        duree_transition_max: 18.0,
        acro_roulis: 4.4,
        acro_tangage: 2.4,
        n_max: 4.2,
        v_eco: 12.4,
        k_rafale: 2.0,
        gite_eco: 0.45,
        montee_eco: 1.2,
        fpv_taux: 3.0,
        kp_fpv: V3 { x: 7.0, y: 7.0, z: 1.6 },
        t_train: 1.3,
        h_retour: 12.0,
        h_retour_avion: 35.0,
        d_avion: 90.0,
        t_volets: 0.45,
        kp_angle: V3 { x: 4.5, y: 4.5, z: 1.6 },
        kp_taux: V3 { x: 13.0, y: 13.0, z: 4.0 },
        ki_taux: V3 { x: 12.0, y: 12.0, z: 2.0 },
        kd_taux: V3 { x: 0.28, y: 0.28, z: 0.0 },
        kp_taux_av: V3 { x: 11.0, y: 14.0, z: 0.0 },
        ki_taux_av: V3 { x: 8.0, y: 16.0, z: 0.0 },
        kp_alt: 1.1,
        kp_vz: 3.2,
        ki_vz: 1.4,
        v_alerte: 14.2,
        v_critique: 13.85,
        r_pack: 0.027,
        capacite: 8000.0,
        conso: 1.0,
        declinaison: 0.035,
        perte_radio: 0.5,
    };
}
// Quatre fois 5 N ne soulèvent pas l'avion : une valeur plus petite est restée en kilos. Le programme refuse alors de compiler.
const _: () = assert!(Reglages::DEFAUT.poussee_vent > 5.0, "poussee_vent est en newtons : multiplie les kilos du peson par 9,81");
