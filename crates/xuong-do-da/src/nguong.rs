//! Bảng ngưỡng cổng N (không tệ hơn nền quá 5 % / 1 đơn vị đếm) và cổng P (mức phim) — 02_da.md bảng A.
//! Không có hàm Python tương ứng.
//!
//! Luật N (chung cho mọi ô, không số riêng theo model): độ lệch khỏi lý tưởng d (V, r, cạnh: |x − 1|; lồi/lõm: |mm|)
//! ≤ d_nền × 1,05 + sàn đo; số đếm ≤ max(⌈nền × 1,05⌉, nền + 1). Chỉ số nền "–" hoặc tư thế chưa đo → `None`.
//!
//! CỔNG dùng nền THEO TỪNG Ô của `nen_o.rs` (golden Python cùng thước, trái/phải riêng). Bảng `nen` dưới đây là
//! bảng A CŨ theo tư thế (thước người kiểm "xương trội", cắt 4, chỉ bên trái, có ô "(cũ)" SOI_DA) — giữ để tra
//! cứu/đối chiếu, KHÔNG dùng trong cổng. Cột P (`nguong_p`) vẫn là ngưỡng P của cổng.
//! "w cắt ≤ 5 %" của P = phần trọng số bỏ khỏi hàng (`cong::cat::w_bo_max`, cùng nghĩa số `xuong_da::cat_k` trả);
//! người dùng nới 3 % → 5 % ngày 2026-12-10 khi chốt k = 6 (đo 3,94 %).
//! Ngưỡng đo bằng mm nhân tỉ lệ cỡ người khi dùng trong cổng: `nhan_mm`, `nhan_mm_chung`.
//! Bảng dữ liệu: nền bảng A cũ `nguong/bang_nen.rs`, ngưỡng P `nguong/bang_p.rs`.

use crate::kieu::{CapCong, ChiSo, Nguong, NguongChung};

/// Hệ số "không tệ hơn nền quá 5 %".
pub const HE_SO_N: f32 = 1.05;
/// Sàn đo cộng thêm cho V/V0, r/r0 (nền làm tròn 3 chữ số).
pub const SAN_TI_LE: f32 = 0.001;
/// Sàn đo cho tỉ lệ cạnh (nền làm tròn 2 chữ số).
pub const SAN_CANH: f32 = 0.01;
/// Sàn đo cho lồi/lõm (nền làm tròn 0,1 mm).
pub const SAN_MM: f32 = 0.1;

mod ap_a;
mod bang_nen;
mod bang_p;

pub use ap_a::BangP;
pub use bang_nen::{nen, Nen, CHUA_CO_NEN};
pub use bang_p::{nguong_p_de_xuat, P_CHUA_DAT};
use bang_p::nguong_p;

/// Ngưỡng N từ một dòng nền theo luật N.
pub fn nguong_n(nen: &Nen) -> Nguong {
    // f64 − 1e-6: 60 × 1,05 = 63 đúng (f32 cho 63,000004 → làm tròn lên 64)
    let dem = |x: Option<u32>| x.map(|c| ((c as f64 * HE_SO_N as f64 - 1e-6).ceil() as u32).max(c + 1));
    let lech = |x: f32, san: f32| (x - 1.0).abs() * HE_SO_N + san;
    Nguong {
        v_min: nen.v.map(|v| 1.0 - lech(v, SAN_TI_LE)),
        v_max: nen.v.map(|v| 1.0 + lech(v, SAN_TI_LE)),
        r_min: nen.r.map(|r| 1.0 - lech(r, SAN_TI_LE)),
        lat_max: dem(nen.lat),
        xuyen_max: dem(nen.xuyen),
        nep_max: dem(nen.nep),
        gian2_max: dem(nen.gian2),
        bep05_max: dem(nen.bep05),
        canh_max_max: nen.canh_max.map(|c| 1.0 + lech(c, SAN_CANH)),
        canh_min_min: None,
        loi_max_mm: nen.loi.map(|l| l.abs() * HE_SO_N + SAN_MM),
        lom_min_mm: nen.lom.map(|l| -(l.abs() * HE_SO_N + SAN_MM)),
    }
}

/// Ngưỡng của một tư thế chuẩn (tên trong `tu_the_chuan::TEN_17`) ở cấp `cap`. Tên lạ, tư thế chưa có nền (N)
/// hoặc ngưỡng P chưa đặt → không giới hạn.
pub fn nguong(tu_the: &str, cap: CapCong) -> Nguong {
    match cap {
        CapCong::N => nen(tu_the).map(|x| nguong_n(&x)),
        CapCong::P => nguong_p(tu_the),
    }
    .unwrap_or_default()
}

/// Ngưỡng P của một Ô (tư thế + vùng VRM) theo bảng `bang`: `Cu` = ngưỡng theo tư thế (như `nguong(_, P)`),
/// `Moi` = thêm mức A3–A7 (`nguong/ap_a.rs`). Ô không có ngưỡng P theo tư thế → không giới hạn.
pub fn nguong_p_o(bang: BangP, tu_the: &str, vung: &str) -> Nguong {
    let ng = nguong(tu_the, CapCong::P);
    match bang {
        BangP::Cu => ng,
        BangP::Moi => ap_a::ap_muc_a(tu_the, vung, ng),
    }
}

/// Nền toàn cục (bảng A dòng "mọi tư thế"): lệch T/P lớn nhất 4,30 mm (vai 150°), |V/V0−1| thân lớn nhất 1,07 %
/// (gối 140°, mục 4 cột MỚI), cắt k=4 (cũ) w cắt 10,4 %, lệch 5,92 mm.
pub const NEN_CHUNG: NguongChung = NguongChung {
    lech_trai_phai_mm: Some(4.30),
    the_tich_than: Some(0.0107),
    cat_k: Some(4),
    cat_k_w_max: Some(0.104),
    cat_k_lech_mm: Some(5.92),
};

/// Ngưỡng toàn cục ở cấp `cap` (N = nền × 1,05; P = bảng A cột "Cổng P").
pub fn nguong_chung(cap: CapCong) -> NguongChung {
    let x = |v: Option<f32>| v.map(|v| v * HE_SO_N);
    match cap {
        CapCong::N => NguongChung {
            lech_trai_phai_mm: x(NEN_CHUNG.lech_trai_phai_mm),
            the_tich_than: x(NEN_CHUNG.the_tich_than),
            cat_k: NEN_CHUNG.cat_k,
            cat_k_w_max: x(NEN_CHUNG.cat_k_w_max),
            cat_k_lech_mm: x(NEN_CHUNG.cat_k_lech_mm),
        },
        CapCong::P => NguongChung {
            lech_trai_phai_mm: Some(0.05),
            the_tich_than: Some(0.02),
            cat_k: Some(4),
            // người dùng nới 3 % → 5 % ngày 2026-12-10 khi chốt k = 6 (đo 3,94 %)
            cat_k_w_max: Some(0.05),
            cat_k_lech_mm: Some(1.0),
        },
    }
}

/// Ngưỡng ô với các giới hạn đo bằng mm (lồi, lõm) nhân tỉ lệ cỡ người `s` (luật chung; s = 1 → không đổi).
pub fn nhan_mm(ng: &Nguong, s: f32) -> Nguong {
    Nguong { loi_max_mm: ng.loi_max_mm.map(|x| x * s), lom_min_mm: ng.lom_min_mm.map(|x| x * s), ..ng.clone() }
}

/// Ngưỡng toàn cục với giới hạn mm (lệch T/P, lệch cắt k) nhân tỉ lệ cỡ người `s`.
pub fn nhan_mm_chung(ng: &NguongChung, s: f32) -> NguongChung {
    NguongChung { lech_trai_phai_mm: ng.lech_trai_phai_mm.map(|x| x * s), cat_k_lech_mm: ng.cat_k_lech_mm.map(|x| x * s), ..ng.clone() }
}

/// Tên các chỉ số của `cs` vượt `ng` (rỗng = đạt). Giá trị NaN ở chỉ số có ngưỡng = trượt.
pub fn kiem(cs: &ChiSo, ng: &Nguong) -> Vec<String> {
    let mut ra = Vec::new();
    let mut xet = |ten: &str, dat: Option<bool>| {
        if dat == Some(false) {
            ra.push(ten.to_string());
        }
    };
    xet("v_min", ng.v_min.map(|m| cs.v_v0 >= m));
    xet("v_max", ng.v_max.map(|m| cs.v_v0 <= m));
    xet("r_min", ng.r_min.map(|m| cs.r_r0 >= m));
    xet("lat", ng.lat_max.map(|m| cs.lat <= m));
    xet("xuyen", ng.xuyen_max.map(|m| cs.xuyen_them <= m));
    xet("nep", ng.nep_max.map(|m| cs.nep_moi <= m));
    xet("gian2", ng.gian2_max.map(|m| cs.gian2 <= m));
    xet("bep05", ng.bep05_max.map(|m| cs.bep05 <= m));
    xet("canh_max", ng.canh_max_max.map(|m| cs.canh_max <= m));
    xet("canh_min", ng.canh_min_min.map(|m| cs.canh_min >= m));
    xet("loi", ng.loi_max_mm.map(|m| cs.loi_mm <= m));
    xet("lom", ng.lom_min_mm.map(|m| cs.lom_mm >= m));
    ra
}
