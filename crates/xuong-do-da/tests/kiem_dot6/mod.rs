//! Phụ trợ cho `kiem_da_dot6.rs` (người kiểm độc lập đợt 6): chạy cổng, tóm tắt nắm tay, kiểm số hữu hạn.
#![allow(dead_code)]

use super::chung_cong::lbs;
use xuong_do_da::cong::{chay_cong_k, CauHinhCong};
use xuong_do_da::kieu::*;
use xuong_kieu::kieu::*;
use xuong_phu::kieu::GhiPhu;

pub fn chay(nv: &NhanVat, cap: CapCong) -> KetQuaCong {
    chay_cong_k(nv, &lbs, &xuong_phu::chuoi::mac_dinh(), cap, &CauHinhCong::v1())
}

pub fn co_phu(nv: &NhanVat) -> NhanVat {
    xuong_phu::chuoi::them_chuoi(nv, &xuong_phu::chuoi::mac_dinh()).expect("thêm xương phụ")
}

pub fn so_dat(kq: &KetQuaCong) -> usize {
    kq.o.iter().filter(|o| o.truot.is_empty()).count()
}

pub fn o_cua<'a>(kq: &'a KetQuaCong, tu_the: &str) -> Vec<&'a KetQuaTuThe> {
    kq.o.iter().filter(|o| o.tu_the == tu_the).collect()
}

/// Số đỉnh có chỉ số không hữu hạn (V, r, cạnh) — NaN lồi/lõm bỏ qua (nền cũng NaN ở vài ô).
pub fn so_nan(kq: &KetQuaCong) -> usize {
    kq.o.iter().filter(|o| !(o.chi_so.v_v0.is_finite() && o.chi_so.r_r0.is_finite() && o.chi_so.canh_max.is_finite())).count()
        + kq.o.iter().filter(|o| o.chi_so.loi_mm.is_infinite() || o.chi_so.lom_mm.is_infinite()).count()
}

/// Dòng một ô: V, r, lật, xuyên, nếp, giãn2, bẹp, cạnh max, lồi, lõm.
pub fn dong(c: &ChiSo) -> String {
    format!("V {:.3} r {:.3} lat {} xuyen {} nep {} gian2 {} bep {} canh {:.3} loi {:+.2} lom {:+.2}", c.v_v0, c.r_r0,
            c.lat, c.xuyen_them, c.nep_moi, c.gian2, c.bep05, c.canh_max, c.loi_mm, c.lom_mm)
}

/// Tóm tắt các ô một tư thế: (V nhỏ nhất, Σ lật, Σ xuyên, Σ giãn2, lồi lớn nhất, số ô đạt).
pub fn tom_tat(kq: &KetQuaCong, tt: &str) -> String {
    let o = o_cua(kq, tt);
    let s = |f: &dyn Fn(&ChiSo) -> u32| o.iter().map(|x| f(&x.chi_so)).sum::<u32>();
    format!("{tt} {} ô: V min {:.3} · lật {} · xuyên {} · giãn2 {} · lồi max {:.2} · đạt {}", o.len(),
            o.iter().map(|x| x.chi_so.v_v0).fold(f32::INFINITY, f32::min), s(&|c| c.lat), s(&|c| c.xuyen_them),
            s(&|c| c.gian2), o.iter().map(|x| x.chi_so.loi_mm).fold(f32::NEG_INFINITY, f32::max),
            o.iter().filter(|x| x.truot.is_empty()).count())
}

/// Số xương và số ghi xương phụ.
pub fn dem_phu(nv: &NhanVat) -> String {
    format!("{} xương, {} ghi", nv.khung.so_xuong(), GhiPhu::doc_tu(nv).map(|g| g.len()).unwrap_or(0))
}

/// Cổng N (k mặc định) khi TẮT xương phụ: `nv` gốc, danh sách phụ rỗng.
pub fn chay_khong_phu(nv: &NhanVat) -> KetQuaCong {
    chay_cong_k(nv, &lbs, &Vec::new(), CapCong::N, &CauHinhCong::v1())
}
