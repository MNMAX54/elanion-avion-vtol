"""ÉLANION — forme de l'avion : la seule source des cotes, partagée par le calcul
aérodynamique, la CAO, les rendus et la simulation.
Repère : x vers l'arrière (nez = -80), y vers l'aile droite, z vers le haut. En mm."""
import numpy as np

# --- Voilure -------------------------------------------------------------
DEMI_ENV = 620.0
Y_ST = np.array([0.0, 125.0, 350.0, 620.0])          # stations de référence
X_BF = np.array([570.0, 568.0, 575.0, 620.0])        # bord de fuite
EP = np.array([0.126, 0.142, 0.115, 0.100])          # épaisseur relative
VRILLAGE = np.array([0.0, 0.0, -1.2, -3.0])          # degrés, négatif = nez bas
FLECHE = 0.84                                         # tan(40°)
NEZ = 30.0                                            # arrondi du bord d'attaque au centre
L_NEZ, W_NEZ = 80.0, 66.0                             # avancée du nez (place la batterie loin devant)
CAMBRURE, REFLEXE = 0.022, 1.28                       # profil autostable (réflexe)
E_BF = 1.0                                            # épaisseur mini du bord de fuite

def x_ba(y):
    y = np.abs(y); return FLECHE*(np.sqrt(y*y+NEZ*NEZ)-NEZ)-L_NEZ*np.exp(-(y/W_NEZ)**2.6)
def x_bf(y): return np.interp(np.abs(y), Y_ST, X_BF)
def corde(y): return x_bf(y)-x_ba(y)
def ep_rel(y): return np.interp(np.abs(y), Y_ST, EP)
def vrillage(y): return np.interp(np.abs(y), Y_ST, VRILLAGE)

def ligne_moy(s):  return 4*CAMBRURE*s*(1-s)*(1-REFLEXE*s)
def pente_moy(s):  return 4*CAMBRURE*(1-2*s*(1+REFLEXE)+3*REFLEXE*s*s)
def demi_ep(s):
    s = np.clip(s, 0, 1)
    return 5*(0.2969*np.sqrt(s)-0.1260*s-0.3516*s**2+0.2843*s**3-0.1036*s**4)

def z_surface(x, y):
    """(z_bas, z_haut) de la voilure en un point du plan ; NaN hors de l'aile."""
    x, y = np.broadcast_arrays(np.asarray(x, float), np.asarray(y, float))
    c = corde(y); s = (x-x_ba(y))/c
    ok = (s >= 0) & (s <= 1); s = np.clip(s, 0, 1)
    zc = ligne_moy(s)*c - np.tan(np.radians(vrillage(y)))*(s-0.25)*c
    h = np.maximum(demi_ep(s)*ep_rel(y)*c, E_BF/2*np.clip(s*4, 0, 1))
    return np.where(ok, zc-h, np.nan), np.where(ok, zc+h, np.nan)

# --- Hélices de sustentation (5 pouces = 127 mm) ---------------------------
Y_VENT = 125.0
X_AV, X_AR = 196.0, 356.0
R_HELICE = 63.5
R_VEINE = 66.0           # intérieur du conduit : 2,5 mm de jeu
R_BAGUE = 67.2           # extérieur de la bague de cassette
R_TROU = 67.6            # trou dans l'aile
VENTS = [(X_AV, Y_VENT), (X_AR, -Y_VENT), (X_AR, Y_VENT), (X_AV, -Y_VENT)]

# --- Longerons carbone -----------------------------------------------------
X_LONG1, D_LONG1 = 276.0, 10.0   # tube 10 x 8, entre les hélices
X_LONG2, D_LONG2 = 455.0, 6.0    # tube 6 x 4, derrière

# --- Hélice propulsive -----------------------------------------------------
X_PROP, Z_PROP, R_PROP = 606.0, 26.0, 101.6     # 8 pouces
X_CLOISON = 572.0                               # face d'appui du moteur propulsif
# --- Élevons ---------------------------------------------------------------
Y_ELEV = (352.0, 600.0); C_ELEV = 0.26

# --- Centrage ----------------------------------------------------------------
X_CG, MASSE = 277.0, 2.30       # mm, kg (objectif ; bilan détaillé dans masses.py)

# --- Dos (verrière + arête) : hauteur ajoutée au-dessus de l'aile au centre ---
_XD = np.array([-80, -40, 20, 90, 250, 340, 410, 470, 562, 650.])
_HD = np.array([0, 0, 10, 15, 18, 21, 23, 20, 0, 0.])
_WD = np.array([20, 24, 36, 40, 40, 40, 40, 38, 34, 34.])
def _lisse(x, X, Y):
    """Interpolation cubique monotone (Fritsch-Carlson) : pas de bosse parasite."""
    h = np.diff(X); d = np.diff(Y)/h; m = np.zeros(len(X)); g = d[:-1]*d[1:] > 0
    m[1:-1][g] = 2*d[:-1][g]*d[1:][g]/(d[:-1][g]+d[1:][g])
    x = np.clip(x, X[0], X[-1]); i = np.clip(np.searchsorted(X, x)-1, 0, len(h)-1); t = (x-X[i])/h[i]
    return ((2*t**3-3*t**2+1)*Y[i]+(t**3-2*t**2+t)*h[i]*m[i]+(-2*t**3+3*t**2)*Y[i+1]+(t**3-t**2)*h[i]*m[i+1])
def dos(x, y):
    w = _lisse(np.asarray(x, float), _XD, _WD); u = np.clip(np.abs(y)/w, 0, 1)
    return _lisse(np.asarray(x, float), _XD, _HD)*np.cos(np.pi/2*u)**1.6
def z_peau(x, y):
    b, h = z_surface(x, y); return b, h+dos(x, y)
Z_DOS = lambda x: float(z_peau(x, 0.0)[1])
