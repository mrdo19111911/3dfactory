//! Lọc GẦN theo từng khớp (tối ưu tốc độ TOC-2.7/3.8; KHÔNG đổi kết quả, trùng từng bit).
//!
//! Trong `MotKhop::chay`, đường thường (đuôi không lấn) chỉ cần biết "có hình nào lấn mặt cầu S (tâm đầu
//! khớp, bán kính l0) không", và `day_doan` bỏ qua (`continue`) mọi hình có khoảng cách tới giữa đoạn >
//! l0/2 + r_cham. Hình có `kc(đầu, lõi) − R > l0 + r_cham` (thêm lề) chắc chắn thuộc cả hai loại đó → bỏ
//! khỏi danh sách cũng không đổi một bit nào (bỏ hình không lấn không đổi kết luận ngưỡng của `min`, và hình
//! bị `continue` không có tác dụng phụ). Ca lấn (hiếm) dùng danh sách rộng hơn (`chon_rong`, xem
//! `va_cham_gan`).
//!
//! Phép thử rẻ, không rẽ nhánh: bình phương khoảng cách tới lõi (nghịch đảo |ab|² tính sẵn mỗi chuỗi) so với
//! bình phương ngưỡng, lề tương đối 1e-9 và tuyệt đối 1e-6 m cho sai số làm tròn; NaN → giữ hình. Dữ liệu
//! SoA trên ngăn xếp, mỗi lượt 2 hình (`simd2::xa_hai`), ra mặt nạ bit rồi gom theo thứ tự. Không cấp phát; quá `TRAN_GAN` hình → `false` (nơi gọi dùng đường cũ).

use crate::kieu::{DVec3, VaChamTheGioi};
use crate::simd2::xa_hai;
use xuong_kieu::kieu::HinhVaCham;

/// Số hình ứng viên tối đa mỗi chuỗi (bội của 2).
pub(crate) const TRAN_GAN: usize = 128;
/// Lề tuyệt đối/tương đối (m) cho sai số làm tròn.
const LE_GAN: f64 = 1e-6;

/// Dữ liệu SoA của các hình ứng viên (mỗi mảng dư một ô để đọc theo cặp).
pub(crate) struct SoA {
    /// Điểm a của lõi, vectơ ab = b − a (cầu: 0), 1/|ab|² (cầu: 0), bán kính R, khoảng cách gốc.
    pub(crate) a: [[f64; TRAN_GAN]; 3],
    pub(crate) ab: [[f64; TRAN_GAN]; 3],
    pub(crate) nd: [f64; TRAN_GAN],
    pub(crate) r: [f64; TRAN_GAN],
    pub(crate) goc: [f64; TRAN_GAN],
}

/// Bộ nhớ của lọc gần cho MỘT chuỗi (dùng lại qua các chuỗi bằng `bat_dau`).
pub(crate) struct LocGan {
    /// Chỉ số hình (vào `VaChamTheGioi::hinh`), theo đúng thứ tự danh sách gốc.
    ds: [u32; TRAN_GAN],
    soa: SoA,
    ra: [u32; TRAN_GAN],
    /// Số phần tử của `ra` đang dùng.
    m: usize,
    n: usize,
    tran: bool,
}

/// Ngưỡng khoảng cách tới mặt hình của một khớp (có lề).
fn nguong(l0: f64, r_cham: f64) -> f64 {
    (l0 + r_cham) * (1.0 + LE_GAN) + LE_GAN
}

impl LocGan {
    pub(crate) fn moi() -> Self {
        let z = [0.0; TRAN_GAN];
        let soa = SoA { a: [z; 3], ab: [z; 3], nd: z, r: z, goc: z };
        LocGan { ds: [0; TRAN_GAN], soa, ra: [0; TRAN_GAN], m: 0, n: 0, tran: false }
    }

    /// Bắt đầu một chuỗi mới (xoá ứng viên).
    pub(crate) fn bat_dau(&mut self) {
        (self.n, self.tran) = (0, false);
    }

    /// Bắt đầu chuỗi mới với ứng viên = mọi hình của các nhóm `nhom` (đúng thứ tự `hinh_nhom`).
    pub(crate) fn nap_nhom(&mut self, vc: &VaChamTheGioi, nhom: &[u32]) {
        self.bat_dau();
        for &g in nhom {
            for &i in vc.nhom.get(g as usize).map_or(&[][..], |v| v.as_slice()) {
                if let Some(h) = vc.hinh.get(i as usize) {
                    self.them(i, f64::NEG_INFINITY, h);
                }
            }
        }
    }

    /// Thêm hình ứng viên `h` (chỉ số `i`, theo thứ tự danh sách gốc); `goc` cho lọc tầm với.
    pub(crate) fn them(&mut self, i: u32, goc: f64, h: &HinhVaCham) {
        let k = self.n;
        if k == TRAN_GAN {
            self.tran = true;
            return;
        }
        let (a, b, r) = match h {
            HinhVaCham::Cau(c) => (c.tam.as_dvec3(), c.tam.as_dvec3(), c.r as f64),
            HinhVaCham::VienNang(v) => (v.a.as_dvec3(), v.b.as_dvec3(), v.r as f64),
        };
        let ab = b - a;
        let l2 = ab.length_squared();
        let s = &mut self.soa;
        for t in 0..3 {
            (s.a[t][k], s.ab[t][k]) = (a[t], ab[t]);
        }
        (s.r[k], s.goc[k]) = (r, goc);
        s.nd[k] = if l2 > 0.0 { 1.0 / l2 } else { 0.0 };
        self.ds[k] = i;
        self.n += 1;
    }

    /// Danh sách đã chọn gần nhất (`chon` / `chon_rong`).
    #[inline]
    pub(crate) fn ds(&self) -> &[u32] {
        &self.ra[..self.m]
    }

    /// Chọn danh sách con (giữ thứ tự, đọc bằng `ds`) các hình có `goc` ≤ `gioi_han` và CÓ THỂ chạm S (đầu
    /// `dau`, bán kính `l0`) với bán kính chạm `r_cham`. false = không lọc được (tràn mảng).
    #[inline]
    pub(crate) fn chon(&mut self, dau: DVec3, l0: f64, r_cham: f64, gioi_han: f64) -> bool {
        if self.tran {
            return false;
        }
        self.chon_rong(dau, l0, r_cham, gioi_han);
        true
    }

    /// Như `chon` (gọi sau `chon` đã trả true), với bán kính `l0` tuỳ ý (đường lấn dùng `l0` lớn hơn).
    #[inline]
    pub(crate) fn chon_rong(&mut self, dau: DVec3, l0: f64, r_cham: f64, gioi_han: f64) {
        let n = self.n.min(TRAN_GAN);
        let ng = nguong(l0, r_cham);
        self.m = 0;
        let mut k = 0;
        while k < n {
            // Bit 1 = bỏ (xa hoặc ngoài tầm với); ô thứ hai ngoài `n` bị bỏ qua khi gom.
            let bo = xa_hai(&self.soa, k, dau, ng, gioi_han);
            for l in 0..2.min(n - k) {
                if bo & (1 << l) == 0 {
                    self.ra[self.m] = self.ds[k + l];
                    self.m += 1;
                }
            }
            k += 2;
        }
    }
}
