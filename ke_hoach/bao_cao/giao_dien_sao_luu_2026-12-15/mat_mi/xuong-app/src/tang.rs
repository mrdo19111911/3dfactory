//! Đồ thị tầng + cờ bẩn (GD-2.1). Sơ đồ thô của file miền: Than→Xuong→Da→{Mat,Toc,Vai}→Dong→GanDa→Ve;
//! ở đây dùng cạnh MỊN hơn để đổi một phần chỉ tính lại đúng phần cần.
//!
//! BẢNG CẠNH — `truoc(t)` = các tầng mà `t` đọc kết quả trực tiếp (cũng là thứ tự `vao` của `MayTang::tinh`):
//! | tầng  | đọc               | lý do |
//! |-------|-------------------|-------|
//! | Than  | —                 | lưới nghỉ từ thanh thân (gốc) |
//! | Xuong | Than              | khung xương khớp theo hình thân |
//! | Da    | Than, Xuong       | trọng số da / CoR cần lưới + khung |
//! | Mat   | Than              | núm mặt = độ lệch đỉnh trên lưới nghỉ, không cần xương/da |
//! | Toc   | Than, Xuong       | tóc đặt theo hình đầu + gắn xương đầu |
//! | Vai   | Than, Xuong, Da   | vải ôm thân, lấy trọng số từ da gần nhất |
//! | Dong  | Xuong             | clip/giây/xoay tay → tư thế trên khung xương |
//! | GanDa | Than, Da, Mat, Dong | lưới thân đã cộng núm mặt rồi LBS/CoR theo tư thế |
//! | Ve    | GanDa, Toc, Vai, Dong | ghép cảnh: thân đã gắn + tóc/vải tạo dáng theo tư thế |
//!
//! Lệnh → tầng gốc bẩn (rồi lan xuôi theo cạnh): `DatThanh{Than}` → Than (mặc định đổi xương; thanh KHÔNG đổi
//! xương dùng `danh_dau_thanh_than(false)` → Xuong, Dong không bẩn); `DatThanh{Mat}`/`DatNutGat` → Mat;
//! `ChonToc` → Toc; `MacDo` → Vai; `ChonClip`/`DatGiay`/`XoayXuong` → Dong; `ApMau` → theo phần `Some` (cu ∪ moi);
//! `Xem`, `Phat`, `BatDauKeo`, `KetThucKeo` → không bẩn gì.
//! Kết quả: đổi mặt → Mat, GanDa, Ve; đổi tóc → Toc, Ve; mặc đồ → Vai, Ve; đổi clip → Dong, GanDa, Ve.
//! GD-2.2 dùng lại `ban()` (thứ tự tô-pô ổn định = thứ tự `TangId::TAT_CA`), `truoc()`, `tinh_mot()`; mỗi lần
//! đánh dấu tăng thế hệ (`the_he()`), kết quả nền gỡ cờ bằng `xong_the_he` (không gỡ tầng đã bẩn lại).
use crate::kieu::{DuAn, KetQuaTang, Lenh, LoiApp, MayTang, TangId};
pub use crate::tang_goc::tang_goc;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq)]
pub struct DoThiTang {
    ban: BTreeSet<TangId>,
    /// Thế hệ: tăng mỗi lần đánh dấu bẩn (GD-2.2: kết quả nền mang thế hệ của dự án đã dùng để tính).
    the_he: u64,
    /// `ban_tu[t as usize]` = thế hệ gần nhất làm `t` bẩn.
    ban_tu: [u64; 9],
}

impl Default for DoThiTang {
    fn default() -> Self {
        DoThiTang::moi()
    }
}

/// Các tầng mà `t` dùng kết quả TRỰC TIẾP (thứ tự = thứ tự `vao` của `MayTang::tinh`). Xem bảng cạnh đầu file.
pub fn truoc(t: TangId) -> &'static [TangId] {
    use TangId::*;
    match t {
        Than => &[],
        Xuong => &[Than],
        Da => &[Than, Xuong],
        Mat => &[Than],
        Toc => &[Than, Xuong],
        Vai => &[Than, Xuong, Da],
        Dong => &[Xuong],
        GanDa => &[Than, Da, Mat, Dong],
        Ve => &[GanDa, Toc, Vai, Dong],
    }
}

/// Các tầng đọc trực tiếp kết quả của `t` (cạnh ngược của `truoc`), theo thứ tự tính.
pub fn sau(t: TangId) -> Vec<TangId> {
    TangId::TAT_CA.into_iter().filter(|&c| truoc(c).contains(&t)).collect()
}

/// Bao đóng xuôi: `goc` + mọi tầng phụ thuộc (trực tiếp/gián tiếp) vào các tầng trong `goc`, KHÔNG đi qua
/// tầng `chan` (nếu có). Thứ tự tính. Một lượt đủ vì `truoc(t)` luôn đứng trước `t` trong `TAT_CA`.
pub fn bao_dong_xuoi(goc: &[TangId], chan: Option<TangId>) -> BTreeSet<TangId> {
    let mut tap: BTreeSet<TangId> = goc.iter().copied().collect();
    for t in TangId::TAT_CA {
        if Some(t) != chan && truoc(t).iter().any(|p| tap.contains(p)) {
            tap.insert(t);
        }
    }
    tap
}

/// Kết quả một lượt `chay` có lỗi: tầng đã tính xong + lỗi (tầng lỗi và tầng sau nó vẫn bẩn).
#[derive(Clone, Debug, PartialEq)]
pub struct LuotLoi {
    pub da_tinh: Vec<TangId>,
    pub loi: Vec<LoiApp>,
}

impl DoThiTang {
    /// Đồ thị mới: mọi tầng bẩn (chưa tính lần nào), thế hệ 0.
    pub fn moi() -> Self {
        DoThiTang { ban: TangId::TAT_CA.into_iter().collect(), the_he: 0, ban_tu: [0; 9] }
    }

    /// Thêm tập bẩn: tăng thế hệ, ghi thế hệ bẩn mới nhất cho từng tầng trong tập. Tập rỗng: không đổi gì.
    fn them(&mut self, tap: BTreeSet<TangId>) {
        if tap.is_empty() {
            return;
        }
        self.the_he += 1;
        for &t in &tap {
            self.ban_tu[t as usize] = self.the_he;
        }
        self.ban.extend(tap);
    }

    /// Đánh dấu bẩn theo lệnh (tầng gốc của lệnh + mọi tầng phụ thuộc). Lệnh gộp: gọi nhiều lần = một lần.
    pub fn danh_dau(&mut self, lenh: &Lenh) {
        let goc = tang_goc(lenh);
        self.them(bao_dong_xuoi(&goc, None));
    }

    /// Đánh dấu bẩn tầng `t` và mọi tầng phụ thuộc nó.
    pub fn danh_dau_tang(&mut self, t: TangId) {
        self.them(bao_dong_xuoi(&[t], None));
    }

    /// Thanh thân đổi. `doi_xuong = false` (theo `MayHinhNguoi::thanh_doi_xuong`) → Xuong và tầng chỉ đi qua
    /// Xuong (Dong) KHÔNG bẩn; `true` = như `danh_dau_tang(Than)`.
    pub fn danh_dau_thanh_than(&mut self, doi_xuong: bool) {
        let chan = if doi_xuong { None } else { Some(TangId::Xuong) };
        self.them(bao_dong_xuoi(&[TangId::Than], chan));
    }

    /// Thế hệ hiện tại: tăng mỗi lần đánh dấu làm bẩn ít nhất một tầng. Gửi kèm việc cho thợ nền (GD-2.2).
    pub fn the_he(&self) -> u64 {
        self.the_he
    }

    /// Tầng bẩn theo thứ tự tính (tô-pô, ổn định).
    pub fn ban(&self) -> Vec<TangId> {
        self.ban.iter().copied().collect()
    }

    /// Thế hệ gần nhất làm `t` bẩn.
    pub fn ban_tu(&self, t: TangId) -> u64 {
        self.ban_tu[t as usize]
    }

    /// Tầng `t` có đang bẩn không.
    pub fn la_ban(&self, t: TangId) -> bool {
        self.ban.contains(&t)
    }

    /// Tầng `t` đã tính xong với trạng thái HIỆN TẠI (tính đồng bộ): gỡ cờ bẩn của riêng `t`.
    /// = `xong_the_he(t, self.the_he())`. Kết quả tính ở luồng nền phải dùng `xong_the_he`.
    pub fn xong(&mut self, t: TangId) {
        self.xong_the_he(t, self.the_he);
    }

    /// Tầng `t` đã tính xong với dự án của thế hệ `the_he`: chỉ gỡ cờ nếu từ thế hệ đó tới giờ `t` KHÔNG bị
    /// đánh dấu bẩn lại (kết quả cũ không được làm sạch tầng đã bẩn lại). Trả true nếu đã gỡ cờ.
    pub fn xong_the_he(&mut self, t: TangId, the_he: u64) -> bool {
        if self.ban_tu[t as usize] > the_he {
            return false;
        }
        self.ban.remove(&t);
        true
    }

    /// Tính ĐỒNG BỘ mọi tầng bẩn theo thứ tự; mỗi tầng nhận kết quả các tầng `truoc(t)` từ `kho`
    /// (chưa có thì nhận `KetQuaTang::default()`). Tầng lỗi: giữ kết quả cũ trong `kho`, giữ cờ bẩn, bỏ qua
    /// các tầng đọc nó (chúng vẫn bẩn). Tầng không có máy trong `may`: coi như trống, gỡ cờ, không ghi `kho`.
    /// Ok = danh sách tầng đã tính; Err = tầng đã tính + lỗi.
    pub fn chay(
        &mut self,
        may: &mut [Box<dyn MayTang>],
        du_an: &DuAn,
        kho: &mut BTreeMap<TangId, KetQuaTang>,
    ) -> Result<Vec<TangId>, LuotLoi> {
        let mut da_tinh = Vec::new();
        let mut loi = Vec::new();
        for t in self.ban() {
            if truoc(t).iter().any(|p| self.ban.contains(p)) {
                continue; // tầng trước còn bẩn (lỗi) → chờ lượt sau
            }
            match tinh_mot(may, t, du_an, kho) {
                None => {
                    self.xong(t);
                }
                Some(Ok(kq)) => {
                    kho.insert(t, kq);
                    self.xong(t);
                    da_tinh.push(t);
                }
                Some(Err(e)) => loi.push(e),
            }
        }
        if loi.is_empty() {
            Ok(da_tinh)
        } else {
            Err(LuotLoi { da_tinh, loi })
        }
    }
}

/// Tính MỘT tầng `t` bằng máy của nó trong `may`, đầu vào = kết quả `truoc(t)` trong `kho` (thiếu → rỗng).
/// `None` = không có máy cho `t`. Dùng chung cho `DoThiTang::chay` (đồng bộ) và thợ nền (`tho.rs`).
pub fn tinh_mot(
    may: &mut [Box<dyn MayTang>],
    t: TangId,
    du_an: &DuAn,
    kho: &BTreeMap<TangId, KetQuaTang>,
) -> Option<Result<KetQuaTang, LoiApp>> {
    let trong = KetQuaTang::default();
    let m = may.iter_mut().find(|m| m.tang() == t)?;
    let vao: Vec<&KetQuaTang> = truoc(t).iter().map(|p| kho.get(p).unwrap_or(&trong)).collect();
    Some(m.tinh(du_an, &vao))
}
