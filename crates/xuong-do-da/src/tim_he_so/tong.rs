//! Chỉ số tổng của một lần chạy cổng (DA-2.9) và phép so với nền theo tiêu chuẩn 02_da.md:
//! "≥ 3 chỉ số tốt hơn nền, không chỉ số nào tệ hơn > 5 %". Tái dùng `so_sanh::tom_tat_cong` (cộng/cực trị các ô).

use crate::cong::ban_kinh_vung::ti_le_co;
use crate::kieu::{CapCong, KetQuaCong};
use crate::nen_o::nguong_o;
use crate::nguong::{kiem, nhan_mm};
use crate::so_sanh::tom_tat_cong;
use crate::tu_the_chuan::TEN_17;
use xuong_kieu::kieu::NhanVat;

/// Chỉ số tổng trên mọi ô của cổng (17 tư thế × vùng). Cổng chạy ở cấp P; ô N đạt tính lại trên cùng chỉ số.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TongChiSo {
    pub so_o: usize,
    pub o_p_dat: usize,
    pub o_n_dat: usize,
    /// V/V0 xa 1 nhất (giữ dấu).
    pub v_xau: f32,
    pub lat: u32,
    pub xuyen: u32,
    pub nep: u32,
    pub gian2: u32,
    /// Lồi lớn nhất (mm).
    pub loi_max: f32,
    /// |V thân − 1| lớn nhất trên 17 tư thế.
    pub v_than: f32,
    /// Lệch da cắt k so với da đủ (mm, lớn nhất); NaN khi cổng không đo cắt k.
    pub lech_cat: f32,
    pub so_xuong: usize,
    /// Thời gian dựng xương phụ (ms; phần dựng chung chia đều không tính lại).
    pub ms_dung: f64,
    /// Σ lật theo tư thế, thứ tự `TEN_17`.
    pub lat_tt: Vec<u32>,
    /// Chỉ số toàn cục trượt (P).
    pub truot_chung: Vec<String>,
}

impl TongChiSo {
    /// Σ lật của tư thế `ten` (0 nếu không có).
    pub fn lat_cua(&self, ten: &str) -> u32 {
        TEN_17.iter().position(|t| *t == ten).and_then(|i| self.lat_tt.get(i).copied()).unwrap_or(0)
    }
}

/// Gom kết quả cổng cấp P `kq` của nhân vật `nv` (đã có xương phụ) thành `TongChiSo` (chưa có `ms_dung`).
pub fn tong_hop(kq: &KetQuaCong, nv: &NhanVat) -> TongChiSo {
    let t = tom_tat_cong(kq, None);
    let s = ti_le_co(&nv.dinh);
    let vrm = |ten: &str| nv.khung.vi_tri(ten).and_then(|i| nv.khung.vrm_cua(i)).map(|x| x.ten()).unwrap_or("");
    let o_n_dat = kq.o.iter().filter(|o| kiem(&o.chi_so, &nhan_mm(&nguong_o(&o.tu_the, vrm(&o.vung), CapCong::N), s)).is_empty())
        .count();
    TongChiSo {
        so_o: t.so_o,
        o_p_dat: if kq.cap == CapCong::P { t.o_dat } else { 0 },
        o_n_dat,
        v_xau: t.v_xau,
        lat: t.lat,
        xuyen: t.xuyen,
        nep: t.nep,
        gian2: t.gian2,
        loi_max: t.loi_max,
        v_than: kq.the_tich_than,
        lech_cat: kq.chung.cat_k.as_ref().map_or(f32::NAN, |c| c.lech_mm),
        so_xuong: nv.khung.so_xuong(),
        ms_dung: 0.0,
        lat_tt: TEN_17.iter().map(|tt| tom_tat_cong(kq, Some(tt)).lat).collect(),
        truot_chung: kq.chung.truot.clone(),
    }
}

/// Một chỉ tiêu của tiêu chuẩn: tên, cách lấy số, hướng tốt.
#[derive(Clone, Copy)]
pub struct ChiTieu {
    pub ten: &'static str,
    pub lay: fn(&TongChiSo) -> f64,
    /// true = lớn hơn là tốt hơn (ô P đạt).
    pub lon_tot: bool,
}

/// 9 chỉ tiêu chất lượng của tiêu chuẩn DA-2.9 (V, lật, xuyên, nếp, lồi, giãn, ô P, thể tích thân, lệch cắt).
/// Số xương và thời gian dựng là chi phí: in ra, không tính vào tiêu chuẩn.
pub const CHI_TIEU: [ChiTieu; 9] = [
    ChiTieu { ten: "|V−1| xấu nhất", lay: |t| (t.v_xau as f64 - 1.0).abs(), lon_tot: false },
    ChiTieu { ten: "Σ lật", lay: |t| t.lat as f64, lon_tot: false },
    ChiTieu { ten: "Σ xuyên", lay: |t| t.xuyen as f64, lon_tot: false },
    ChiTieu { ten: "Σ nếp", lay: |t| t.nep as f64, lon_tot: false },
    ChiTieu { ten: "lồi max mm", lay: |t| t.loi_max as f64, lon_tot: false },
    ChiTieu { ten: "Σ giãn>2", lay: |t| t.gian2 as f64, lon_tot: false },
    ChiTieu { ten: "ô P đạt", lay: |t| t.o_p_dat as f64, lon_tot: true },
    ChiTieu { ten: "|V thân−1|", lay: |t| t.v_than as f64, lon_tot: false },
    ChiTieu { ten: "lệch cắt mm", lay: |t| t.lech_cat as f64, lon_tot: false },
];

/// Đánh giá một cấu hình so với nền.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DanhGia {
    /// Chỉ tiêu tốt hơn nền (vượt nhiễu tương đối 1e-6).
    pub tot_hon: Vec<&'static str>,
    /// Chỉ tiêu tệ hơn nền > 5 % (tên, % tệ hơn; nền 0 mà tăng → +∞).
    pub te_hon: Vec<(&'static str, f64)>,
    /// Tổng thay đổi tương đối (xấu dương, kẹp [−1, 2] mỗi chỉ tiêu) — để xếp hạng.
    pub diem: f64,
    /// ≥ 3 tốt hơn và không chỉ tiêu nào tệ hơn > 5 %.
    pub dat: bool,
}

/// Thay đổi tương đối theo hướng xấu (dương = tệ hơn). Nền 0: tăng → +∞, giảm → −∞, bằng → 0. NaN → +∞.
pub fn doi_xau(nen: f64, moi: f64, lon_tot: bool) -> f64 {
    let w = if lon_tot { nen - moi } else { moi - nen };
    if w.is_nan() {
        return f64::INFINITY;
    }
    if nen.abs() > 0.0 { w / nen.abs() } else if w == 0.0 { 0.0 } else { w.signum() * f64::INFINITY }
}

/// So `moi` với `nen` theo `CHI_TIEU`.
pub fn so_voi_nen(nen: &TongChiSo, moi: &TongChiSo) -> DanhGia {
    let mut d = DanhGia::default();
    for c in &CHI_TIEU {
        let r = doi_xau((c.lay)(nen), (c.lay)(moi), c.lon_tot);
        if r < -1e-6 {
            d.tot_hon.push(c.ten);
        }
        if r > 0.05 {
            d.te_hon.push((c.ten, r * 100.0));
        }
        d.diem += r.clamp(-1.0, 2.0);
    }
    d.dat = d.tot_hon.len() >= 3 && d.te_hon.is_empty();
    d
}
