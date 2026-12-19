//! Cổng MAT-10.1, phần đo ngay trong tiến trình (chỉ cần `xuong-mat`): bảng 52 núm, bảng ngưỡng, combo 20, preset VRM,
//! tốc độ `BoTron` và thời gian nướng trên rig tổng hợp cỡ chuẩn (`gia_tron`). Số ngưỡng chép từ `04_mat.md` (ghi nguồn
//! cạnh từng hằng); phép đo thật trên mặt Antonia nằm ở test của các crate con (`cong_mat_test` gọi chúng).

use std::time::Instant;

use crate::bang_arkit::cap_doi_xung;
use crate::bien_do::{bang_nguong, combo_20};
use crate::cong_mat::{ChiSo, NguongCong};
use crate::gia_tron::{rig_tong_hop, Lcg, VungTongHop, CO_MAT_71};
use crate::kieu::{LoiMat, TrongNut, VungMat, Vec3, SO_NUT, TEN_ARKIT};
use crate::nuong::nuong;
use crate::nut::NutArkit;
use crate::tron_bo::BoTron;
use crate::vrm_preset::{bang_preset, TEN_PRESET};

/// MAT-7.1: ≤ 1,5 ms/khung (trung vị, release, 1 luồng, rig cỡ chuẩn).
pub const TRON_MS_TOI_DA: f64 = 1.5;
/// MAT-7.2: nướng ≤ 300 ms.
pub const NUONG_MS_TOI_DA: f64 = 300.0;

/// Trung vị / p95 / max (ms) của `so_khung` lần `BoTron::chay` trên rig tổng hợp cỡ MAT-7.1, w ngẫu nhiên mỗi khung.
pub fn do_toc_do_tron(so_khung: usize) -> Result<(f64, f64, f64), LoiMat> {
    let (nen, ra) = rig_tong_hop(CO_MAT_71, 2026);
    let ra = vec![ra];
    let vung: [&dyn VungMat; 1] = [&VungTongHop];
    let mut bo = BoTron::moi(&vung, &ra, &nen)?;
    let mut out = vec![Vec3::ZERO; nen.len()];
    let mut g = Lcg(99);
    let ws: Vec<TrongNut> = (0..so_khung.max(20)).map(|_| std::array::from_fn(|_| g.f())).collect();
    for w in &ws[..20] {
        bo.chay(w, &mut out)?;
    }
    let mut ms = Vec::with_capacity(ws.len());
    for w in &ws {
        let t = Instant::now();
        bo.chay(w, &mut out)?;
        ms.push(t.elapsed().as_secs_f64() * 1e3);
    }
    ms.sort_by(f64::total_cmp);
    Ok((ms[ms.len() / 2], ms[ms.len() * 95 / 100], ms[ms.len() - 1]))
}

/// Thời gian nướng (ms) rig tổng hợp cỡ chuẩn; lỗi nếu rig giả không nướng được.
pub fn do_nuong() -> Result<f64, LoiMat> {
    let (nen, ra) = rig_tong_hop(CO_MAT_71, 2026);
    let ra = vec![ra];
    let vung: [&dyn VungMat; 1] = [&VungTongHop];
    let mut bo = BoTron::moi(&vung, &ra, &nen)?;
    let t = Instant::now();
    nuong(&mut bo)?;
    Ok(t.elapsed().as_secs_f64() * 1e3)
}

/// Chỉ số cấu trúc (không phụ thuộc bản dựng): 52 núm, 20 cặp L/R, bảng ngưỡng, combo 20, 18 preset VRM.
pub fn chi_so_cau_truc() -> Vec<ChiSo> {
    let khop_ten = NutArkit::tat_ca().zip(TEN_ARKIT).filter(|(n, t)| n.ten() == *t && NutArkit::tu_ten(t) == Some(*n)).count();
    let bang = bang_nguong();
    let co_nguong = bang.iter().filter(|d| d.co_nguong()).count();
    let preset = bang_preset();
    let thieu_nut = preset.iter().filter(|(t, v)| *t != "neutral" && v.is_empty()).count();
    let ngoai_khoang = preset.iter().flat_map(|(_, v)| v.iter()).filter(|(_, w)| !(0.0..=1.0).contains(w)).count();
    let cb = |m, t: &str, x: usize, n: usize, dv| ChiSo::do_so(m, t, x as f64, NguongCong::Bang(n as f64), dv);
    vec![
        cb("MAT-10.1", "52/52 núm: đúng tên + thứ tự ARKit", khop_ten, SO_NUT, "núm"),
        cb("MAT-1.1", "20 cặp núm L/R", cap_doi_xung().len(), 20, "cặp"),
        cb("MAT-1.5", "bảng ngưỡng: số núm có ngưỡng chính", co_nguong, SO_NUT, "núm"),
        cb("MAT-1.5", "combo 20", combo_20().len(), 20, "combo"),
        cb("MAT-7.4", "18 preset VRM đúng tên", preset.len(), TEN_PRESET.len(), "preset"),
        cb("MAT-7.4", "preset (trừ neutral) không có núm", thieu_nut, 0, "preset"),
        cb("MAT-7.4", "trọng số preset ngoài [0, 1]", ngoai_khoang, 0, "ô"),
    ]
}

/// Chỉ số đo tốc độ trên rig tổng hợp. `release` = false → "chưa chạy" (số ms ở debug vô nghĩa với ngưỡng).
pub fn chi_so_toc_do(release: bool) -> Vec<ChiSo> {
    const TEN_TRON: &str = "BoTron rig cỡ chuẩn (15 751 đỉnh, 170 xương x 8, 60 hình sửa), trung vị";
    const TEN_NUONG: &str = "nướng rig cỡ chuẩn (rig tổng hợp)";
    if !release {
        let ly_do = "cần bản --release (ngưỡng ms chỉ có nghĩa ở release)";
        return vec![ChiSo::chua_chay("MAT-7.1", TEN_TRON, ly_do), ChiSo::chua_chay("MAT-7.2", TEN_NUONG, ly_do)];
    }
    let tron = match do_toc_do_tron(300) {
        Ok((tv, p95, mx)) => {
            let mut c = ChiSo::do_so("MAT-7.1", TEN_TRON, tv, NguongCong::ToiDa(TRON_MS_TOI_DA), "ms");
            c.ghi_chu = format!("p95 {p95:.3}, max {mx:.3} ms; 300 khung, 1 luồng");
            c
        }
        Err(e) => ChiSo::dat_truot("MAT-7.1", TEN_TRON, false, format!("lỗi dựng/chạy: {e:?}")),
    };
    let nuong = match do_nuong() {
        Ok(ms) => ChiSo::do_so("MAT-7.2", TEN_NUONG, ms, NguongCong::ToiDa(NUONG_MS_TOI_DA), "ms"),
        Err(e) => ChiSo::chua_chay("MAT-7.2", TEN_NUONG, &format!("rig tổng hợp không nướng được ({e:?}); đo ở test nuong_that")),
    };
    vec![tron, nuong]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cong_mat::TrangThai;

    #[test]
    fn cau_truc_dat_het() {
        let v = chi_so_cau_truc();
        assert_eq!(v.len(), 7);
        for c in &v {
            assert_eq!(c.trang_thai, TrangThai::Dat, "{}: {:?}", c.ten, c.gia_tri);
        }
    }

    #[test]
    fn toc_do_debug_la_chua_chay() {
        let v = chi_so_toc_do(false);
        assert!(v.iter().all(|c| matches!(c.trang_thai, TrangThai::ChuaChay(_))));
    }

    #[test]
    fn do_toc_do_chay_duoc_tren_rig_gia() {
        let (tv, p95, mx) = do_toc_do_tron(30).unwrap();
        assert!(tv > 0.0 && tv <= p95 && p95 <= mx);
    }
}
