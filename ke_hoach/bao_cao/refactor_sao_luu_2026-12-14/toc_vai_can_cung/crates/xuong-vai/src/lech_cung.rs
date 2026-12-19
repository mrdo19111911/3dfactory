//! Phân biệt "LỆCH CỨNG" (cả mảnh bị đặt sai chỗ trong tệp) với lệch khác bằng một phép DỜI CỨNG (chỉ tịnh tiến).
//! Chỉ dùng để PHÂN LOẠI: không bao giờ tự dời mảnh (không căn cứng im lặng).
//!
//! Ước lượng bền, tất định, kiểu ICP chỉ tịnh tiến: mỗi vòng lấy véc-tơ từ đỉnh tới điểm gần nhất trên thân
//! (`-kc · pháp tuyến`, từ `TruongKc`), lấy TRUNG VỊ TỪNG THÀNH PHẦN làm bước dời (bền với đỉnh ngoại lai), cộng
//! vào độ dời. Lấy mẫu bước đều ≤ `MAU_DOI` đỉnh → O(`VONG_DOI` · `MAU_DOI`) truy vấn kc cho mỗi mảnh.
//!
//! Vì sao tịnh tiến là đủ để phân loại: mảnh lệch cứng (stocking, panties…) trùng da thân sau một lần dời; mảnh
//! lệch tăng dần dọc chi (găng tay: tư thế nghỉ của tệp khác thân) dời trung vị xuống được nhưng KHÔNG về sát
//! thân; phụ kiện treo đều cách thân thì dời cũng không sát hơn.

use crate::kieu::{TruongKc, Vec3};

/// Số đỉnh mẫu tối đa mỗi vòng (bước đều).
pub const MAU_DOI: usize = 512;
/// Số vòng lặp tối đa; dừng sớm khi bước dời < `BUOC_DUNG`.
pub const VONG_DOI: usize = 20;
pub const BUOC_DUNG: f32 = 1e-4;
/// Tinh chỉnh theo mẫu: bước đầu 4 cm, dừng khi bước < 1 mm.
pub const BUOC_TIM: f32 = 0.04;
pub const BUOC_TIM_MIN: f32 = 0.001;
/// Độ dời bị chặn ≤ `HE_SO_GIOI_HAN` × trung vị |kc| hiện tại: mảnh bị đặt sai chỗ chỉ cần dời cỡ đúng khoảng
/// cách đang lệch; nếu cho dời tự do thì mảnh nào cũng trượt tới đâu đó trên thân và "khớp" (kể cả găng tay).
pub const HE_SO_GIOI_HAN: f32 = 1.5;
/// Mảnh coi là lệch cứng khi dời cứng ≥ `DOI_MIN` (m) đưa trung vị |kc| xuống < `SAU_DOI_MAX` (m).
/// `DOI_MIN` = ngưỡng xa thân của kiểm đầu vào (5 cm); `SAU_DOI_MAX` = 2 cm: mảnh ôm thật cách thân 1–4 cm
/// (vải căng, nếp, dày), nên sau dời phải về trong cỡ "ôm sát" mới là đặt sai chỗ chứ không phải sai dáng.
pub const DOI_MIN: f32 = 0.05;
pub const SAU_DOI_MAX: f32 = 0.02;

/// Kết quả ước lượng: độ dời cứng (m) và trung vị |kc| của mảnh SAU khi dời.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoiCung {
    pub doi: Vec3,
    pub trung_vi_sau: f32,
    pub p90_sau: f32,
}

impl DoiCung {
    /// Dời cứng đủ lớn và đưa mảnh về sát thân.
    pub fn la_lech_cung(&self) -> bool {
        self.doi.length() >= DOI_MIN && self.trung_vi_sau < SAU_DOI_MAX
    }
}

fn trung_vi(v: &mut [f32]) -> f32 {
    v.sort_by(|a, b| a.total_cmp(b));
    v.get(v.len() / 2).copied().unwrap_or(f32::NAN)
}

/// Trung vị |kc| của các điểm `p + t`; đỉnh không hữu hạn bị bỏ; không có → +∞.
fn muc_tieu(goc: &[Vec3], t: Vec3, kc: &dyn TruongKc) -> f32 {
    let mut v: Vec<f32> = goc.iter().map(|&p| kc.kc(p + t).0.abs()).filter(|d| d.is_finite()).collect();
    if v.is_empty() { f32::INFINITY } else { trung_vi(&mut v) }
}

/// Bước ICP chỉ tịnh tiến (trung vị từng thành phần của véc-tơ tới điểm gần nhất); None nếu không đo được.
fn icp(goc: &[Vec3], mut doi: Vec3, gioi: f32, kc: &dyn TruongKc) -> Option<Vec3> {
    for _ in 0..VONG_DOI {
        let vt: Vec<Vec3> = goc
            .iter()
            .filter_map(|&p| {
                let (d, n) = kc.kc(p + doi);
                (d.is_finite() && n.is_finite()).then(|| -d * n)
            })
            .collect();
        if vt.is_empty() {
            return None;
        }
        let tp = |f: fn(&Vec3) -> f32| trung_vi(&mut vt.iter().map(f).collect::<Vec<f32>>());
        let b = Vec3::new(tp(|v| v.x), tp(|v| v.y), tp(|v| v.z));
        if !b.is_finite() {
            return None;
        }
        doi += b;
        if doi.length() > gioi {
            doi = doi.normalize() * gioi;
        }
        if b.length() < BUOC_DUNG {
            break;
        }
    }
    Some(doi)
}

/// Tìm cục bộ theo mẫu (26 hướng, bước giảm một nửa từ `BUOC_TIM` tới `BUOC_TIM_MIN`) trên trung vị |kc|:
/// ICP chỉ là heuristic và hay kẹt khi mảnh trượt dọc chi, nên tinh chỉnh trực tiếp theo đại lượng cần xét.
fn tinh_chinh(goc: &[Vec3], mut doi: Vec3, gioi: f32, kc: &dyn TruongKc) -> Vec3 {
    let (mut f, mut b) = (muc_tieu(goc, doi, kc), BUOC_TIM);
    while b >= BUOC_TIM_MIN {
        let mut tot = false;
        for (i, j, k) in (-1..=1).flat_map(|i| (-1..=1).flat_map(move |j| (-1..=1).map(move |k| (i, j, k)))) {
            if (i, j, k) == (0, 0, 0) {
                continue;
            }
            let t = doi + b * Vec3::new(i as f32, j as f32, k as f32);
            let ft = if t.length() > gioi { f32::INFINITY } else { muc_tieu(goc, t, kc) };
            if ft < f {
                (f, doi, tot) = (ft, t, true);
            }
        }
        if !tot {
            b *= 0.5;
        }
    }
    doi
}

/// Ước lượng phép dời cứng của `dinh · ti_le` về thân; None nếu không đo được đỉnh nào.
pub fn uoc_doi_cung(dinh: &[Vec3], ti_le: f32, kc: &dyn TruongKc) -> Option<DoiCung> {
    let tat_ca: Vec<Vec3> = dinh.iter().map(|p| *p * ti_le).filter(|p| p.is_finite()).collect();
    if tat_ca.is_empty() {
        return None;
    }
    let buoc = tat_ca.len().div_ceil(MAU_DOI).max(1);
    let goc: Vec<Vec3> = tat_ca.iter().step_by(buoc).copied().collect();
    let gioi = HE_SO_GIOI_HAN * muc_tieu(&goc, Vec3::ZERO, kc).max(DOI_MIN);
    let doi = tinh_chinh(&goc, icp(&goc, Vec3::ZERO, gioi, kc)?, gioi, kc);
    let mut kcs: Vec<f32> = tat_ca.iter().map(|&p| kc.kc(p + doi).0.abs()).filter(|d| d.is_finite()).collect();
    if kcs.is_empty() {
        return None;
    }
    let tv = trung_vi(&mut kcs);
    Some(DoiCung { doi, trung_vi_sau: tv, p90_sau: kcs[kcs.len() * 9 / 10] })
}

#[cfg(test)]
mod thu {
    use super::*;

    /// Thân giả: mặt phẳng y = 0.
    struct Phang;
    impl TruongKc for Phang {
        fn kc(&self, p: Vec3) -> (f32, Vec3) {
            (p.y, Vec3::Y)
        }
    }

    fn luoi(ys: &[f32]) -> Vec<Vec3> {
        ys.iter().enumerate().map(|(i, &y)| Vec3::new(i as f32 * 0.01, y, 0.0)).collect()
    }

    #[test]
    fn lech_cung_dong_deu_duoc_nhan_ra() {
        let r = uoc_doi_cung(&luoi(&[0.30, 0.31, 0.29, 0.30, 0.32]), 1.0, &Phang).unwrap();
        assert!(r.la_lech_cung() && (r.doi.y + 0.30).abs() < 0.01 && r.trung_vi_sau < 0.01, "{r:?}");
    }

    #[test]
    fn lech_tang_dan_khong_phai_lech_cung() {
        let ys: Vec<f32> = (0..9).map(|k| 0.06 + 0.03 * k as f32).collect();
        let r = uoc_doi_cung(&luoi(&ys), 1.0, &Phang).unwrap();
        assert!(!r.la_lech_cung(), "trung vị sau dời vẫn ≥ 2 cm: {r:?}");
    }

    #[test]
    fn dich_nho_hon_5cm_khong_tinh_la_lech_cung() {
        let r = uoc_doi_cung(&luoi(&[0.03; 5]), 1.0, &Phang).unwrap();
        assert!(!r.la_lech_cung());
        assert!(uoc_doi_cung(&[], 1.0, &Phang).is_none());
    }
}
