//! Généré par conception/vers_rust.py — ne pas modifier à la main.
pub const MASSE: f32 = 2.295;
pub const I_ROULIS: f32 = 0.0577571;
pub const I_TANGAGE: f32 = 0.053954;
pub const I_LACET: f32 = 0.110304;
pub const SURFACE: f32 = 0.4367;
pub const ENVERGURE: f32 = 1.24;
pub const CORDE: f32 = 0.4128;
pub const CL0: f32 = -0.0421;
pub const CL_ALPHA: f32 = 3.3617;
pub const CM0: f32 = 0.018;
pub const CM_ALPHA: f32 = -0.1571;
pub const CL_ELEV: f32 = 0.6151;
pub const CM_ELEV: f32 = -0.2551;
pub const CL_AIL: f32 = -0.1709;
pub const CN_AIL: f32 = -0.0048;
pub const CL_P: f32 = -0.2753;
pub const CM_Q: f32 = -0.9377;
pub const CL_Q: f32 = 3.4665;
pub const CN_P: f32 = -0.0476;
pub const CL_R: f32 = 0.0208;
pub const K_INDUIT: f32 = 0.0841;
pub const CN_BETA: f32 = 0.0314719;
pub const CN_R: f32 = -0.0155735;
pub const CL_BETA: f32 = -0.07;
pub const CY_BETA: f32 = -0.28;
/// Hélices de sustentation : (x avant, y droite) en m depuis le centre de gravité. Ordre : AV droite, AR gauche, AV gauche, AR droite.
pub const VENTS: [(f32, f32); 4] = [(0.081, 0.125), (-0.079, -0.125), (0.081, -0.125), (-0.079, 0.125)];
/// Hauteur de l'axe de l'hélice propulsive au-dessus du centre de gravité (m).
pub const H_PROP: f32 = 0.020996;
/// Pieds, train sorti (x avant, y droite, z bas) en m.
pub const PIEDS: [[f32; 3]; 3] = [[0.1583, 0.003, 0.1289], [-0.217, 0.207, 0.1289], [-0.217, -0.207, 0.1289]];
