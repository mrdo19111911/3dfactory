//! Nền cổng N THEO TỪNG Ô (tư thế × vùng VRM; trái/phải RIÊNG) — CHÉP MÁY từ golden Python. Đoạn dưới mô tả bảng v4
//! (lịch sử, cấu hình V1) `xuong/vang/da/nen_antonia_phu_k6_v4.npz` (sinh: `python xuong/vang_py/sinh_da_do_nen.py --k 6`, bảng in bằng
//! `_sinh_da_do_nen_rs.py`; thước `_sinh_da_do_nen_thuoc.py` = cùng định nghĩa với thước cổng `cong/do_o.rs`). Nhân
//! vật: Antonia mặc định + xương phụ 174 xương (`bo_xuong.phu`, golden `phu_antonia_f32`), **cắt k = 6** (người dùng
//! chốt; `xuong_da::cat_k::K_MAC_DINH`) bằng bản Python của luật cắt (`_sinh_da_do_nen_luat.py`, trùng Rust tới làm
//! tròn f32: `tests/nen_cat.rs`). Thước v3: xuyên bỏ tam giác cắt/gần chạm lúc nghỉ. Mỗi số là số đo nguyên; luật N
//! như `nguong::nguong_n`. Kiểm chép đúng golden: `tests/nen_cong.rs`.
//! Thước v4 (DA-2.10 vòng 2): mỏm khớp ngón = 0,5 × dài đốt, bỏ đỉnh của đốt xa hơn (`cong/ban_kinh_vung.rs`); so với
//! bảng thước v3 `nen_o_k6.rs` (giữ để tra cứu) CHỈ 30 ô nắm tay đổi lồi/lõm: `tests/thuoc_ngon.rs`.
//! Bảng vòng 2 (k = 0, thước v2) giữ ở `nen_o_k0.rs` để tra cứu. Bảng A cũ (`nguong::nen`) giữ để tra cứu.
//! 5 tư thế `CHO_KIEM` = nền mới đo, chờ kiểm độc lập.
//! **DA-5.2 (2026-12-10): bảng ĐANG DÙNG = v5** (`nen_o_k6_v5.rs`, golden `nen_antonia_phu14_k6_v5.npz`, sinh
//! `sinh_da_do_nen.py --phu bat14 --k 6`): cùng thước v4, k = 6, nhưng xương phụ MẶC ĐỊNH MỚI = cấu hình #14
//! (`xuong_phu::cau_hinh::CauHinhPhu::default()`, 206 xương; golden xương phụ `phu14_antonia_f32`). Kiểm chép đúng +
//! Rust–Python 67/67: `tests/chot_da.rs`. Bảng v4 (cấu hình V1, 174 xương) giữ để tra cứu (`BANG_K6_V4`).
//! **Đợt 13 (2026-12-12, đổi cổng da): bảng ĐANG DÙNG = v6** (`nen_o_k6_v6.rs`, golden `nen_antonia_phu18_k6_v6.npz`, sinh
//! `vang_py/_sinh_da_do_nen_v6.py` từ số đo `tests/nen_v6.rs`): xương phụ mặc định MỚI `xuong_phu::cau_hinh::them_mac_dinh`
//! (#14 + #18 + #16) + tư thế `nam_tay`, `vai_150` mới. v6 = v5 TỪNG SỐ trừ 48 ô đổi nền (mọi ô khuỷu, gối 120°, ngồi xổm cẳng chân, vai 150° (lượt 2: tư thế nhịp vai–đòn),
//! vai 90°, 30 ô nắm tay; số đo thước cổng Rust); nền toàn cục = v5. v5 GIỮ NGUYÊN (`BoNen::V5`) để tái lập số cũ
//! (#14 + `nam_tay` cũ: `tu_the_chuan::voi_nam_tay_cu`). Bảng trước/sau: `ke_hoach/bao_cao/da_nen_v6.md`.
//! `cong::CauHinhCong::default()` dùng `BoNen::V6` (đợt 13 lượt 2).

#[path = "nen_o_k0.rs"]
mod k0;
#[path = "nen_o_k6.rs"]
mod k6;
#[path = "nen_o_k6_v4.rs"]
mod k6_v4;
#[path = "nen_o_k6_v5.rs"]
mod k6_v5;
#[path = "nen_o_k6_v6.rs"]
mod k6_v6;

pub use k0::{BANG_K0, NEN_CHUNG_K0};
pub use k6::{BANG_K6, NEN_CHUNG_K6};
pub use k6_v4::{BANG_K6_V4, NEN_CHUNG_K6_V4};
pub use k6_v5::{BANG_PHU14_K6_V5, NEN_CHUNG_PHU14_K6_V5};
pub use k6_v6::{BANG_PHU18_K6_V6, NEN_CHUNG_PHU18_K6_V6};

use crate::kieu::{CapCong, Nguong, NguongChung};
use crate::nguong::{nguong_chung, nguong_n, nguong_p_o, BangP, Nen, CHUA_CO_NEN, HE_SO_N};

/// k (số xương/đỉnh sau cắt) mà bảng nền được đo; cổng mặc định chạy đúng k này (`cong::CauHinhCong`).
pub const NEN_K: usize = xuong_da::cat_k::K_MAC_DINH;
/// File golden nguồn của bảng.
pub const NGUON: &str = "xuong/vang/da/nen_antonia_phu18_k6_v6.npz";
/// Tư thế có nền mới đo lần đầu (DA-3.15), chờ kiểm độc lập.
pub const CHO_KIEM: [&str; 5] = CHUA_CO_NEN;

/// Một ô nền.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NenO {
    pub tu_the: &'static str,
    /// Tên VRM của xương vùng (vd "leftLowerArm").
    pub vung: &'static str,
    pub nen: Nen,
}

/// (tư thế, vùng, V/V0, r/r0, [lật, xuyên thêm, nếp mới, giãn>2, bẹp<0,5], cạnh max, lồi mm, lõm mm).
#[allow(clippy::too_many_arguments)]
pub(crate) const fn o(tu_the: &'static str, vung: &'static str, v: f32, r: f32, d: [u32; 5], canh: f32, loi: f32, lom: f32) -> NenO {
    let nen = Nen {
        v: Some(v),
        r: Some(r),
        lat: Some(d[0]),
        xuyen: Some(d[1]),
        nep: Some(d[2]),
        gian2: Some(d[3]),
        bep05: Some(d[4]),
        canh_max: Some(canh),
        loi: Some(loi),
        lom: Some(lom),
    };
    NenO { tu_the, vung, nen }
}

/// Ô (tư thế, vùng VRM) có thuộc tính `tam_theo_cha`: thước lồi/lõm đo tới tâm khớp DA HOÁ theo trọng số đỉnh cho đỉnh
/// có trọng số ngoài cây con của xương cha (`cong::tam_cha`) — vì ở tư thế này xương cha (đòn) quay nên tâm khớp dời.
/// Điều phối giới hạn CHỈ hai ô vai 150° (đợt 13 lượt 3); mọi ô khác dùng thước cũ từng bit.
pub const O_TAM_THEO_CHA: [(&str, &str); 2] = [("vai_150", "leftUpperArm"), ("vai_150", "rightUpperArm")];

/// Ô có thuộc tính `tam_theo_cha`?
pub fn la_tam_theo_cha(tu_the: &str, vung: &str) -> bool {
    O_TAM_THEO_CHA.iter().any(|&(t, v)| t == tu_the && v == vung)
}

/// Ô (tư thế, vùng VRM, ngưỡng trội kề) có thuộc tính `vung_ke`: vùng đo lồi/lõm bỏ đỉnh có ≥ ngưỡng trọng số trên CHUỖI ANH EM KỀ
/// của cùng cha (`cong::vung_ke`). Đợt 14: gốc nhẫn khi nắm tay (đo nhầm đỉnh ngón út, ngưỡng 0,5). Gốc trỏ (da kẽ cái–trỏ) đã THỬ ở 14b rồi RÚT LẠI (vùng mù, xem
/// `ke_hoach/bao_cao/da_nen_v6e.md`): dùng thước cũ. Điều phối giới hạn CHỈ hai ô gốc nhẫn; mọi ô khác từng bit như cũ.
pub const O_VUNG_KE: [(&str, &str, f64); 2] = [("nam_tay", "leftRingProximal", 0.5), ("nam_tay", "rightRingProximal", 0.5)];

/// Ô có thuộc tính `vung_ke`?
pub fn la_vung_ke(tu_the: &str, vung: &str) -> bool {
    nguong_ke(tu_the, vung).is_some()
}

/// Ngưỡng trội kề của ô có thuộc tính `vung_ke`.
pub fn nguong_ke(tu_the: &str, vung: &str) -> Option<f64> {
    O_VUNG_KE.iter().find(|&&(t, v, _)| t == tu_the && v == vung).map(|x| x.2)
}

/// Bảng cổng đang dùng (k = `NEN_K`, thước v4, xương phụ mặc định #14 + #18 + #16, `nam_tay` mới — nền v6).
pub const BANG: [NenO; 67] = BANG_PHU18_K6_V6;

/// Bộ nền cổng N chọn được (`cong::CauHinhCong::nen`): `V6` = MẶC ĐỊNH từ đợt 13 (xương phụ `them_mac_dinh` = #14 + #18 + #16,
/// `nam_tay` mới); `V5` = nền của #14 + `nam_tay` cũ (DA-5.2, tái lập số cũ); `V4` = nền của cấu hình xương phụ V1
/// (174 xương, Python vòng 1) — dùng khi chạy cổng N trên nhân vật dựng bằng `xuong_phu::chuoi::them_chuoi` / `CauHinhPhu::V1`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BoNen {
    #[default]
    V6,
    V5,
    V4,
}

impl BoNen {
    pub fn bang(self) -> &'static [NenO; 67] {
        match self {
            BoNen::V6 => &BANG_PHU18_K6_V6,
            BoNen::V5 => &BANG_PHU14_K6_V5,
            BoNen::V4 => &BANG_K6_V4,
        }
    }
    pub fn chung(self) -> NguongChung {
        match self {
            BoNen::V6 => NEN_CHUNG_PHU18_K6_V6,
            BoNen::V5 => NEN_CHUNG_PHU14_K6_V5,
            BoNen::V4 => NEN_CHUNG_K6_V4,
        }
    }
}

/// Nền của ô (tư thế, vùng VRM) trong bảng đang dùng (`BANG`, v6); không có → None.
pub fn nen_o(tu_the: &str, vung: &str) -> Option<Nen> {
    nen_o_voi(BoNen::default(), tu_the, vung)
}

/// Nền của ô trong bộ nền `bo`.
pub fn nen_o_voi(bo: BoNen, tu_the: &str, vung: &str) -> Option<Nen> {
    bo.bang().iter().find(|x| x.tu_the == tu_the && x.vung == vung).map(|x| x.nen)
}

/// Ngưỡng một ô: N = luật N trên nền của ô (không có nền → không giới hạn); P = bảng A cột "Cổng P" (theo tư thế).
pub fn nguong_o(tu_the: &str, vung: &str, cap: CapCong) -> Nguong {
    nguong_o_voi(BoNen::default(), tu_the, vung, cap)
}

/// `nguong_o` với bộ nền `bo` (chỉ ảnh hưởng cấp N).
pub fn nguong_o_voi(bo: BoNen, tu_the: &str, vung: &str, cap: CapCong) -> Nguong {
    match cap {
        CapCong::N => nen_o_voi(bo, tu_the, vung).map(|x| nguong_n(&x)).unwrap_or_default(),
        CapCong::P => nguong_p_o(BangP::default(), tu_the, vung),
    }
}

/// Nền |V thân − 1| RIÊNG theo tư thế của bộ v6 (điều phối quyết 2026-12-12): tư thế `vai_150` đổi trục đòn nên 0,010467
/// (trần cứng 0,011); 16 tư thế còn lại dùng nền chung 0,004634. v5/v4 không có ngoại lệ. Xem `ke_hoach/bao_cao/da_nen_v6.md`.
pub const NEN_V_THAN_RIENG_V6: [(&str, f32); 1] = [("vai_150", 0.010467)];

/// Nền |V thân − 1| riêng của tư thế trong bộ nền `bo` (None = dùng nền chung `BoNen::chung`).
pub fn nen_v_than_rieng(bo: BoNen, tu_the: &str) -> Option<f32> {
    if bo != BoNen::V6 {
        return None;
    }
    NEN_V_THAN_RIENG_V6.iter().find(|&&(t, _)| t == tu_the).map(|&(_, n)| n)
}

/// Cấp N: |V thân − 1| = `dv` của tư thế `tu_the` có đạt không — trần = (nền riêng của tư thế, không có thì nền chung) × 1,05.
/// `nguong_chung`: ngưỡng chung đã có của cổng (None = không giới hạn). Cấp P giữ ngưỡng chung (0,02), không ngoại lệ.
pub fn v_than_dat(bo: BoNen, cap: CapCong, tu_the: &str, dv: f32, nguong_chung: Option<f32>) -> bool {
    let rieng = if cap == CapCong::N { nen_v_than_rieng(bo, tu_the).map(|n| n * HE_SO_N) } else { None };
    rieng.or(nguong_chung).is_none_or(|m| dv <= m)
}

/// Nền toàn cục của cổng (cùng golden k = 6): lệch T/P, |V thân − 1|, cắt k (w bỏ, lệch mm).
pub const NEN_CHUNG_O: NguongChung = NEN_CHUNG_PHU18_K6_V6;

/// Ngưỡng toàn cục của cổng: N = `NEN_CHUNG_O` × 1,05 (k giữ nguyên); P = `nguong::nguong_chung(P)` (w cắt ≤ 5 % —
/// người dùng nới 3 % → 5 % ngày 2026-12-10 khi chốt k = 6, đo 3,94 %; lệch cắt ≤ 1 mm — không nới).
pub fn nguong_chung_o(cap: CapCong) -> NguongChung {
    nguong_chung_o_voi(BoNen::default(), cap)
}

/// `nguong_chung_o` với bộ nền `bo` (chỉ ảnh hưởng cấp N).
pub fn nguong_chung_o_voi(bo: BoNen, cap: CapCong) -> NguongChung {
    let x = |v: Option<f32>| v.map(|v| v * HE_SO_N);
    let n = bo.chung();
    match cap {
        CapCong::N => NguongChung {
            lech_trai_phai_mm: x(n.lech_trai_phai_mm),
            the_tich_than: x(n.the_tich_than),
            cat_k: n.cat_k,
            cat_k_w_max: x(n.cat_k_w_max),
            cat_k_lech_mm: x(n.cat_k_lech_mm),
        },
        // P: ngưỡng bảng A (w ≤ 5 % sau khi người dùng nới, lệch ≤ 1 mm); chỉ k đo = k đã chốt (bảng A ghi k = 4).
        CapCong::P => NguongChung { cat_k: Some(NEN_K), ..nguong_chung(CapCong::P) },
    }
}
