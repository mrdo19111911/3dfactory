//! NGUON-5.1 — đổi trục Python (z lên, mặt −y) ↔ glTF (y lên, mặt +z). NƠI DUY NHẤT đổi trục của xưởng.
//!
//! Đáp án Python: `xuong/vang_py/chung.py` (`doi_truc_diem/huong/ma_tran/quat`, `doi_truc_nguoc_diem`).
//! C = [[1,0,0],[0,0,1],[0,−1,0]] (xoay −90° quanh x, det = 1): điểm/hướng (x,y,z) → (x, z, −y);
//! ma trận thế giới nghi' = C4·nghi (hệ cục bộ xương KHÔNG đổi); quaternion THẾ GIỚI (x,y,z,w) → (x, z, −y, w);
//! nghịch gắn ng' = ng·C4ᵀ. ChuyenDong: `xoay` (hệ xương) giữ nguyên; `tinh_tien` chỉ đổi ở xương gốc (hệ thế giới).
//! Mọi phép chỉ hoán vị + đổi dấu → khứ hồi đúng từng bit (cả f32).
//! Tên: hàm f32 không hậu tố (`diem`, `ma_tran`…), f64 hậu tố `_d`; chiều ngược hậu tố `_nguoc`.

use glam::{DMat3, DMat4, DQuat, DVec3, Mat4, Quat, Vec3};
use xuong_kieu::kieu::{BoKhung, ChuyenDong, NhanVat};

/// Ma trận đổi trục C (cột: (1,0,0), (0,0,−1), (0,1,0)).
pub const C: DMat3 = DMat3::from_cols(DVec3::X, DVec3::NEG_Z, DVec3::Y);

/// C4 = diag(C, 1).
pub fn c4() -> DMat4 {
    DMat4::from_mat3(C)
}

// ---- f64 ----
pub fn diem_d(p: DVec3) -> DVec3 {
    DVec3::new(p.x, p.z, -p.y)
}
pub fn huong_d(v: DVec3) -> DVec3 {
    diem_d(v)
}
pub fn ma_tran_d(m: DMat4) -> DMat4 {
    c4() * m
}
pub fn quat_d(q: DQuat) -> DQuat {
    DQuat::from_xyzw(q.x, q.z, -q.y, q.w)
}
pub fn diem_nguoc_d(p: DVec3) -> DVec3 {
    DVec3::new(p.x, -p.z, p.y)
}
pub fn huong_nguoc_d(v: DVec3) -> DVec3 {
    diem_nguoc_d(v)
}
pub fn ma_tran_nguoc_d(m: DMat4) -> DMat4 {
    c4().transpose() * m
}
pub fn quat_nguoc_d(q: DQuat) -> DQuat {
    DQuat::from_xyzw(q.x, -q.z, q.y, q.w)
}

// ---- f32 ----
pub fn diem(p: Vec3) -> Vec3 {
    Vec3::new(p.x, p.z, -p.y)
}
pub fn huong(v: Vec3) -> Vec3 {
    diem(v)
}
pub fn ma_tran(m: Mat4) -> Mat4 {
    c4().as_mat4() * m
}
pub fn quat(q: Quat) -> Quat {
    Quat::from_xyzw(q.x, q.z, -q.y, q.w)
}
pub fn diem_nguoc(p: Vec3) -> Vec3 {
    Vec3::new(p.x, -p.z, p.y)
}
pub fn huong_nguoc(v: Vec3) -> Vec3 {
    diem_nguoc(v)
}
pub fn ma_tran_nguoc(m: Mat4) -> Mat4 {
    c4().transpose().as_mat4() * m
}
pub fn quat_nguoc(q: Quat) -> Quat {
    Quat::from_xyzw(q.x, -q.z, q.y, q.w)
}

/// Điểm Python f64 → glTF f32 (ép ở cuối).
pub fn diem_ep(p: DVec3) -> Vec3 {
    diem_d(p).as_vec3()
}

/// Nhiều điểm Python f64 → glTF f32, ghi vào `ra` (xoá rồi ghi, giữ dung lượng).
pub fn nhieu_diem(p: &[DVec3], ra: &mut Vec<Vec3>) {
    ra.clear();
    ra.extend(p.iter().map(|&x| diem_ep(x)));
}

/// Đổi một NhanVat theo các phép đã cho (điểm, ma trận thế giới, ma trận nghịch gắn nhân phải).
fn bien_doi(nv: &NhanVat, fp: fn(Vec3) -> Vec3, fm: fn(Mat4) -> Mat4, ng_phai: Mat4) -> NhanVat {
    let mut r = nv.clone();
    r.dinh.iter_mut().for_each(|p| *p = fp(*p));
    if let Some(ph) = &mut r.phap {
        ph.iter_mut().for_each(|p| *p = fp(*p));
    }
    for h in &mut r.hinh {
        h.delta.iter_mut().for_each(|d| *d = fp(*d));
    }
    for x in &mut r.khung.xuong {
        x.nghi = fm(x.nghi);
    }
    if let Some(ng) = &mut r.khung.nghich_gan {
        ng.iter_mut().for_each(|m| *m *= ng_phai);
    }
    r
}

/// NhanVat hệ Python → glTF: đỉnh, pháp tuyến, delta nút gạt, nghi (C4·nghi), nghich_gan (·C4ᵀ).
/// Tam giác, UV, da, tên, ten_vrm, ghi_chu giữ nguyên.
pub fn nhan_vat(nv: &NhanVat) -> NhanVat {
    bien_doi(nv, diem, ma_tran, c4().transpose().as_mat4())
}

/// NhanVat glTF → hệ Python (ngược `nhan_vat`).
pub fn nhan_vat_nguoc(nv: &NhanVat) -> NhanVat {
    bien_doi(nv, diem_nguoc, ma_tran_nguoc, c4().as_mat4())
}

/// Đổi `tinh_tien` của các xương gốc (cha None) trong `k` theo `f`; xoay, hình, meta giữ nguyên.
fn doi_goc(cd: &ChuyenDong, k: &BoKhung, f: fn(Vec3) -> Vec3) -> ChuyenDong {
    let mut r = cd.clone();
    let goc: Vec<usize> =
        k.xuong.iter().enumerate().filter(|(_, x)| x.cha.is_none()).map(|(b, _)| b).filter(|&b| b < cd.so_xuong).collect();
    for khung in 0..cd.so_khung {
        for &b in &goc {
            let o = cd.o(khung, b);
            if let Some(t) = r.tinh_tien.get_mut(o) {
                *t = f(*t);
            }
        }
    }
    r
}

/// ChuyenDong hệ Python → glTF trên bộ khung `k` (cùng cây ở hai hệ; chỉ dùng để biết xương gốc).
pub fn chuyen_dong(cd: &ChuyenDong, k: &BoKhung) -> ChuyenDong {
    doi_goc(cd, k, diem)
}

/// ChuyenDong glTF → hệ Python (ngược `chuyen_dong`).
pub fn chuyen_dong_nguoc(cd: &ChuyenDong, k: &BoKhung) -> ChuyenDong {
    doi_goc(cd, k, diem_nguoc)
}

#[cfg(test)]
#[path = "doi_truc_thu.rs"]
mod thu;
