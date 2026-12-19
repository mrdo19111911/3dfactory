"""Hạ tầng sinh file đáp án (golden) cho bộ Rust đối chiếu — mục LOI-3.2. API ổn định cho mọi `sinh_<mien>.py`:
  ghi_vang(mien, ca, vao, ra, mo_ta, truc="gltf", goc=None) -> Path
  doc_vang(mien, ca, goc=None) -> (vao, ra, mo_ta, truc) ; thu_muc_goc() -> Path ; bam_tep(duong_dan) -> str
  doi_truc_diem(p) / doi_truc_huong(v) / doi_truc_ma_tran(M) / doi_truc_quat(q)  (Python → glTF); doi_truc_nguoc_diem(p)
  mo_ta_chuan(lenh, tep_nguon) -> dict.  Số/bool vô hướng trong vao/ra được lưu shape (1,).
Quaternion luôn (x, y, z, w) như `bo_xuong`. Tự thử (từ D:\\single-person-v4): `python xuong/vang_py/chung.py --tu_thu`.
"""
from __future__ import annotations

import datetime as _dt, hashlib, json, os, re, sys, tempfile  # noqa: E401  (chỉ thư viện chuẩn + numpy)
from pathlib import Path

import numpy as np

DINH_DANG, PHIEN_BAN, TRUC_HOP_LE = "xuong.vang", 1, ("gltf", "py")
_TEN_MIEN, _TEN_KHOA = re.compile(r"^[a-z0-9_]+$"), re.compile(r"^[A-Za-z0-9_]+(\.[A-Za-z0-9_]+)*$")
# Ma trận đổi trục Python (z lên, mặt −y) → glTF (y lên, mặt +z): (x, y, z) → (x, z, −y).
C = np.array([[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]])
C4 = np.block([[C, np.zeros((3, 1))], [np.zeros((1, 3)), np.ones((1, 1))]])


def thu_muc_goc() -> Path:
    """Thư mục gốc golden: biến môi trường XUONG_VANG, không thì <thư mục chứa vang_py>/../vang."""
    env = os.environ.get("XUONG_VANG")
    return Path(env) if env else Path(__file__).resolve().parent.parent / "vang"


def doi_truc_diem(p):
    """Điểm (...,3) hệ Python → glTF: (x, y, z) → (x, z, −y), tức p @ Cᵀ. Trả float64."""
    p = np.asarray(p, np.float64)
    return np.stack([p[..., 0], p[..., 2], -p[..., 1]], -1)


def doi_truc_huong(v):
    """Hướng/pháp tuyến (...,3): giống hệt điểm (C là phép xoay thuần, det = 1)."""
    return doi_truc_diem(v)


def doi_truc_nguoc_diem(p):
    """Ngược lại glTF → Python: (x, y, z) → (x, −z, y)."""
    p = np.asarray(p, np.float64)
    return np.stack([p[..., 0], -p[..., 2], p[..., 1]], -1)


def doi_truc_ma_tran(M):
    """Ma trận thế giới (...,4,4) của xương (vd `nghi`): C4 @ M. Hệ cục bộ của xương KHÔNG đổi (cột Y vẫn là
    hướng đầu→đuôi), nên `ChuyenDong.xoay` (hệ xương) giữ nguyên; `tinh_tien` chỉ đổi ở xương gốc."""
    return C4 @ np.asarray(M, np.float64)


def doi_truc_quat(q):
    """Quaternion THẾ GIỚI (...,4) thứ tự (x, y, z, w) → (x, z, −y, w); tương đương R' = C·R·Cᵀ."""
    q = np.asarray(q, np.float64)
    return np.stack([q[..., 0], q[..., 2], -q[..., 1], q[..., 3]], -1)


def bam_tep(duong_dan) -> str:
    """Băm file theo khối 1 MB → chuỗi "sha256=<hex> md5=<hex>"."""
    s, m = hashlib.sha256(), hashlib.md5()
    with open(duong_dan, "rb") as f:
        for khoi in iter(lambda: f.read(1 << 20), b""):
            s.update(khoi), m.update(khoi)
    return f"sha256={s.hexdigest()} md5={m.hexdigest()}"


def mo_ta_chuan(lenh: str, tep_nguon: list) -> dict:
    """Dựng `_mo_ta` chuẩn: {lenh, ngay, tep_nguon: [{duong_dan, kich_thuoc, bam}]}; người gọi thêm mục tuỳ ý."""
    ds = [dict(duong_dan=str(Path(t)).replace("\\", "/"), kich_thuoc=Path(t).stat().st_size, bam=bam_tep(t))
          for t in tep_nguon]
    return dict(lenh=lenh, ngay=_dt.datetime.now().isoformat(timespec="seconds"), tep_nguon=ds)


def _chuan_hoa(ten: str, v) -> np.ndarray:
    """Ép giá trị thành mảng C-order hợp lệ: chuỗi → <U, float32/64 giữ, nguyên → int32/int64, bool giữ.
    Từ chối object/bytes/complex/float16/big-endian/uint64 tràn (ValueError kèm tên khoá)."""
    if isinstance(v, str) or (isinstance(v, (list, tuple)) and v and all(isinstance(x, str) for x in v)):
        return np.array(v, dtype=np.str_)
    a = np.asarray(v)
    k, cd = a.dtype.kind, a.dtype.itemsize
    if a.dtype.byteorder == ">" or (k in "fc" and cd not in (4, 8)) or (k == "u" and cd == 8 and a.size
                                                                         and int(a.max()) > np.iinfo(np.int64).max):
        raise ValueError(f"{ten}: dtype {a.dtype} không được phép (big-endian / float16,128 / uint64 tràn int64)")
    if k in "bfU":
        out = a
    elif k == "i":
        out = a.astype(np.int64 if cd == 8 else np.int32)
    elif k == "u":
        out = a.astype(np.int32 if cd <= 2 else np.int64)
    else:
        raise ValueError(f"{ten}: dtype {a.dtype} không được phép (object/bytes/complex…)")
    return np.ascontiguousarray(out)


def ghi_vang(mien: str, ca: str, vao: dict, ra: dict, mo_ta: dict, truc: str = "gltf", goc=None) -> Path:
    """Ghi <goc>/<mien>/<ca>.npz bằng np.savez KHÔNG nén (ghi file tạm rồi đổi tên); trả đường dẫn.
    `goc` mặc định = thu_muc_goc(). Khoá: _dinh_dang, _phien_ban (int32), _truc, _mo_ta (JSON), vao.<tên>, ra.<tên>.
    `mo_ta` (vd từ mo_ta_chuan) có "lenh"/"ngay" thì giữ giá trị người gọi; thiếu mới tự điền (sys.argv, giờ hiện tại).
    Tên khoá: [A-Za-z0-9_] ngăn bằng dấu chấm. LƯU Ý: số/bool VÔ HƯỚNG trong vao/ra được lưu shape (1,) (không phải ());
    chuỗi vô hướng và các khoá `_*` giữ shape (). Hành vi này đã chốt (golden + KHOA.md dựa vào), không đổi."""
    if not (_TEN_MIEN.match(mien) and _TEN_MIEN.match(ca)) or truc not in TRUC_HOP_LE:
        raise ValueError(f"tên miền/ca lạ {mien!r}/{ca!r} (chỉ [a-z0-9_]) hoặc truc {truc!r} ∉ {TRUC_HOP_LE}")
    mt = {"lenh": " ".join(sys.argv), "ngay": _dt.datetime.now().isoformat(timespec="seconds"), **(mo_ta or {})}
    du = {"_dinh_dang": np.array(DINH_DANG), "_phien_ban": np.array(PHIEN_BAN, np.int32),
          "_truc": np.array(truc), "_mo_ta": np.array(json.dumps(mt, ensure_ascii=False, default=str))}
    for tien_to, nhom in (("vao", vao), ("ra", ra)):
        for ten, v in nhom.items():
            if not isinstance(ten, str) or not _TEN_KHOA.match(ten):
                raise ValueError(f"tên khoá lạ: {ten!r} (chỉ [A-Za-z0-9_] và dấu chấm ngăn đoạn)")
            du[f"{tien_to}.{ten}"] = _chuan_hoa(f"{tien_to}.{ten}", v)
    (thu_muc := Path(goc or thu_muc_goc()) / mien).mkdir(parents=True, exist_ok=True)
    dich, tam = thu_muc / f"{ca}.npz", thu_muc / f"{ca}.npz.dang_ghi"
    with open(tam, "wb") as f:
        np.savez(f, **du)
    os.replace(tam, dich)
    return dich


def doc_vang(mien: str, ca: str, goc=None):
    """Đọc golden → (vao: dict, ra: dict, mo_ta: dict, truc: str). Sai định dạng/phiên bản → ValueError."""
    tep = Path(goc or thu_muc_goc()) / mien / f"{ca}.npz"
    with np.load(tep, allow_pickle=False) as z:
        if str(z["_dinh_dang"]) != DINH_DANG or int(z["_phien_ban"]) != PHIEN_BAN:
            raise ValueError(f"{tep}: không phải {DINH_DANG} v{PHIEN_BAN}")
        vao, ra = ({k[len(t) + 1:]: z[k] for k in z.files if k.startswith(t + ".")} for t in ("vao", "ra"))
        return vao, ra, json.loads(str(z["_mo_ta"])), str(z["_truc"])


def _q_thanh_R(q):
    """Quaternion (x,y,z,w) → ma trận xoay 3×3; viết riêng để tự thử độc lập với bo_xuong."""
    x, y, z, w = q
    return np.array([[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
                     [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
                     [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]])


def _thu_tep(loi: list, rng) -> None:
    """Ghi/đọc một file thử trong thư mục tạm hệ thống (tự xoá), so tuyệt đối khoá/dtype/shape."""
    vao = dict(diem=rng.random((5, 3)), f32=rng.random(4).astype(np.float32), i8=np.arange(3, dtype=np.int8),
               i64=np.arange(4, dtype=np.int64), u16=np.arange(2, dtype=np.uint16), co=np.array([True, False]),
               ten="hông", ds_ten=["a", "bé", "ccc"], fort=np.asfortranarray(rng.random((3, 4))), so=2.5)
    ra = {"khung.nghi": np.tile(np.eye(4), (2, 1, 1)), "rong": np.zeros((0, 3))}
    mong = dict(i8=np.int32, u16=np.int32, i64=np.int64, so=np.float64, f32=np.float32, co=np.bool_)
    with tempfile.TemporaryDirectory(prefix="vang_tu_thu_") as goc:
        p = ghi_vang("thu", "ca_1", vao, ra, dict(ghi_chu="tự thử"), truc="py", goc=goc)
        v2, r2, mt, truc = doc_vang("thu", "ca_1", goc=goc)
        with np.load(p, allow_pickle=False) as z:
            if any(i.compress_type != 0 for i in z.zip.infolist()) or not z["vao.fort"].flags.c_contiguous:
                loi.append("file bị nén hoặc mảng Fortran không được ép C-order")
            if [z[k].shape for k in ("vao.so", "_phien_ban", "vao.ten")] != [(1,), (), ()]:
                loi.append("shape vô hướng sai: số vô hướng phải (1,), _phien_ban và chuỗi phải ()")
        for goc_d, doc_d in ((vao, v2), (ra, r2)):
            for k, v in goc_d.items():
                a, b = _chuan_hoa(k, v), doc_d.get(k)
                if b is None or a.dtype != b.dtype or a.shape != b.shape or not np.array_equal(a, b):
                    loi.append(f"khoá {k}: lệch sau khứ hồi")
                elif k in mong and b.dtype != mong[k]:
                    loi.append(f"khoá {k}: dtype {b.dtype}, mong {np.dtype(mong[k])}")
        mc = mo_ta_chuan("lenh thu", [__file__])
        mt2 = doc_vang("thu", "ca_2", goc=goc)[2] if ghi_vang("thu", "ca_2", {}, {}, mc, goc=goc) else {}
        if truc != "py" or mt.get("ghi_chu") != "tự thử" or "ngay" not in mt or v2["ds_ten"].dtype.kind != "U" or mt2 != mc:
            loi.append("sai _truc/_mo_ta/kiểu chuỗi hoặc mo_ta_chuan không giữ nguyên")
        for xau, ten in ((dict(x=np.array([1], ">f8")), "big-endian"), (dict(x=np.array([None])), "object"),
                         ({"x-y": 1}, "tên khoá lạ"), (dict(x=np.zeros(2, np.float16)), "float16")):
            try:
                ghi_vang("thu", "xau", xau, {}, {}, goc=goc)
                loi.append(f"không từ chối {ten}")
            except ValueError:
                pass


def _thu_truc(loi: list, rng) -> None:
    """Kiểm đổi trục: 3 trục mẫu, det C = 1, khứ hồi, quaternion ≡ C·R·Cᵀ, ma trận ≡ C4·M (ngưỡng 1e-12)."""
    for a, b in (((0, -1, 0), (0, 0, 1)), ((0, 0, 1), (0, 1, 0)), ((1, 0, 0), (1, 0, 0))):
        if not np.array_equal(doi_truc_diem(a), np.array(b, float)):
            loi.append(f"đổi trục {a} → {doi_truc_diem(a)}, mong {b}")
    if abs(np.linalg.det(C) - 1) > 1e-15 or np.abs(C @ C.T - np.eye(3)).max() > 0:
        loi.append("C không phải phép xoay (det ≠ 1)")
    P = rng.normal(size=(100, 3))
    if max(np.abs(doi_truc_nguoc_diem(doi_truc_diem(P)) - P).max(), np.abs(doi_truc_diem(P) - P @ C.T).max()) > 1e-12:
        loi.append("khứ hồi / khớp C của đổi trục điểm sai")
    q = rng.normal(size=(100, 4))
    q /= np.linalg.norm(q, axis=1, keepdims=True)
    lech = max(np.abs(_q_thanh_R(b) - C @ _q_thanh_R(a) @ C.T).max() for a, b in zip(q, doi_truc_quat(q)))
    if lech > 1e-12:
        loi.append(f"đổi trục quaternion ≠ C·R·Cᵀ (lệch {lech:.3g})")
    M = np.tile(np.eye(4), (100, 1, 1))
    M[:, :3, :3], M[:, :3, 3] = [_q_thanh_R(x) for x in q], P
    M2 = doi_truc_ma_tran(M)
    if max(np.abs(M2[:, :3, 3] - doi_truc_diem(P)).max(), np.abs(M2[:, :3, :3] - C @ M[:, :3, :3]).max()) > 1e-12:
        loi.append("đổi trục ma trận ≠ C4·M")


if __name__ == "__main__":
    if "--tu_thu" not in sys.argv:
        sys.exit(print(__doc__))
    ds_loi, _rng = [], np.random.default_rng(7)
    _thu_tep(ds_loi, _rng), _thu_truc(ds_loi, _rng), [print("LỖI:", d) for d in ds_loi]
    print("OK" if not ds_loi else f"HỎNG ({len(ds_loi)} lỗi)")
    sys.exit(1 if ds_loi else 0)
