//! Interface công khai của phần tách lưới riêng (mắt, răng, lưỡi, lợi) và xương riêng của chúng.

pub use xuong_kieu::kieu::LoaiBe;
pub use xuong_mat::kieu::{KhopDinh, LoiMat, NhanVat, NhomTrongSo, Vec3, XuongMat, KHONG_CHA};

/// Một mảnh lưới tách ra: đỉnh gốc (chỉ số trong lưới nguồn, tăng dần) + tam giác theo chỉ số CỤC BỘ.
/// MAT-3.1 thêm `tam_goc`, `tam_noi` (sửa kiểu có ghi rõ trong báo cáo): giữ dấu từng tam giác gốc.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Manh {
    pub ten: String,
    pub loai: LoaiBe,
    pub dinh_goc: Vec<u32>,
    /// Tam giác THUẦN (cả 3 đỉnh thuộc mảnh này), chỉ số cục bộ vào `dinh_goc`.
    pub tam: Vec<[u32; 3]>,
    /// Chỉ số tam giác gốc của từng phần tử `tam` (cùng thứ tự).
    pub tam_goc: Vec<u32>,
    /// Tam giác NỐI (đỉnh thuộc ≥ 2 mảnh) do mảnh này giữ theo luật đa số đỉnh (ba mảnh khác nhau → da).
    /// Chỉ số tam giác gốc; đỉnh tra trong `NhanVat::tam` (chỉ số GỐC, không biểu diễn cục bộ được).
    pub tam_noi: Vec<u32>,
}

/// Kết quả tách: mọi đỉnh gốc thuộc đúng một mảnh; mọi tam giác gốc thuộc đúng một mảnh
/// (trong `tam` nếu thuần, trong `tam_noi` nếu nối hai mảnh).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KetQuaTach {
    pub manh: Vec<Manh>,
    pub so_dinh_goc: usize,
    pub so_tam_goc: usize,
}

impl KetQuaTach {
    /// Tổng số đỉnh mọi mảnh.
    pub fn tong_dinh(&self) -> usize {
        self.manh.iter().map(|m| m.dinh_goc.len()).sum()
    }
    /// Tổng số tam giác (thuần + nối) mọi mảnh.
    pub fn tong_tam(&self) -> usize {
        self.manh.iter().map(|m| m.tam.len() + m.tam_noi.len()).sum()
    }
    /// Số tam giác nối hai mảnh trở lên.
    pub fn tong_tam_noi(&self) -> usize {
        self.manh.iter().map(|m| m.tam_noi.len()).sum()
    }
    /// Ánh xạ ngược: đỉnh gốc → (mảnh, chỉ số cục bộ); None nếu đỉnh không thuộc mảnh nào.
    pub fn anh_xa_nguoc(&self) -> Vec<Option<(u16, u32)>> {
        let mut r = vec![None; self.so_dinh_goc];
        for (m, manh) in self.manh.iter().enumerate() {
            for (k, &g) in manh.dinh_goc.iter().enumerate() {
                r[g as usize] = Some((m as u16, k as u32));
            }
        }
        r
    }
    /// Tam giác gốc → mảnh giữ nó; None nếu không mảnh nào giữ.
    pub fn chu_tam(&self) -> Vec<Option<u16>> {
        let mut r = vec![None; self.so_tam_goc];
        for (m, manh) in self.manh.iter().enumerate() {
            for &t in manh.tam_goc.iter().chain(&manh.tam_noi) {
                r[t as usize] = Some(m as u16);
            }
        }
        r
    }
    /// Mảnh theo tên.
    pub fn tim(&self, ten: &str) -> Option<&Manh> {
        self.manh.iter().find(|m| m.ten == ten)
    }
}

// ---- MAT-3.2 (THÊM, không đổi kiểu cũ): lọc đỉnh lạc của nhóm trọng số ----

/// Tham số luật lọc. Hai hệ số đều tính theo `canh_tb` = độ dài cạnh trung bình của chính nhóm (không đơn vị
/// tuyệt đối, nên đúng cho mọi cỡ lưới).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CauHinhLoc {
    /// Thành phần phụ cách khối đã nhận ≤ `he_so_ho × canh_tb` (trắc địa trên TOÀN lưới) thì vẫn là một khối.
    pub he_so_ho: f32,
    /// Hai đỉnh của nhóm cách nhau ≤ `he_so_han × canh_tb` (không gian) coi như hàn (vd mống mắt chạm cầu mắt).
    pub he_so_han: f32,
}

impl Default for CauHinhLoc {
    fn default() -> Self {
        CauHinhLoc { he_so_ho: 10.0, he_so_han: 0.05 }
    }
}

/// Báo cáo lọc một nhóm (cùng thứ tự `NhomTrongSo::ten`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BaoCaoLoc {
    pub ten: String,
    pub so_dinh: usize,
    /// Số thành phần theo cạnh lưới + hàn (trước khi gộp theo khoảng hở).
    pub so_thanh_phan: usize,
    /// Tỉ lệ trọng số của thành phần nặng nhất (cạnh lưới + hàn), trước lọc.
    pub ty_le_chinh_luoi: f32,
    /// Tỉ lệ trọng số của khối chính sau gộp theo khoảng hở (= phần giữ lại), trước lọc.
    pub ty_le_chinh: f32,
    pub so_dinh_bo: usize,
    /// Đỉnh đã bỏ (chỉ số gốc, tăng dần).
    pub dinh_bo: Vec<u32>,
    /// Độ dài cạnh trung bình của nhóm (m); 0 = nhóm không có cạnh, không lọc.
    pub canh_tb: f32,
}

// ---- MAT-3.3 (THÊM): xương riêng của lưới tách ----

/// Xương của bộ xương mặt mà xương riêng gốc treo vào (chưa có trong danh sách riêng; nối khi ghép).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChaNgoai {
    Head,
    Ham,
}

/// Xương riêng + da của các đỉnh mảnh mắt/răng/lưỡi. `xuong[i].cha` = chỉ số trong `xuong` hoặc `KHONG_CHA`;
/// khi `KHONG_CHA` thì `cha_ngoai[i]` cho biết treo dưới head hay hàm. `da` phủ MỌI đỉnh gốc (hàng rỗng = đỉnh
/// không thuộc mảnh có xương riêng: da mặt, lợi — trọng số của chúng do MAT-4.4 lo).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct XuongPhu {
    pub xuong: Vec<XuongMat>,
    pub cha_ngoai: Vec<Option<ChaNgoai>>,
    pub da: xuong_kieu::kieu::Da,
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn anh_xa() {
        let m = Manh { ten: "a".into(), dinh_goc: vec![1], tam_noi: vec![0], ..Default::default() };
        let k = KetQuaTach { manh: vec![m], so_dinh_goc: 2, so_tam_goc: 1 };
        assert_eq!(k.tong_dinh(), 1);
        assert_eq!(k.tong_tam(), 1);
        assert_eq!(k.anh_xa_nguoc(), vec![None, Some((0, 0))]);
        assert_eq!(k.chu_tam(), vec![Some(0)]);
    }
}
