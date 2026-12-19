//! Kho bộ xuất: app/CLI tra bộ xuất theo tên ("glb"/"vrm"/"web") hoặc đuôi tệp.
//!
//! Luật tra cứu:
//! - Tên và đuôi so KHÔNG phân biệt hoa thường; đuôi chấp nhận có/không dấu chấm đầu (".GLB" = "glb").
//! - Tên là duy nhất: đăng ký trùng tên → `Err(DauVaoSai)`, kho giữ nguyên (không ghi đè).
//! - Nhiều bộ cùng đuôi (vd "glb" và "web" đều ra ".glb") → `theo_duoi` trả bộ đăng ký TRƯỚC.

use crate::kieu::{BoXuat, LoiXuat};

/// Danh sách bộ xuất đã đăng ký (thứ tự đăng ký).
#[derive(Default)]
pub struct KhoBoXuat {
    bo: Vec<Box<dyn BoXuat>>,
}

/// Bỏ khoảng trắng hai đầu và một dấu chấm đầu (nếu có).
fn chuan_duoi(duoi: &str) -> &str {
    let d = duoi.trim();
    d.strip_prefix('.').unwrap_or(d)
}

impl KhoBoXuat {
    /// Kho rỗng.
    pub fn moi() -> Self {
        KhoBoXuat { bo: Vec::new() }
    }

    /// XUAT-2.12 — thêm bộ xuất vào cuối kho; trùng tên (không phân biệt hoa thường) → `DauVaoSai`,
    /// kho không đổi.
    pub fn dang_ky(&mut self, bo: Box<dyn BoXuat>) -> Result<(), LoiXuat> {
        let ten = bo.ten();
        if self.theo_ten(ten).is_some() {
            return Err(LoiXuat::DauVaoSai(format!("bộ xuất \"{ten}\" đã đăng ký")));
        }
        self.bo.push(bo);
        Ok(())
    }

    /// XUAT-2.12 — bộ xuất theo tên (không phân biệt hoa thường, bỏ khoảng trắng hai đầu); không có → None.
    pub fn theo_ten(&self, ten: &str) -> Option<&dyn BoXuat> {
        let ten = ten.trim();
        self.bo.iter().find(|b| b.ten().eq_ignore_ascii_case(ten)).map(|b| b.as_ref())
    }

    /// XUAT-2.12 — bộ xuất ĐẦU TIÊN (theo thứ tự đăng ký) có đuôi `duoi`
    /// (không phân biệt hoa thường, bỏ dấu chấm đầu); không có → None.
    pub fn theo_duoi(&self, duoi: &str) -> Option<&dyn BoXuat> {
        let d = chuan_duoi(duoi);
        if d.is_empty() {
            return None;
        }
        self.bo.iter().find(|b| chuan_duoi(b.duoi()).eq_ignore_ascii_case(d)).map(|b| b.as_ref())
    }

    /// XUAT-2.12 — tên mọi bộ xuất theo thứ tự đăng ký.
    pub fn ten_tat_ca(&self) -> Vec<&'static str> {
        self.bo.iter().map(|b| b.ten()).collect()
    }
}
