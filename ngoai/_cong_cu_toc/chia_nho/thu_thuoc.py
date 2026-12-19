import os, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np, thuoc as th
R = os.path.normpath(os.path.join(th.D, '..', '..', '..', '_log', 'dot_1812i', 'day_mat'))
t0 = time.time(); ch = th.Chung(); print('chung', time.time() - t0)
for id_ in sys.argv[1:]:
    t0 = time.time(); k = th.Kieu(id_, ch); print('nap', time.time() - t0)
    for ten in ('xuat5', 'xuat7'):
        V = np.fromfile(os.path.join(R, ten, id_ + '.s3.f32'), '<f4').reshape(-1, 3).astype(np.float64)
        T = k.T0; cha = np.arange(len(T)); doi = (np.linalg.norm(V - k.V0, axis=1)[T] > 0).any(1)
        t0 = time.time()
        print(id_, ten, 'K2 %.2f' % k.k2(V, T, k.uv0), k.dao(V, T, k.uv0, cha, doi), '%.1fs' % (time.time() - t0))
    print('V0 K2 %.2f' % k.k2(k.V0, k.T0, k.uv0))
