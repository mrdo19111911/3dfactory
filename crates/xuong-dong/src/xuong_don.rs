//! Nhịp vai – xương đòn: khi cánh tay giơ cao, xương đòn (Shoulder) NÂNG một phần góc nâng (tỉ lệ tăng mượt từ 0 ở
//! `NGUONG_VAI` tới `PHAN_DON` sau dải `MEM_VAI`, trần `DON_TOI_DA`) và XOAY RA SAU quanh trục dọc của nó khi tay đã
//! quá `NGUONG_LAN` (tỉ lệ `PHAN_LAN`, trần `LAN_TOI_DA`). Cánh tay bù lại để HƯỚNG cuối đúng như yêu cầu.
//! Port `goc_don`, `goc_lan`, `dat_canh_tay` của `bo_xuong/_dong_khop.py` (md5 b0c0f3ec6c7283996b29c52ffb33b37a);
//! phần này KHÔNG dùng trục bản lề (`truc_ban_le`, `quay_toi_goc`).

use crate::huong::{huong, q_truc, truc_gap, LEN, TRUOC};
use crate::kieu::{Ben, BoKhung, ChuyenDong, LoiDong, TenVrm, Q, V3};
use crate::tra_xuong::theo_ben;
use crate::xoay_tg::{q_the_gioi_thuan, KhungD};
use std::f64::consts::PI;

/// Tỉ lệ góc nâng vượt ngưỡng giao cho xương đòn (Python 0,15: 0,4 làm nách giãn gấp 5 lần).
pub const PHAN_DON: f64 = 0.15;
/// Cánh tay nâng quá 45° (từ buông thẳng) mới kéo xương đòn; dốc mượt 30°.
pub const NGUONG_VAI: f64 = 45.0 * PI / 180.0;
pub const MEM_VAI: f64 = 30.0 * PI / 180.0;
/// Trần nâng giải phẫu của xương đòn (35°).
pub const DON_TOI_DA: f64 = 35.0 * PI / 180.0;
/// Xoay ra sau: chỉ khi tay quá 120°, tỉ lệ 0,17, trần 40°.
pub const NGUONG_LAN: f64 = 120.0 * PI / 180.0;
pub const PHAN_LAN: f64 = 0.17;
pub const LAN_TOI_DA: f64 = 40.0 * PI / 180.0;

/// Dốc mượt C¹: 0 khi x ≤ 0, x²/(2·MEM) khi x < MEM, x − MEM/2 sau đó.
fn mem(x: f64) -> f64 {
    let x = x.max(0.0);
    if x < MEM_VAI {
        x * x / (2.0 * MEM_VAI)
    } else {
        x - MEM_VAI / 2.0
    }
}

fn phan(goc: f64, goc_nghi: f64, nguong: f64, ti_le: f64, tran: f64) -> f64 {
    (ti_le * (mem(goc - nguong) - mem(goc_nghi - nguong))).min(tran)
}

/// Góc NÂNG xương đòn (rad) khi cánh tay nâng `goc_nang` (rad, từ buông thẳng), so với lúc nghỉ.
pub fn goc_don(goc_nang: f64, goc_nang_nghi: f64) -> f64 {
    phan(goc_nang, goc_nang_nghi, NGUONG_VAI, PHAN_DON, DON_TOI_DA)
}

/// Góc xương đòn XOAY RA SAU quanh trục dọc của nó (mặt trên cuộn ra sau), so với lúc nghỉ.
pub fn goc_lan(goc_nang: f64, goc_nang_nghi: f64) -> f64 {
    phan(goc_nang, goc_nang_nghi, NGUONG_LAN, PHAN_LAN, LAN_TOI_DA)
}

/// Trục dọc xương đòn, đổi chiều sao cho xoay dương đưa phía TRÊN (LEN) về phía SAU (−TRUOC).
fn truc_lan(don: V3) -> V3 {
    if don.dot(LEN.cross(-TRUOC)) >= 0.0 {
        don
    } else {
        -don
    }
}

/// Góc nâng của hướng `d` tính từ buông thẳng (−LEN).
fn goc_nang(d: V3) -> f64 {
    (-d.dot(LEN)).clamp(-1.0, 1.0).acos()
}

/// Xoay vectơ bằng quaternion (chuẩn hoá trước, như `q_xoay` Python).
fn q_xoay(q: Q, v: V3) -> V3 {
    crate::kieu::M3::from_quat(q.normalize()) * v
}

/// Thuần f64: quaternion THẾ GIỚI của xương đòn khi cánh tay (đầu `dau_tay`, khuỷu `dau_khuyu`, đầu xương đòn
/// `dau_don`, lúc nghỉ) được đặt xoay thế giới `q_tg`. `truc_gap` suy biến (xương đòn dọc LEN) → `NgoaiTam`.
pub fn q_don_thuan(dau_don: V3, dau_tay: V3, dau_khuyu: V3, q_tg: Q) -> Result<Q, LoiDong> {
    let d0 = huong(dau_tay, dau_khuyu);
    let (g, g0) = (goc_nang(q_xoay(q_tg, d0)), goc_nang(d0));
    let don = huong(dau_don, dau_tay);
    Ok(q_truc(truc_gap(don, LEN)?, goc_don(g, g0)) * q_truc(truc_lan(don), goc_lan(g, g0)))
}

/// Thuần f64: các cặp (xương, quaternion CỤC BỘ) mà `dat_canh_tay` ghi — xương đòn (nếu có) rồi UpperArm.
/// `tra` = tra xương theo tên VRM. Thiếu UpperArm, hoặc có Shoulder mà thiếu LowerArm → `ThieuXuong` (như Python).
pub fn dat_canh_tay_thuan(
    kd: &KhungD,
    tra: impl Fn(TenVrm) -> Option<usize>,
    ben: Ben,
    q_tg: Q,
) -> Result<Vec<(usize, Q)>, LoiDong> {
    let can = |t: TenVrm| tra(theo_ben(ben, t)).ok_or_else(|| LoiDong::ThieuXuong(vec![theo_ben(ben, t)]));
    let i_tay = can(TenVrm::LeftUpperArm)?;
    let Some(i_don) = tra(theo_ben(ben, TenVrm::LeftShoulder)) else {
        return Ok(vec![(i_tay, q_the_gioi_thuan(kd.r0(i_tay), q_tg))]);
    };
    let i_khuyu = can(TenVrm::LeftLowerArm)?;
    let dau = |i: usize| kd.nghi[i].w_axis.truncate();
    let q_don = q_don_thuan(dau(i_don), dau(i_tay), dau(i_khuyu), q_tg)?;
    Ok(vec![
        (i_don, q_the_gioi_thuan(kd.r0(i_don), q_don)),
        (i_tay, q_the_gioi_thuan(kd.r0(i_tay), q_don.conjugate() * q_tg)),
    ])
}

/// Đặt xoay thế giới `q_tg` cho UpperArm bên `ben` ở khung `f`; có Shoulder thì nó nhận phần nâng (và xoay ra sau),
/// cánh tay bù lại để hướng cuối vẫn đúng như `q_tg`. Thiếu UpperArm (hoặc có Shoulder mà thiếu LowerArm) →
/// `ThieuXuong`; `q_tg` không hữu hạn hoặc bằng 0 → `ThamSoSai`; lỗi thì `cd` không đổi.
pub fn dat_canh_tay(k: &BoKhung, cd: &mut ChuyenDong, f: usize, ben: Ben, q_tg: Q) -> Result<(), LoiDong> {
    if !q_tg.is_finite() || q_tg.length() == 0.0 {
        return Err(LoiDong::ThamSoSai(format!("dat_canh_tay: q_tg = {q_tg:?} không hữu hạn hoặc bằng 0")));
    }
    let kd = KhungD::tu_khung(k).truc_chuan();
    for (b, q) in dat_canh_tay_thuan(&kd, |t| k.vrm_xuong(t), ben, q_tg)? {
        let o = cd.o(f, b);
        cd.xoay[o] = crate::huong::q_sang_f(q);
    }
    Ok(())
}
