"""Golden khung người giả (`_dong_gia.khung_nguoi_gia`) và đi bộ TỪNG BƯỚC (hàm con của `_dong_di`).

    ca_khung(rng) -> khung_gia.npz: 5 khung giả ở hệ glTF (+ nghi Python), đủ để Rust dựng lại đúng
    ca_di_buoc(rng) -> di_bo_tung_buoc_chot_sau.npz: trạng thái ChuyenDong sau mỗi hàm con của di_bo (P1, tai_cho)
"""
from __future__ import annotations

import numpy as np

import _sinh_dong_chung as c
import chung
from bo_xuong import _dong_di as DI
from bo_xuong import dong_tac
from bo_xuong.kieu import chuyen_dong_nghi

D = chung.doi_truc_diem


def ca_khung(rng):
    vao, ra, bao = {}, {}, []
    vao["ten_ca"] = list(c.KHUNG)
    for ten in c.KHUNG:
        k = c.tao_khung(ten)
        kh = c.vao_khung(k, ten, ten)
        vao.update({key: v for key, v in kh.items() if key.split(".", 1)[1] in ("ten_ca", "hat_giong", "co_ngon", "bo")})
        ra.update({key: v for key, v in kh.items() if key not in vao})
        ra[ten + ".so_xuong"] = np.int32(k.so_xuong)
        ra[ten + ".lop"] = list(k.lop)
        # đối xứng trái/phải (khung giả đối xứng qua x = 0 về vị trí đầu/đuôi)
        dau, duoi = k.dau(), k.duoi()
        ds = [(k.vi_tri(k.ten_vrm[v]), k.vi_tri(k.ten_vrm["right" + v[4:]])) for v in k.ten_vrm if v.startswith("left")]
        lech = max(np.abs(dau[i] * [-1, 1, 1] - dau[j]).max() + np.abs(duoi[i] * [-1, 1, 1] - duoi[j]).max()
                   for i, j in ds)
        bao.append(f"  {ten}: {k.so_xuong} xương, lệch đối xứng {lech:.3g}")
        c.lech(f"{ten} đối xứng", lech, 0.0, nguong=1e-12)
        k2 = c.tao_khung(ten)
        c.lech(f"{ten} tất định", k.nghi, k2.nghi, nguong=0.0)
    ghi = ("khung_nguoi_gia(hat_giong, co_ngon, bo): roll lấy từ numpy default_rng(hat_giong).normal (Rust KHÔNG tái "
           "tạo được → nạp nghi từ đây khi cần so cục bộ). Bỏ xương: con nối lên tổ tiên gần nhất còn lại.")
    return vao, ra, dict(tam=False, ghi_chu=ghi), bao


def _chup(k, cd, ten, ra, bao):
    ra.update(c.ra_cd(k, cd, ten, bao))


def ca_di_buoc(rng):
    k, ts = c.tao_khung("h0_ngon"), dict(toc_do=1.2, sai_buoc=0.65, fps=30)
    vao, ra, bao = c.vao_khung(k, "khung", "h0_ngon"), {}, []
    F = max(8, 2 * int(round(2.0 * ts["sai_buoc"] / ts["toc_do"] * ts["fps"] / 2.0)))
    t = np.arange(F) / F
    cd = chuyen_dong_nghi(k, F, ts["fps"], "di_bo")
    xoay, nghieng = DI._hong(k, cd, t + DI.PHA_THAN, min(ts["sai_buoc"] / 0.65, 1.5))
    _chup(k, cd, "b1_hong", ra, bao)
    DI._than(k, cd, xoay, nghieng)
    _chup(k, cd, "b2_than", ra, bao)
    dich = {ben: DI._dich_chan(k, ben, t, ts["sai_buoc"]) for ben in ("left", "right")}
    ha = DI._ha_hong(k, cd, dich)
    _chup(k, cd, "b3_ha_hong", ra, bao)
    for ben, (co, Db, Dn) in dich.items():
        DI.dat_chan(k, cd, ben, co, Db, Dn)
        ra.update({f"dich.{ben}.co_chan": D(co), f"dich.{ben}.D_ban": c.D_gltf(Db), f"dich.{ben}.D_ngon": c.D_gltf(Dn)})
    _chup(k, cd, "b4_chan", ra, bao)
    DI._tay(k, cd, t + DI.PHA_THAN)
    _chup(k, cd, "b5_tay", ra, bao)
    goc = dong_tac.di_bo(c.tao_khung("h0_ngon"), tai_cho=True, **ts)
    c.lech("từng bước = di_bo", cd.xoay, goc.xoay, bao, nguong=0.0)
    c.lech("từng bước = di_bo (tịnh tiến)", cd.tinh_tien, goc.tinh_tien, bao, nguong=0.0)
    for b in ("b1_hong", "b2_than", "b3_ha_hong", "b4_chan", "b5_tay"):
        c.kiem_fk(vao, "khung", ra, b, bao)
    vao.update({"tham_so_json": '{"toc_do": 1.2, "sai_buoc": 0.65, "fps": 30, "tai_cho": true}', "t": t,
                "PHA_THAN": np.float64(DI.PHA_THAN)})
    ra.update({"hong.xoay": xoay, "hong.nghieng": nghieng, "ha_hong": np.float64(ha), "so_khung": np.int32(F)})
    ghi = ("di_bo P1 tai_cho trên h0_ngon tách theo hàm con của _dong_di: b1 _hong → b2 _than → _dich_chan (dich.*) → "
           "b3 _ha_hong → b4 dat_chan hai bên → b5 _tay (= clip di_bo_p1_tai_cho_chot_sau). Mỗi bN: trạng thái "
           "ChuyenDong tích luỹ SAU bước đó. hong.xoay/nghieng (rad, theo khung) là giá trị _hong trả về.")
    return vao, ra, dict(tam=True, ghi_chu=ghi), bao
