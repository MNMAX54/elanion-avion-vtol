"""Cherche les pièces qui se chevauchent dans l'avion monté (volets fermés)."""
import sys, assembler, numpy as np, itertools
O, _ = assembler.assemblage(); K = [k for k in O if not k.endswith('_G') and not k.startswith('G') and not k.endswith(('AVG', 'ARG'))]; B = {k: O[k]['m'].bounding_box() for k in K}; n = 0
for a, b in itertools.combinations(K, 2):
    p, q = B[a], B[b]
    if any(p[i] > q[i+3]-.02 or q[i] > p[i+3]-.02 for i in range(3)): continue
    v = (O[a]['m'] ^ O[b]['m']).volume(); n += 1
    if v > 2: print('%-20s %-20s %.0f mm3' % (a, b, v))
print(n, 'couples testes')
