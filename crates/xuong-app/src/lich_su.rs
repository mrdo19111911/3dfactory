//! Lịch sử hoàn tác / làm lại (GD-1.2). Mỗi bước là một dãy lệnh ĐẢO do `lenh::ap` trả về; hoàn tác = áp dãy
//! đó theo thứ tự ngược. Áp lệnh đảo lại trả về lệnh XUÔI → đó chính là bước làm lại (và ngược lại), nên lịch sử
//! không cần biết dạng từng trường của `Lenh`.
//!
//! Quy ước:
//! - Lệnh giữa `BatDauKeo` … `KetThucKeo` gộp thành MỘT bước (kéo không đổi gì → không có bước).
//!   `BatDauKeo` khi đang kéo: bỏ qua (không lồng); `KetThucKeo` khi không kéo: bỏ qua.
//! - Lệnh KHÔNG đổi `DuAn` (Phat, Xem, lệnh bị từ chối/vô hiệu như DatThanh tầng khác Than/Mat, giá trị vô cực,
//!   mặc món đã mặc…) không tạo bước và không xoá nhánh làm lại. Phát hiện bằng so `DuAn` trước/sau (`==`).
//! - Có thay đổi mới → xoá nhánh làm lại.
//! - Giữ tối đa `GIOI_HAN` bước; vượt thì bỏ bước cũ nhất (O(1) nhờ `VecDeque`).
//! - Hoàn tác / làm lại giữa lúc kéo: đóng lần kéo thành một bước trước rồi mới hoàn tác / làm lại.
use crate::kieu::{DuAn, Lenh};
use crate::lenh;
use std::collections::VecDeque;

/// Số bước hoàn tác tối đa.
pub const GIOI_HAN: usize = 500;

/// Một bước = dãy lệnh; áp từ cuối về đầu để đi ngược bước đó.
type Buoc = Vec<Lenh>;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LichSu {
    /// Bước hoàn tác (dãy lệnh đảo), cũ nhất ở đầu.
    lui: VecDeque<Buoc>,
    /// Bước làm lại (dãy lệnh xuôi), bước gần nhất ở cuối.
    toi: Vec<Buoc>,
    /// Đang trong một lần kéo: các lệnh đảo gom dần.
    dang_keo: Option<Buoc>,
}

impl LichSu {
    pub fn moi() -> Self {
        LichSu::default()
    }

    /// Áp `lenh` lên `du_an` (qua `lenh::ap`) và ghi lệnh đảo nếu dự án thật sự đổi.
    pub fn thuc_hien(&mut self, du_an: &mut DuAn, lenh: &Lenh) {
        match lenh {
            Lenh::BatDauKeo => {
                if self.dang_keo.is_none() {
                    self.dang_keo = Some(Vec::new());
                }
            }
            Lenh::KetThucKeo => self.dong_keo(),
            _ if !lenh::sua_du_an(lenh) => {
                lenh::ap(du_an, lenh);
            }
            _ => {
                let truoc = du_an.clone();
                let dao = lenh::ap(du_an, lenh);
                if *du_an == truoc {
                    return; // lệnh vô hiệu: không tạo bước
                }
                self.toi.clear();
                match &mut self.dang_keo {
                    Some(gom) => gom.push(dao),
                    None => self.them_lui(vec![dao]),
                }
            }
        }
    }

    /// Hoàn tác một bước; false nếu không còn bước nào.
    pub fn hoan_tac(&mut self, du_an: &mut DuAn) -> bool {
        self.dong_keo();
        let Some(buoc) = self.lui.pop_back() else { return false };
        self.toi.push(ap_nguoc(du_an, &buoc));
        true
    }

    /// Làm lại một bước; false nếu không còn bước nào.
    pub fn lam_lai(&mut self, du_an: &mut DuAn) -> bool {
        self.dong_keo();
        let Some(buoc) = self.toi.pop() else { return false };
        let dao = ap_nguoc(du_an, &buoc);
        self.them_lui(dao);
        true
    }

    pub fn so_buoc_lui(&self) -> usize {
        self.lui.len()
    }

    pub fn so_buoc_toi(&self) -> usize {
        self.toi.len()
    }

    /// Đang giữa `BatDauKeo` và `KetThucKeo`.
    pub fn dang_keo(&self) -> bool {
        self.dang_keo.is_some()
    }

    /// Kết thúc lần kéo (nếu có): gom thành một bước khi có thay đổi.
    fn dong_keo(&mut self) {
        if let Some(gom) = self.dang_keo.take() {
            if !gom.is_empty() {
                self.them_lui(gom);
            }
        }
    }

    /// Thêm một bước hoàn tác; quá `GIOI_HAN` thì bỏ bước cũ nhất.
    fn them_lui(&mut self, buoc: Buoc) {
        if self.lui.len() == GIOI_HAN {
            self.lui.pop_front();
        }
        self.lui.push_back(buoc);
    }
}

/// Áp dãy `buoc` từ cuối về đầu; trả các lệnh đảo theo THỨ TỰ ĐÃ ÁP. Dãy trả về lại đúng dạng "áp từ cuối về
/// đầu" để đi ngược: lệnh áp sau cùng có lệnh đảo đứng cuối → được áp đầu tiên. Nhờ vậy cả bước hoàn tác lẫn bước
/// làm lại cùng một dạng và cùng dùng hàm này.
fn ap_nguoc(du_an: &mut DuAn, buoc: &[Lenh]) -> Buoc {
    buoc.iter().rev().map(|l| lenh::ap(du_an, l)).collect()
}
