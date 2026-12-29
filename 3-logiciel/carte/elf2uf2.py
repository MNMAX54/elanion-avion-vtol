"""ELF -> UF2 pour le Raspberry Pi Pico 2 (RP2350, coeurs Arm). Usage : python3 elf2uf2.py entree.elf sortie.uf2"""
import struct, sys
d = open(sys.argv[1], 'rb').read(); assert d[:4] == b'\x7fELF' and d[4] == 1, 'ELF 32 bits attendu'
phoff, = struct.unpack_from('<I', d, 28); taille, nb = struct.unpack_from('<HH', d, 42); pages = {}
for i in range(nb):
    t, off, va, pa, fs, ms, fl, al = struct.unpack_from('<8I', d, phoff+i*taille)
    if t != 1 or fs == 0: continue
    assert 0x10000000 <= pa < 0x10400000, 'segment hors flash : %#x' % pa
    for k in range(fs): a = pa+k; pages.setdefault(a & ~255, bytearray(256))[a & 255] = d[off+k]
L = sorted(pages); f = open(sys.argv[2], 'wb')
for n, a in enumerate(L): f.write(struct.pack('<8I', 0x0A324655, 0x9E5D5157, 0x2000, a, 256, n, len(L), 0xE48BFF59)+bytes(pages[a])+bytes(476-256)+struct.pack('<I', 0x0AB16F30))
im = bytes(pages[L[0]])+b''.join(bytes(pages.get(L[0]+256*i, bytearray(256))) for i in range(1, 16)); sp, pc = struct.unpack_from('<II', im)
assert L[0] == 0x10000000 and 0x20000000 < sp <= 0x20082000 and 0x10000000 < pc < 0x10400000 and pc & 1, 'table des vecteurs invalide'
i = im.find(struct.pack('<I', 0xFFFFDED3)); assert 0 <= i < 4096, 'bloc de demarrage RP2350 absent'
print('%d pages, %.0f Ko, pile %#x, demarrage %#x, bloc RP2350 a +%d' % (len(L), len(L)/4, sp, pc, i))
