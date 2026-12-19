//! Mảnh CỨNG (`LoaiManh::Cung`: giày, khoá, giáp, đồ kim loại) trong phép thử thật: dựng neo ở thân nghỉ
//! (`cung_theo::CungTheo`, dựng một lần mỗi mảnh) → mỗi tư thế đặt cứng lên thân tư thế cuối (khớp cứng neo + tịnh
//! tiến ra khỏi thân theo `KcLuoi` của thân đó — trạng thái không phụ thuộc khung trước nên chỉ cần khung cuối) →
//! đo bằng CÙNG thước của mảnh ôm (`thu_do_xuyen_than`, trường độc lập `KcHop`, mặt nạ ẩn của bộ) và cùng ngưỡng.
//! Giãn = đổi độ dài cạnh lớn nhất |l − l0| / l0 (cạnh ≥ 1 mm như thước thô); mảnh cứng phải ≈ 0.

use super::{bam_dinh, gian_canh_max, SoManh};
use std::time::Instant;
use xuong_va_cham::kc_luoi::KcLuoi;
use xuong_vai::cung_theo::{CungTheo, ThamSoCung};
use xuong_vai::do_xuyen::thu_do_xuyen_than;
use xuong_vai::kieu::{Manh, ThanMac, TruongKc, Vec3};

/// Mảnh cứng đã dựng neo ở dáng nghỉ.
pub struct CungGoc<'a> {
    pub m: &'a Manh,
    pub ct: CungTheo,
}

impl<'a> CungGoc<'a> {
    /// `kc_nghi` = `KcLuoi` của thân nghỉ (dựng một lần mỗi bộ).
    pub fn moi(m: &'a Manh, than_nghi: &ThanMac, kc_nghi: &KcLuoi) -> CungGoc<'a> {
        CungGoc { m, ct: CungTheo::moi(&m.dinh, &m.tam, than_nghi.dinh, than_nghi.tam, kc_nghi, ThamSoCung::default()) }
    }
}

/// Đổi độ dài cạnh tương đối lớn nhất (cả co lẫn giãn) trên cạnh tam giác dài ≥ 1 mm ở `goc`.
pub fn doi_canh_max(dinh: &[Vec3], goc: &[Vec3], tam: &[[u32; 3]]) -> f32 {
    let mut m = 0.0f32;
    for t in tam {
        for k in 0..3 {
            let (a, b) = (t[k] as usize, t[(k + 1) % 3] as usize);
            let l0 = goc[a].distance(goc[b]);
            if l0 >= 1e-3 {
                let d = (dinh[a].distance(dinh[b]) - l0).abs() / l0;
                m = m.max(if d.is_finite() { d } else { f32::INFINITY });
            }
        }
    }
    m
}

/// Đặt mảnh lên thân tư thế `tp` (đẩy theo `kc_day`) rồi đo bằng `kc_do` (KcHop) với mặt nạ ẩn `an`.
/// `nhan` = "tư thế bộ" để in. In một dòng / mảnh × tư thế.
pub fn do_cung(g: &CungGoc, tp: &ThanMac, kc_day: &dyn TruongKc, kc_do: &dyn TruongKc, an: &[bool], nhan: &str) -> SoManh {
    let m = g.m;
    let t0 = Instant::now();
    let mut dinh = Vec::new();
    let kq = g.ct.dat(tp.dinh, kc_day, &mut dinh);
    let mut s = SoManh { so_dinh: m.dinh.len() as u32, ms: t0.elapsed().as_secs_f64() * 1e3, khung: 1, ..Default::default() };
    s.bam = bam_dinh(&dinh, 0);
    s.khong_huu_han = dinh.iter().filter(|p| !p.is_finite()).count() as u32;
    match thu_do_xuyen_than(&dinh, &m.tam, tp, kc_do, an) {
        Ok(x) => {
            s.dinh_xuyen = x.so_dinh_xuyen;
            s.xuyen_max_mm = x.xuyen_max_mm;
            s.khong_huu_han += x.so_dinh_khong_huu_han;
        }
        Err(e) => s.loi = Some(format!("đo xuyên mảnh cứng: {e}")),
    }
    s.gian = doi_canh_max(&dinh, &m.dinh, &m.tam);
    s.phu.tho = gian_canh_max(&dinh, &m.dinh, &m.tam);
    s.day_mm = kq.doi_day_max * 1e3;
    // Chẩn đoán: đỉnh xuyên sâu nhất (KcHop) — cao theo % thân, vị trí trong hộp bao mảnh (0 = min, 1 = max mỗi trục).
    let sau = dinh.iter().map(|p| kc_do.kc(*p).0).enumerate().min_by(|a, b| a.1.total_cmp(&b.1)).filter(|x| x.1 < 0.0);
    let vi_tri = sau.map(|(i, d)| {
        let (lo, hi) = dinh.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |a, p| (a.0.min(*p), a.1.max(*p)));
        let cao = tp.dinh.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |a, p| (a.0.min(p.y), a.1.max(p.y)));
        let r = (dinh[i] - lo) / (hi - lo).max(Vec3::splat(1e-9));
        format!(", sâu nhất {:.2} mm ở cao {:.1} % thân, hộp mảnh ({:.2}, {:.2}, {:.2})", -d * 1e3, (dinh[i].y - cao.0) / (cao.1 - cao.0) * 100.0, r.x, r.y, r.z)
    });
    println!("    CUNG {nhan} {}: {} khối, {} đỉnh, xuyên {} đỉnh (max {:.3} mm), đổi cạnh max {:.2e}, sâu sau khớp {:.1} mm (ứng viên {}), đẩy {:.1} mm / {} vòng{}{}",
        m.ten, kq.so_khoi, s.so_dinh, s.dinh_xuyen, s.xuyen_max_mm, s.gian, kq.sau_khop * 1e3, kq.chon,
        kq.doi_day_max * 1e3, kq.vong_max, vi_tri.unwrap_or_default(), s.loi.as_deref().map(|l| format!(", LỖI {l}")).unwrap_or_default());
    s
}
