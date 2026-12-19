"""Doc du lieu xuat boi crates/xuong-app/tests/toc_goc_lo.rs (_log/dot_1812i/goc_lo)."""
import os
import numpy as np

THU_MUC = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..', '..', '_log', 'dot_1812i', os.environ.get('DAY_MAT_XUAT', 'day_mat/xuat')))
GIAI_DOAN = {0: 'g', 1: 's1', 2: 's2', 3: 's3'}


def _p(ten):
    return os.path.join(THU_MUC, ten)


def meta(ten):
    d = {}
    for dong in open(_p(ten), encoding='utf-8'):
        k, v = dong.rstrip('\n').split('\t', 1)
        d[k] = v
    return d


def chung():
    m = meta('chung.meta.txt')
    f = lambda k: np.array([float(x) for x in m[k].split()])
    return {'dy': float(m['dy']), 'O': f('O'), 'lo': f('hop_lo'), 'hi': f('hop_hi'), 'mat_y': float(m['mat_y']), 'mat_z': float(m['mat_z'])}


def v3(ten):
    return np.fromfile(_p(ten), dtype='<f4').reshape(-1, 3).astype(np.float64)


def tam(ten):
    return np.fromfile(_p(ten), dtype='<u4').reshape(-1, 3).astype(np.int64)


def da(gd):
    """Da cua giai doan: 0 = dau mau A (sau ma tran), 1..3 = than B."""
    k = 'daA' if gd == 0 else 'daB'
    return v3(k + '.v.f32'), tam(k + '.t.u32')


def toc(id_, gd_hay_ten):
    ten = GIAI_DOAN.get(gd_hay_ten, gd_hay_ten)
    return v3('%s.%s.f32' % (id_, ten))


def toc_chung(id_):
    """(tam giac, uv (n,2), alpha (h,w) float 0..1 hoac None, meta)."""
    m = meta(id_ + '.meta.txt')
    t = tam(id_ + '.t.u32')
    uv = np.fromfile(_p(id_ + '.uv.f32'), dtype='<f4').reshape(-1, 2).astype(np.float64)
    w, h = int(m['anh_w']), int(m['anh_h'])
    a = None
    if w > 0:
        a = np.fromfile(_p(id_ + '.a.u8'), dtype=np.uint8).reshape(h, w).astype(np.float32) / 255.0
    return t, uv, a, m


def xt(id_):
    return np.fromfile(_p(id_ + '.xt.f32'), dtype='<f4').reshape(-1, 4).astype(np.float64)


def lam_sac(a):
    """G-6 (crates/xuong-app/src/lam_sac.rs): a' = clamp((a - 0.35)*8 + 0.5, 0, 1)."""
    return np.clip((a - 0.35) * 8.0 + 0.5, 0.0, 1.0)


def ds_tat_ca():
    return [x.strip() for x in open(_p('ds_tat_ca.txt'), encoding='utf-8') if x.strip()]
