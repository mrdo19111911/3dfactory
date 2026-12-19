//! Đọc khoá của golden thành kiểu Rust. Khoá gọi đầy đủ, vd `"ra.dinh"`, `"vao.khung.nghi"`.
//!
//! - Số: `f64` (ép mọi kiểu số, cả bool 0/1), `f32`, `i64` (chỉ kiểu nguyên/bool).
//! - `vec3`: shape `(…, 3)` → `Vec<Vec3>` (f64 → f32).
//! - `mat4`: shape `(…, 4, 4)` → `Vec<Mat4>`. numpy lưu theo HÀNG (`M[r, c]`), glam theo CỘT: đã chuyển vị,
//!   nên `m.col(c)[r] == M[r, c]`; ma trận tịnh tiến numpy `M[0, 3] = tx` → glam `w_axis.x = tx`.
//! - `quat`: shape `(…, 4)`, thứ tự (x, y, z, w) như Python → `Quat::from_xyzw`.

use glam::{Mat4, Quat, Vec3};
use xuong_npz::kieu::MangNd;

use crate::kieu::{LoiVang, Vang};

impl Vang {
    /// `_truc`: `"gltf"` hoặc `"py"`.
    pub fn truc(&self) -> &str {
        &self.truc
    }

    /// `_mo_ta`: chuỗi JSON thô (crate này không phân tích JSON).
    pub fn mo_ta(&self) -> &str {
        &self.mo_ta
    }

    /// Có khoá `k` không.
    pub fn co(&self, k: &str) -> bool {
        self.mang.iter().any(|(x, _)| x == k)
    }

    /// Mọi khoá theo thứ tự trong file (gồm cả `_dinh_dang`, `_phien_ban`, `_truc`, `_mo_ta`).
    pub fn khoa(&self) -> Vec<String> {
        self.mang.iter().map(|(k, _)| k.clone()).collect()
    }

    /// Mảng thô của khoá `k`.
    pub fn mang(&self, k: &str) -> Result<&MangNd, LoiVang> {
        self.mang
            .iter()
            .find(|(x, _)| x == k)
            .map(|(_, m)| m)
            .ok_or_else(|| LoiVang::KhongCoKhoa(k.to_string(), self.khoa()))
    }

    /// Shape của khoá (mảng 0 chiều → rỗng).
    pub fn hinh(&self, k: &str) -> Result<Vec<usize>, LoiVang> {
        Ok(self.mang(k)?.hinh.clone())
    }

    /// Dữ liệu phẳng (thứ tự C) dạng f64.
    pub fn f64(&self, k: &str) -> Result<Vec<f64>, LoiVang> {
        self.mang(k)?.f64().map_err(|e| loi_kieu(k, e))
    }

    /// Dữ liệu phẳng dạng f32.
    pub fn f32(&self, k: &str) -> Result<Vec<f32>, LoiVang> {
        self.mang(k)?.f32().map_err(|e| loi_kieu(k, e))
    }

    /// Dữ liệu phẳng dạng i64 (mảng thực → lỗi).
    pub fn i64(&self, k: &str) -> Result<Vec<i64>, LoiVang> {
        self.mang(k)?.i64().map_err(|e| loi_kieu(k, e))
    }

    /// Mảng chuỗi (`<U`) phẳng.
    pub fn chuoi(&self, k: &str) -> Result<Vec<String>, LoiVang> {
        self.mang(k)?.chuoi().map(|v| v.to_vec()).map_err(|e| loi_kieu(k, e))
    }

    /// Shape `(…, 3)` → danh sách `Vec3`.
    pub fn vec3(&self, k: &str) -> Result<Vec<Vec3>, LoiVang> {
        let v = self.f64_duoi(k, &[3], "(…, 3)")?;
        Ok(v.as_chunks::<3>().0.iter().map(|c| Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32)).collect())
    }

    /// Shape `(…, 4)` thứ tự (x, y, z, w) → danh sách `Quat` (không chuẩn hoá).
    pub fn quat(&self, k: &str) -> Result<Vec<Quat>, LoiVang> {
        let v = self.f64_duoi(k, &[4], "(…, 4) thứ tự x, y, z, w")?;
        Ok(v.as_chunks::<4>().0.iter().map(|c| Quat::from_xyzw(c[0] as f32, c[1] as f32, c[2] as f32, c[3] as f32)).collect())
    }

    /// Shape `(…, 4, 4)` (theo hàng, như numpy) → danh sách `Mat4` (theo cột, đã chuyển vị đúng).
    pub fn mat4(&self, k: &str) -> Result<Vec<Mat4>, LoiVang> {
        let v = self.f64_duoi(k, &[4, 4], "(…, 4, 4)")?;
        Ok(v.as_chunks::<16>().0.iter().map(|c| mat4_tu_hang(c)).collect())
    }

    /// Đọc f64 sau khi kiểm các chiều cuối của shape bằng `duoi`.
    fn f64_duoi(&self, k: &str, duoi: &[usize], mo_ta: &str) -> Result<Vec<f64>, LoiVang> {
        let m = self.mang(k)?;
        if !m.hinh.ends_with(duoi) {
            return Err(LoiVang::SaiHinh(k.to_string(), m.hinh.clone(), mo_ta.to_string()));
        }
        m.f64().map_err(|e| loi_kieu(k, e))
    }
}

/// 16 số theo HÀNG (numpy `M.ravel()`) → `Mat4` glam.
pub fn mat4_tu_hang(a: &[f64]) -> Mat4 {
    let mut c = [0f32; 16];
    for (i, x) in c.iter_mut().enumerate() {
        *x = a[i] as f32;
    }
    // from_cols_array coi mỗi 4 số là một cột → được Mᵀ; chuyển vị lại thành M.
    Mat4::from_cols_array(&c).transpose()
}

/// `Mat4` glam → 16 số theo HÀNG (như numpy `M.ravel()`), dạng f64.
pub fn mat4_thanh_hang(m: &Mat4) -> [f64; 16] {
    let t = m.transpose().to_cols_array();
    let mut a = [0f64; 16];
    for (x, y) in a.iter_mut().zip(t) {
        *x = y as f64;
    }
    a
}

fn loi_kieu(k: &str, e: xuong_npz::kieu::LoiNpz) -> LoiVang {
    LoiVang::Npz(format!("khoá '{k}'"), e)
}
