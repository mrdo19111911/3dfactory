//! Suy collider từ khung + da + LƯỚI thân — đường chính của TOC-1.5 (thay `suy_khung::suy_tu_khung`, vốn
//! chỉ một viên nang trục Y bán kính trung vị/xương nên trên thân thật chỉ bao ~50–75 % đỉnh và lồi tới 9 cm).
//!
//! Thuật toán (luật chung, không theo tên model; mỗi xương có thể ra NHIỀU hình, cùng một nhóm):
//! 0. Trường kc = `KcHop` (hàn, vá lỗ, hợp các khối) — `KcLuoi` cả lưới sai dấu sau nhãn cầu lồng trong.
//! 1. Bóng trong thân bằng co bóng từ ≤ `so_bong_mau` đỉnh của xương (`bong_trong`).
//! 2. Ứng viên = cầu ở mỗi bóng đại diện + viên nang nối mọi cặp đại diện; bán kính ≤ độ sâu dọc trục +
//!    `loi_toi_da` ⇒ mặt hình lồi ra ngoài da ≤ `loi_toi_da` (chứng minh ở `chon_hinh`); hình được chọn còn bị
//!    kiểm hậu nghiệm bằng mẫu mặt (`loi_mat`) để chặn chỗ dấu kc không liền.
//! 3. Phủ tham lam đỉnh của xương tới `muc_bao` (≤ `so_hinh_toi_da` hình), co bán kính về vừa đủ.
//!
//! Tính ở hệ thế giới (khoảng cách tới lưới), xuất ở HỆ XƯƠNG. Mọi vòng lặp tuần tự, sắp xếp `total_cmp`
//! → chạy lại cho kết quả giống từng bit.

use crate::bong_trong::{bong_cua, dai_dien, loi_mat, phap_tuyen_dinh};
use crate::chon_hinh::{chon, ung_vien, ThamSoChon, UngVien};
use crate::kc_hop::KcHop;
use crate::kieu::{BoKhung, BoVaCham, Cau, Da, HinhVaCham, Mat4, VaChamTheGioi, Vec3, VienNang};
use crate::suy_khung::dinh_cua_xuong;
use crate::the_gioi::{kc_hinh, ti_le_xuong};

/// Tham số suy collider theo lưới.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoLuoi {
    /// Đỉnh thuộc xương khi trọng số xương đó ≥ `nguong` (mặc định 0.5).
    pub nguong: f32,
    /// Trần lồi của mặt hình ra ngoài da (m) mà phép dựng bảo đảm (mặc định 0.0097 — dưới đích 10 mm).
    pub loi_toi_da: f32,
    /// Đỉnh "được bao" khi kc có dấu tới mặt hình ≤ mức này (m; mặc định 0.0049 — dưới đích 5 mm).
    pub dung_sai_bao: f32,
    /// Ngừng thêm hình khi đã bao tỉ lệ đỉnh này (mặc định 0.92 — trên đích 90 %).
    pub muc_bao: f32,
    /// Trần số hình mỗi xương (mặc định 24; đầu thật cần ~18 vì mặt, tai, mắt).
    pub so_hinh_toi_da: usize,
    /// Số đỉnh mẫu co bóng mỗi xương (mặc định 800).
    pub so_bong_mau: usize,
    /// Số bóng đại diện làm đầu mút ứng viên (mặc định 64 → ≤ 2080 ứng viên).
    pub so_dai_dien: usize,
    /// Khoảng cách mẫu dọc trục khi tính độ sâu (m; mặc định 0.004).
    pub buoc_mau: f32,
    /// Ít hơn số đỉnh này thì bỏ qua xương (mặc định 8).
    pub it_nhat: usize,
    /// Dung sai hàn đỉnh trước khi tách thành phần (m; mặc định 1e-6) — xem `KcHop::moi`.
    pub dung_sai_han: f32,
}

impl Default for ThamSoLuoi {
    fn default() -> Self {
        ThamSoLuoi {
            nguong: 0.5,
            loi_toi_da: 0.0097,
            dung_sai_bao: 0.0049,
            muc_bao: 0.92,
            so_hinh_toi_da: 24,
            so_bong_mau: 800,
            so_dai_dien: 64,
            buoc_mau: 0.004,
            it_nhat: 8,
            dung_sai_han: 1e-6,
        }
    }
}

/// `suy_tu_luoi_ts` với tham số mặc định.
pub fn suy_tu_luoi(
    khung: &BoKhung,
    mt: &[Mat4],
    dinh: &[Vec3],
    tam: &[[u32; 3]],
    da: &Da,
    xuong_can: &[&str],
) -> BoVaCham {
    suy_tu_luoi_ts(khung, mt, dinh, tam, da, xuong_can, &ThamSoLuoi::default())
}

/// Suy collider cho các xương trong `xuong_can` (khớp tên xương trước, rồi tên VRM; tên lạ bị bỏ qua).
/// `dinh`/`tam`: lưới thân KÍN (tam giác ngược chiều kim đồng hồ nhìn từ ngoài) ở tư thế của `mt`.
/// Kết quả: mỗi xương suy được một nhóm `(tên xương, [chỉ số hình…])` theo thứ tự `xuong_can`; hình ở HỆ
/// XƯƠNG (`ra_the_gioi(&bo, mt)` đưa về thế giới), `Cau` khi đoạn trục suy biến, còn lại `VienNang`.
/// Xương ít đỉnh, ma trận suy biến, hoặc không có bóng trong thân nào → bỏ qua.
pub fn suy_tu_luoi_ts(
    khung: &BoKhung,
    mt: &[Mat4],
    dinh: &[Vec3],
    tam: &[[u32; 3]],
    da: &Da,
    xuong_can: &[&str],
    ts: &ThamSoLuoi,
) -> BoVaCham {
    let mut bo = BoVaCham::default();
    if dinh.is_empty() || tam.is_empty() {
        return bo;
    }
    let kc = KcHop::moi(dinh, tam, ts.dung_sai_han);
    let pt = phap_tuyen_dinh(dinh, tam);
    for ten in xuong_can {
        let Some(i) = khung.vi_tri(ten).or_else(|| khung.vrm(ten)) else { continue };
        let hinh = suy_mot(&kc, &pt, mt, dinh, da, i, ts);
        if hinh.is_empty() {
            continue;
        }
        let dau = bo.hinh.len() as u32;
        bo.nhom.push((khung.xuong[i].ten.clone(), (dau..dau + hinh.len() as u32).collect()));
        bo.hinh.extend(hinh);
    }
    bo
}

/// Các hình (hệ xương) của xương `i`.
fn suy_mot(kc: &KcHop, pt: &[Vec3], mt: &[Mat4], dinh: &[Vec3], da: &Da, i: usize, ts: &ThamSoLuoi) -> Vec<HinhVaCham> {
    let Some(&m) = mt.get(i) else { return Vec::new() };
    let det = m.determinant();
    if !det.is_finite() || det.abs() < 1e-12 {
        return Vec::new();
    }
    let ids: Vec<u32> =
        dinh_cua_xuong(da, i as u32, ts.nguong).into_iter().filter(|&k| dinh.get(k as usize).is_some_and(|p| p.is_finite())).collect();
    if ids.len() < ts.it_nhat.max(4) {
        return Vec::new();
    }
    let bong = bong_cua(kc, dinh, pt, &ids, ts.so_bong_mau);
    let dd = dai_dien(&bong, ts.so_dai_dien);
    let tc = ThamSoChon {
        loi_toi_da: ts.loi_toi_da,
        dung_sai_bao: ts.dung_sai_bao,
        muc_bao: ts.muc_bao,
        so_hinh_toi_da: ts.so_hinh_toi_da,
        buoc_mau: ts.buoc_mau.max(1e-4),
    };
    let diem: Vec<Vec3> = ids.iter().map(|&k| dinh[k as usize]).collect();
    let (nm, s, x) = (m.inverse(), ti_le_xuong(&m), i as u32);
    let mut kiem = |u: &UngVien| loi_mat(kc, u.a, u.b, u.r) <= ts.loi_toi_da;
    chon(&ung_vien(&dd, &bong, &tc), &diem, &tc, &mut kiem)
        .into_iter()
        .map(|u| {
            let (a, b, r) = (nm.transform_point3(u.a), nm.transform_point3(u.b), u.r / s);
            if u.a == u.b {
                HinhVaCham::Cau(Cau { xuong: x, tam: a, r })
            } else {
                HinhVaCham::VienNang(VienNang { xuong: x, a, b, r })
            }
        })
        .collect()
}

/// Tỉ lệ đỉnh `ids` (thế giới) có kc có dấu tới HỢP các hình `chi_so` của `vc` ≤ `dung_sai`. Rỗng → 0.
pub fn do_bao_nhom(vc: &VaChamTheGioi, chi_so: &[u32], dinh: &[Vec3], ids: &[u32], dung_sai: f32) -> f32 {
    let hinh: Vec<&HinhVaCham> = chi_so.iter().filter_map(|&k| vc.hinh.get(k as usize)).collect();
    let dat = ids
        .iter()
        .filter_map(|&k| dinh.get(k as usize))
        .filter(|&&p| hinh.iter().any(|h| kc_hinh(p, h).0 <= dung_sai))
        .count();
    if ids.is_empty() { 0.0 } else { dat as f32 / ids.len() as f32 }
}
