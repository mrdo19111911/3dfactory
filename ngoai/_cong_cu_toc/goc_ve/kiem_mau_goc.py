"""So mau_goc (mau toc mac dinh app lay tu anh) giua GLB goc va hai GLB thu. Dung: python -I kiem_mau_goc.py <thu muc glb> id..."""
import os, sys
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import glb_io, tu_tep as tt
GOC = 'D:/single-person-v4/xuong/ngoai/makehuman_toc/glb_khop_v2/'
for i in sys.argv[2:]:
    m = []
    for p in (GOC + i + '.glb', os.path.join(sys.argv[1], i + '_sac.glb'), os.path.join(sys.argv[1], i + '_mem.glb')):
        js, b = glb_io.doc(p)
        m.append(tt.anh_tu_tep(glb_io.doc_anh(js, b)[0])[2])
    r = [np.abs(x / m[0] - 1).max() * 100 for x in m[1:]]
    print(i, np.round(m[0], 4).tolist(), 'lech%% sac=%.2f mem=%.2f' % tuple(r))
