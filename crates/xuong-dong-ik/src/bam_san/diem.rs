//! Điểm tì đế chân (gắn cứng vào Foot/Toes) + quỹ đạo thế giới, và đọc meta clip (vận tốc đất, dịch chu kỳ)
//! theo ĐÚNG định nghĩa của `xuong-dong-do` (`truot::van_toc_dat`, `lap_kin::dich_chu_ky`) để bám sàn và đo
//! hiểu khoảng chạm giống nhau.

use crate::kieu::{diem_de, Ben, BoKhung, ChuyenDong, M4, TRUOC, V3};
use xuong_dong::kieu::{DIEM_DAU_NGON, DIEM_DE, DIEM_GOT};

/// Một điểm tì: tên (`DIEM_*`), xương mang, toạ độ trong hệ xương đó (cố định).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Diem {
    pub ten: &'static str,
    pub xuong: usize,
    pub cuc_bo: V3,
}

/// Các điểm tì của chân `ben` lấy từ `diem_de` (gót, đế, đầu ngón). Thiếu Foot → rỗng.
pub(crate) fn diem_chan(k: &BoKhung, ben: Ben) -> Vec<Diem> {
    let Ok(b) = diem_de(k, ben) else { return Vec::new() };
    let mut ds = vec![(DIEM_GOT, b.got), (DIEM_DE, b.de)];
    ds.extend(b.dau_ngon.map(|d| (DIEM_DAU_NGON, d)));
    ds.into_iter()
        .filter(|(_, d)| d.xuong < k.so_xuong())
        .map(|(ten, d)| {
            let cuc_bo = k.xuong[d.xuong].nghi.as_dmat4().inverse().transform_point3(d.vi_tri);
            Diem { ten, xuong: d.xuong, cuc_bo }
        })
        .collect()
}

/// Vị trí thế giới của điểm `d` theo từng khung.
pub(crate) fn quy_dao(tg: &[Vec<M4>], d: &Diem) -> Vec<V3> {
    tg.iter().map(|w| w[d.xuong].transform_point3(d.cuc_bo)).collect()
}

fn meta(cd: &ChuyenDong, khoa: &str) -> Option<String> {
    cd.meta.get(khoa).map(|s| s.trim().trim_matches('"').to_ascii_lowercase())
}

fn meta_so(cd: &ChuyenDong, khoa: &str) -> Option<f64> {
    meta(cd, khoa).and_then(|s| s.parse::<f64>().ok()).filter(|v| v.is_finite())
}

/// Vận tốc đất (véc-tơ, mét/khung): chỉ khi `tai_cho = true` (như `truot::van_toc_dat`).
pub(crate) fn van_toc_dat(cd: &ChuyenDong) -> V3 {
    let tai_cho = matches!(meta(cd, "tai_cho").as_deref(), Some("true") | Some("1") | Some("1.0"));
    if !tai_cho || cd.so_khung == 0 {
        return V3::ZERO;
    }
    let v = match (meta_so(cd, "quang_duong_chu_ky"), meta_so(cd, "toc_do")) {
        (Some(qd), _) => qd / cd.so_khung as f64,
        (None, Some(t)) if cd.fps > 0.0 => t / cd.fps as f64,
        _ => 0.0,
    };
    TRUOC * v
}

/// Dịch chu kỳ (mét, thế giới) của clip lặp: chỉ khi `tai_cho = false` (như `lap_kin::dich_chu_ky`).
pub(crate) fn dich_chu_ky(cd: &ChuyenDong, tg: &[Vec<M4>]) -> V3 {
    let di_toi = matches!(meta(cd, "tai_cho").as_deref(), Some("false") | Some("0") | Some("0.0"));
    let f = tg.len();
    if !cd.lap || !di_toi {
        return V3::ZERO;
    }
    if let Some(qd) = meta_so(cd, "quang_duong_chu_ky") {
        return TRUOC * qd;
    }
    if f < 2 || tg[0].is_empty() {
        return V3::ZERO;
    }
    let tam = |w: &[M4]| w.iter().map(|m| m.w_axis.truncate()).sum::<V3>() / w.len() as f64;
    let v = (tam(&tg[f - 1]) - tam(&tg[0])) * (f as f64 / (f - 1) as f64);
    V3::new(v.x, 0.0, v.z)
}
