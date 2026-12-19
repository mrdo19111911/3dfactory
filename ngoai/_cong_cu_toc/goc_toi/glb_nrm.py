"""Doc POSITION / NORMAL / TEXCOORD_0 / indices tu GLB (cac primitive noi theo thu tu)."""
import numpy as np
import co_so as cs
from co_so import glb_io

def doc(id_):
    import os
    js, b = glb_io.doc(os.path.join(cs.GOC, id_ + '.glb'))
    P, N, U = [], [], []
    def acc(i):
        a = js['accessors'][i]; v = js['bufferViews'][a['bufferView']]
        o = v.get('byteOffset', 0) + a.get('byteOffset', 0)
        nc = {'SCALAR': 1, 'VEC2': 2, 'VEC3': 3}[a['type']]
        dt = {5126: '<f4', 5125: '<u4', 5123: '<u2', 5121: 'u1'}[a['componentType']]
        isz = np.dtype(dt).itemsize
        st = v.get('byteStride', nc * isz)
        cnt = a['count']
        if st == nc * isz:
            return np.frombuffer(b, dt, cnt * nc, o).reshape(cnt, nc).copy()
        return np.stack([np.frombuffer(b, dt, nc, o + k * st) for k in range(cnt)])
    base = 0
    for m in js['meshes']:
        for p in m['primitives']:
            at = p['attributes']
            P.append(acc(at['POSITION']).astype(np.float64))
            N.append(acc(at['NORMAL']).astype(np.float64) if 'NORMAL' in at else np.zeros_like(P[-1]))
            U.append(acc(at['TEXCOORD_0']).astype(np.float64))
    return np.concatenate(P), np.concatenate(N), np.concatenate(U)
