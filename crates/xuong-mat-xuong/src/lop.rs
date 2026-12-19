//! Lớp xương mức phim (MAT-4.3): bảng đường → số xương, rải trên 16 đường của `bang_duong`, nối sau 83 xương
//! rigify. Tổng = 83 + 94 = 177 (đích 170 ± 20, tiêu chí 150–200).
//!
//! CHỜ NGƯỜI DÙNG (mặc định đang dùng): (1) 178 xương ở mục 3 của `04_mat.md` được hiểu là TOÀN BỘ xương mặt (gồm
//! 83 rigify), nên lớp mới chỉ có 94 xương trên các đường đã có; trán, mũi, cổ, tai chưa có đường nên chưa rải
//! (rigify đã có forehead/nose). (2) Số xương mỗi đường dưới đây. (3) Viền môi ngoài dưới khoé đi theo hàm.
//! ĐÃ QUYẾT 2026-12-11 (MAT-4.1 mở lại, codex_tu_van.md A1): cả dòng viền môi trong (16 `moi.trong.*` + 2 khoé
//! `moi.khoe.*`, khe môi) đi theo hàm (trước: theo đầu). Thử giữ hai khoé theo đầu: B1 lệch 0,48 mm ở 2 đỉnh cạnh khoé. (4) Tên bên của xương trên đường giữa mặt (viền môi) theo dấu x.

use crate::be_mat::BeMat;
use crate::cay::HAM;
use crate::kieu::{BoXuongPhim, CachRai, ChaLop, DongLop, DuongBeMat, LoiMat, XuongMat, KHONG_CHA};
use crate::rai::rai_duong;

/// Các dòng lớp mới (94 xương).
pub fn bang_lop() -> Vec<DongLop> {
    use CachRai::*;
    use ChaLop::*;
    let d = |vung, hang, so_xuong, duong, hai_ben, cach, cha| DongLop { vung, hang, so_xuong, duong, hai_ben, cach, cha };
    vec![
        d("mi", "bo_tren", 6, "bo_mi_tren", true, Trong, Dau),
        d("mi", "bo_duoi", 6, "bo_mi_duoi", true, Trong, Dau),
        d("mi", "nep_tren", 4, "nep_mi_tren", true, Trong, Dau),
        d("may", "cung", 4, "cung_may", true, Trong, Dau),
        d("ma", "ranh_mui", 3, "ranh_mui_ma", true, Trong, Dau),
        d("ma", "go", 3, "go_ma", true, Trong, Dau),
        d("ham", "vien", 4, "vien_ham", true, Trong, Ham),
        d("moi", "ngoai", 16, "vien_moi_ngoai", false, Vong, DuoiKhoe),
        // 16 trong + 2 khoé = 18 xương cách đều kể cả hai đầu (hai đầu = khoé miệng).
        d("moi", "trong", 18, "vien_moi_trong", false, CaHaiDau, Ham),
    ]
}

/// Số xương lớp mới của bảng (dòng hai bên tính hai lần).
pub fn tong_xuong(bang: &[DongLop]) -> usize {
    bang.iter().map(|d| d.so_xuong as usize * if d.hai_ben { 2 } else { 1 }).sum()
}

/// Tên các đường của một dòng (`.L`, `.R` hoặc tên gốc).
fn ten_duong(d: &DongLop) -> Vec<String> {
    if d.hai_ben {
        vec![format!("{}.L", d.duong), format!("{}.R", d.duong)]
    } else {
        vec![d.duong.to_string()]
    }
}

/// y trung bình hai mốc khoé miệng của đường (None nếu thiếu).
fn y_khoe(d: &DuongBeMat, dinh: &[crate::kieu::Vec3]) -> Option<f32> {
    let y: Vec<f32> = d.moc.iter().filter(|m| m.0.starts_with("khoe_mieng")).filter_map(|m| d.diem.get(m.1)).map(|k| k.vi_tri(dinh).y).collect();
    (!y.is_empty()).then(|| y.iter().sum::<f32>() / y.len() as f32)
}

/// Dựng bộ xương phim: `rigify` (giữ nguyên, đứng đầu) + lớp mới rải trên `duong` (theo `bang_lop`). Thiếu đường
/// hoặc thiếu xương `jaw` khi cần → `LoiMat::ThieuDuLieu`.
pub fn dung_lop(be: &BeMat, duong: &[DuongBeMat], rigify: &[XuongMat], bang: &[DongLop]) -> Result<BoXuongPhim, LoiMat> {
    let mut bo = BoXuongPhim { xuong: rigify.to_vec(), so_rigify: rigify.len(), tren_duong: Vec::new() };
    let ham = rigify.iter().position(|x| x.ten == HAM).map(|i| i as u16);
    for dong in bang {
        for ten in ten_duong(dong) {
            let d = duong.iter().find(|d| d.ten == ten).ok_or_else(|| LoiMat::ThieuDuLieu(format!("đường {ten}")))?;
            let yk = y_khoe(d, be.dinh);
            for (k, x) in rai_duong(be, d, dong.so_xuong as usize, dong.cach)?.into_iter().enumerate() {
                let p = x.dau.vi_tri(be.dinh);
                let ben = if dong.hai_ben { &ten[ten.len() - 1..] } else if p.x >= 0.0 { "L" } else { "R" };
                let cuoi = dong.cach == CachRai::CaHaiDau && (k == 0 || k + 1 == dong.so_xuong as usize);
                let (vung, hang) = if cuoi && dong.vung == "moi" { ("moi", "khoe") } else { (dong.vung, dong.hang) };
                let theo_ham = match dong.cha {
                    ChaLop::Dau => false,
                    ChaLop::Ham => true,
                    ChaLop::DuoiKhoe => yk.is_some_and(|y| p.y < y),
                };
                let cha = match (theo_ham, ham) {
                    (false, _) => KHONG_CHA,
                    (true, Some(h)) => h,
                    (true, None) => return Err(LoiMat::ThieuDuLieu(format!("xương `{HAM}` (cha của lớp {ten})"))),
                };
                bo.xuong.push(XuongMat { ten: format!("{vung}.{hang}.{ben}.{k:02}"), cha, dau: x.dau, duoi: x.duoi });
                bo.tren_duong.push(x.cho);
            }
        }
    }
    Ok(bo)
}

#[cfg(test)]
#[path = "lop_thu.rs"]
mod thu;
