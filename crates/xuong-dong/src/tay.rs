//! Bàn tay: có ngón không, hạ tay dọc thân, nắm tay. Port `bo_xuong/_dong_tay.py` (md5 c4c38918…).
//! Hướng viết theo thế giới glTF (`TRAI`, `LEN`, `TRUOC`); không dựa roll xương (trục dọc = cột Y nghỉ).

use crate::huong::{don_vi, huong, q_sang_f, q_truc, q_tu_truc_goc_d, truc_gap, LEN, TRAI, TRUOC};
use crate::kieu::{Ben, BoKhung, ChuyenDong, LoiDong, TenVrm, Q, V3};
use crate::tra_xuong::theo_ben;
use crate::xoay_tg::{q_the_gioi_thuan, KhungD};

/// Góc chếch ra ngoài mặc định khi hạ tay (8°).
pub const GOC_NGOAI_MAC_DINH: f64 = 8.0 * std::f64::consts::PI / 180.0;
/// Góc nắm (ĐỘ) của ba đốt ngón cái và của ba đốt ngón thường.
pub const GOC_NAM_CAI: [f64; 3] = [25.0, 40.0, 55.0];
pub const GOC_NAM_THUONG: [f64; 3] = [80.0, 95.0, 65.0];

/// Đốt ngón bên TRÁI theo thứ tự Python (Thumb, Index, Middle, Ring, Little; gốc → ngọn).
const NGON_TRAI: [[TenVrm; 3]; 5] = {
    use TenVrm::*;
    [
        [LeftThumbMetacarpal, LeftThumbProximal, LeftThumbDistal],
        [LeftIndexProximal, LeftIndexIntermediate, LeftIndexDistal],
        [LeftMiddleProximal, LeftMiddleIntermediate, LeftMiddleDistal],
        [LeftRingProximal, LeftRingIntermediate, LeftRingDistal],
        [LeftLittleProximal, LeftLittleIntermediate, LeftLittleDistal],
    ]
};

/// Bộ khung có ngón tay (leftIndexProximal hoặc rightIndexProximal) không.
pub fn co_ngon(k: &BoKhung) -> bool {
    k.vrm_xuong(TenVrm::LeftIndexProximal).is_some() || k.vrm_xuong(TenVrm::RightIndexProximal).is_some()
}

/// +1 bên trái (x dương), −1 bên phải.
pub fn dau_ben(ben: Ben) -> f64 {
    match ben {
        Ben::Trai => 1.0,
        Ben::Phai => -1.0,
    }
}

/// Quaternion xoay ngắn nhất đưa hướng `d0` về `d1` (|d0 × d1| < 1e-9 sau chuẩn hoá → đơn vị, như Python).
pub fn q_giua(d0: V3, d1: V3) -> Q {
    let (d0, d1) = (don_vi(d0, None), don_vi(d1, None));
    let t = d0.cross(d1);
    let n = t.length();
    if n < 1e-9 {
        return Q::IDENTITY;
    }
    q_tu_truc_goc_d(t / n * n.atan2(d0.dot(d1)))
}

/// Thuần f64: xoay thế giới đưa hướng nghỉ `dau_tay → dau_khuyu` về chúc xuống, chếch ra ngoài `goc_ngoai` rad.
pub fn q_ha_tay_thuan(dau_tay: V3, dau_khuyu: V3, ben: Ben, goc_ngoai: f64) -> Q {
    let d0 = huong(dau_tay, dau_khuyu);
    q_giua(d0, dau_ben(ben) * goc_ngoai.sin() * TRAI - goc_ngoai.cos() * LEN)
}

/// Xoay thế giới đưa cánh tay (UpperArm → LowerArm nghỉ) về hướng chúc xuống, chếch ra ngoài `goc_ngoai` rad.
/// Thiếu UpperArm/LowerArm → `ThieuXuong`.
pub fn q_ha_tay(k: &BoKhung, ben: Ben, goc_ngoai: f64) -> Result<Q, LoiDong> {
    let can = |t: TenVrm| {
        let t = theo_ben(ben, t);
        k.vrm_xuong(t).map(|i| crate::huong::dau_nghi(k, i)).ok_or_else(|| LoiDong::ThieuXuong(vec![t]))
    };
    Ok(q_ha_tay_thuan(can(TenVrm::LeftUpperArm)?, can(TenVrm::LeftLowerArm)?, ben, goc_ngoai))
}

/// Thuần f64: các cặp (xương, quaternion CỤC BỘ) mà `nam_tay` ghi, mức `muc`. Lòng bàn tay suy từ hướng cẳng tay
/// (đầu LowerArm → đầu Hand) và TRUOC; ngón cái khép chéo về `long_ban − 0,6·TRUOC`. Đốt thiếu, hoặc đốt gần song
/// song hướng gập (|d·toi| > 0,999) → bỏ qua. Thiếu LowerArm/Hand → `ThieuXuong` (Python ném lỗi).
pub fn nam_tay_thuan(
    kd: &KhungD,
    tra: impl Fn(TenVrm) -> Option<usize>,
    ben: Ben,
    muc: f64,
) -> Result<Vec<(usize, Q)>, LoiDong> {
    let can = |t: TenVrm| {
        let t = theo_ben(ben, t);
        tra(t).map(|i| kd.nghi[i].w_axis.truncate()).ok_or_else(|| LoiDong::ThieuXuong(vec![t]))
    };
    let d_tay = huong(can(TenVrm::LeftLowerArm)?, can(TenVrm::LeftHand)?);
    let long_ban = don_vi(d_tay.cross(TRUOC), None) * dau_ben(ben);
    let mut ra = Vec::new();
    for (j, ngon) in NGON_TRAI.iter().enumerate() {
        let (toi, goc) = if j == 0 { (don_vi(long_ban - 0.6 * TRUOC, None), GOC_NAM_CAI) } else { (long_ban, GOC_NAM_THUONG) };
        for (t, g) in ngon.iter().zip(goc) {
            let Some(b) = tra(theo_ben(ben, *t)) else { continue };
            let d = kd.nghi[b].y_axis.truncate();
            if d.dot(toi).abs() > 0.999 {
                continue;
            }
            let Ok(truc) = truc_gap(d, toi) else { continue };
            ra.push((b, q_the_gioi_thuan(kd.r0(b), q_truc(truc, muc * g.to_radians()))));
        }
    }
    Ok(ra)
}

/// Gập các đốt ngón tay bên `ben` ở khung `f` về phía lòng bàn tay, mức `muc` ∈ [0, 1]. Đốt thiếu → bỏ qua;
/// thiếu LowerArm/Hand → không làm gì (Python ném lỗi; chữ ký này không trả lỗi).
pub fn nam_tay(k: &BoKhung, cd: &mut ChuyenDong, f: usize, ben: Ben, muc: f64) {
    let kd = KhungD::tu_khung(k).truc_chuan();
    if let Ok(ds) = nam_tay_thuan(&kd, |t| k.vrm_xuong(t), ben, muc) {
        for (b, q) in ds {
            let o = cd.o(f, b);
            cd.xoay[o] = q_sang_f(q);
        }
    }
}
