"""Pack a painted model (the paint kit's JSON: {"faces": [{P, n, rgb, two, emit, gid, spec}]}) into the Studio's
painted model format, which `bf_picture::sprite::Mesh::from_painted` reads (the format is written out there).

Usage: python3 pack.py <painted.json> <out.bfpm>
"""
import json, struct, sys

MAGIC = b'BFPM\x01\0\0\0'


def f32(x):
    return struct.unpack('<f', struct.pack('<f', float(x)))[0]


def pack(faces):
    corners, normals, paints = {}, {}, {}
    cl, nl, pl, out = [], [], [], []

    def number(table, rows, key):
        if key not in table:
            table[key] = len(rows); rows.append(key)
        return table[key]

    for f in faces:
        if len(f['P']) < 3:
            continue
        rgb = tuple(max(0, min(255, int(c))) for c in f['rgb'])           # the renderer cuts each channel to a whole number
        flags = (1 if f['two'] else 0) | (2 if f['emit'] else 0) | (4 if f['gid'] == 1 else 0)
        paint = number(paints, pl, rgb + (flags, f32(f.get('spec', 0.0))))
        normal = number(normals, nl, tuple(f32(x) for x in f['n']))
        idx = [number(corners, cl, tuple(f32(x) for x in p)) for p in f['P']]
        assert len(idx) < 256 and paint < 65536
        out.append(struct.pack('<BHI', len(idx), paint, normal) + struct.pack(f'<{len(idx)}I', *idx))
    b = bytearray(MAGIC)
    b += struct.pack('<I', len(cl)) + b''.join(struct.pack('<3f', *c) for c in cl)
    b += struct.pack('<I', len(nl)) + b''.join(struct.pack('<3f', *n) for n in nl)
    b += struct.pack('<I', len(pl)) + b''.join(struct.pack('<4Bf', *p) for p in pl)
    b += struct.pack('<I', len(out)) + b''.join(out)
    return bytes(b), (len(cl), len(nl), len(pl), len(out))


if __name__ == '__main__':
    src, dst = sys.argv[1:3]
    data, counts = pack(json.load(open(src))['faces'])
    open(dst, 'wb').write(data)
    print(dst, 'corners %d normals %d paints %d faces %d' % counts, len(data), 'bytes')
