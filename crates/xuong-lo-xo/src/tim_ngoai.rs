//! Tìm điểm NGOÀI mọi collider trên mặt cầu S (tâm `dau`, bán kính `l0`) khi đẩy lặp không thoát — ca
//! collider CHỒNG nhau (hợp không lồi: đầu + cổ + vai). Dùng bởi `va_cham_khop` (TOC-2.4). Toàn bộ f64.
//!
//! Thuật toán (mọi vòng lặp có trần cố định, tất định, không cấp phát):
//! 0. Lọc một lần các hình CHẠM được S (|đầu − lõi| − l0 < R), giữ trên ngăn xếp — mọi phép đo sau chỉ
//!    duyệt các hình này. Loại nhanh: có hình mà `kc(đầu, lõi) + l0 < R` (R = r + r_cham) → cả S nằm trong (hàm khoảng cách
//!    1-Lipschitz) → bất khả ngay.
//! 1. Lần lượt thử các điểm xuất phát, mỗi điểm TINH CHỈNH: lặp ≤ `LUOT_CHIEU` lần chiếu điểm ra khỏi chỏm
//!    cầu (S ∩ quả cầu (lõi gần nhất, R)) của hình đang lấn nhiều nhất, dọc đường tròn lớn — giữ trên S.
//!    Thứ tự: điểm đích; hướng tránh xa từng hình; các điểm trên đường biên chỏm của từng lõi (tâm cầu; hai
//!    mút + điểm gần đầu của viên nang); `SO_FIB` hướng Fibonacci. Dừng ở điểm ngoài đầu tiên.
//! 2. Có điểm ngoài → chia đôi cung giữa điểm đích (trong) và nó, giữ đầu mút ngoài: về gần biên phía
//!    điểm đích. Không có → leo dốc (tìm mẫu, bước giảm nửa) từ điểm hở lớn nhất đã gặp; vẫn lấn → trả nó,
//!    cờ bất khả. Hình học f64 (lõi gần, chiếu khỏi chỏm, Fibonacci) ở `hinh_hoc`.

use crate::hinh_hoc::{chieu_khoi, fibonacci, hinh_nhom, ho_tren, loi_gan, LE};
use crate::kieu::VaChamTheGioi;
use crate::phu_cau::{chom, phu_kin, TRAN_BONG};
use xuong_kieu::kieu::{DVec3, HinhVaCham};

/// Dung sai "đã ở ngoài" (m) khi tìm; kiểm chấp nhận −1e-5, ở đây chặt hơn để dư chỗ làm tròn.
pub(crate) const DUNG_SAI_D: f64 = 1e-6;
const LUOT_CHIEU: usize = 5;
const SO_VONG: usize = 12;
const SO_FIB: usize = 64;
/// Số hình CHẠM được S giữ trong mảng trên ngăn xếp; nhiều hơn → dùng cả nhóm (đúng, chậm hơn).
const TRAN_LOC: usize = 32;
/// Số bóng đều trên trục mỗi viên nang khi kiểm phủ kín.
const BONG_VN: usize = 5;

/// Bài toán một khớp: S và các hình có thể lấn vào S (lọc một lần: |đầu − lõi| − l0 < R).
pub(crate) struct BaiToan<'a> {
    pub(crate) dau: DVec3,
    pub(crate) l0: f64,
    pub(crate) r_cham: f64,
    pub(crate) vc: &'a VaChamTheGioi,
    pub(crate) nhom: &'a [u32],
    ds: [Option<&'a HinhVaCham>; TRAN_LOC],
    n: usize,
    tran: bool,
    /// Có hình chứa trọn S (|đầu − lõi| + l0 < R): bất khả ngay; kèm hướng xa nhất của hình đó.
    trong_tron: Option<DVec3>,
}

impl<'a> BaiToan<'a> {
    pub(crate) fn moi(dau: DVec3, l0: f64, r_cham: f64, vc: &'a VaChamTheGioi, nhom: &'a [u32]) -> Self {
        Self::moi_tren(dau, l0, r_cham, vc, nhom, hinh_nhom(vc, nhom))
    }

    /// Như `moi` nhưng lọc trên dãy `hinh` (danh sách con của `nhom` giữ thứ tự, chứa MỌI hình có
    /// |đầu − lõi| − l0 < R — khi đó kết quả trùng `moi`); tràn mảng → dùng cả `nhom` như `moi`.
    pub(crate) fn moi_tren(dau: DVec3, l0: f64, r_cham: f64, vc: &'a VaChamTheGioi, nhom: &'a [u32], hinh: impl Iterator<Item = &'a HinhVaCham>) -> Self {
        let mut bt = BaiToan { dau, l0, r_cham, vc, nhom, ds: [None; TRAN_LOC], n: 0, tran: false, trong_tron: None };
        for h in hinh {
            let (q, r) = loi_gan(dau, h);
            let (d, rr) = ((dau - q).length(), r + r_cham);
            if d + l0 < rr - DUNG_SAI_D && bt.trong_tron.is_none() {
                bt.trong_tron = Some(-(q - dau).try_normalize().unwrap_or(DVec3::Y));
            }
            if d - l0 < rr {
                if bt.n == TRAN_LOC {
                    bt.tran = true;
                } else {
                    bt.ds[bt.n] = Some(h);
                    bt.n += 1;
                }
            }
        }
        if bt.tran {
            bt.n = 0;
        }
        bt
    }

    /// Có hình chứa trọn S (bất khả chắc chắn).
    pub(crate) fn trong_tron(&self) -> bool {
        self.trong_tron.is_some()
    }

    /// Các hình cần xét (đã lọc; tràn mảng → cả nhóm).
    fn hinh(&self) -> impl Iterator<Item = &'a HinhVaCham> + '_ {
        let nhom: &'a [u32] = if self.tran { self.nhom } else { &[] };
        self.ds[..self.n].iter().flatten().copied().chain(hinh_nhom(self.vc, nhom))
    }

    pub(crate) fn ho(&self, u: DVec3) -> (f64, Option<(DVec3, f64)>) {
        ho_tren(self.dau + u * self.l0, self.r_cham, self.hinh())
    }

    /// Tinh chỉnh từ `u`: trả Some(hướng ngoài) nếu thoát; luôn cập nhật `tot` (hướng, hở lớn nhất).
    fn tinh_chinh(&self, mut u: DVec3, tot: &mut (DVec3, f64)) -> Option<DVec3> {
        for _ in 0..=LUOT_CHIEU {
            let (g, hinh) = self.ho(u);
            if g > tot.1 {
                *tot = (u, g);
            }
            if g >= -DUNG_SAI_D {
                return Some(u);
            }
            let (q, rr) = hinh?;
            u = chieu_khoi(self.dau, self.l0, u, q, rr);
        }
        None
    }

    /// Chỏm trên S của các bóng NẰM TRONG collider (bán kính R − 2·dung sai): tâm cầu; với viên nang,
    /// `BONG_VN` điểm đều trên trục + điểm trục gần đầu. Phủ kín bởi chúng ⇒ mọi điểm lấn > dung sai.
    fn chom_bong(&self) -> ([(DVec3, f64); TRAN_BONG], usize) {
        let mut ra = [(DVec3::ZERO, 0.0); TRAN_BONG];
        let mut n = 0;
        let mut them = |q: DVec3, r: f64| {
            if n < TRAN_BONG {
                if let Some(c) = chom(self.dau, self.l0, q, r + self.r_cham - 2.0 * DUNG_SAI_D) {
                    ra[n] = c;
                    n += 1;
                }
            }
        };
        for h in self.hinh() {
            match h {
                HinhVaCham::Cau(c) => them(c.tam.as_dvec3(), c.r as f64),
                HinhVaCham::VienNang(v) => {
                    let (a, b) = (v.a.as_dvec3(), v.b.as_dvec3());
                    (0..BONG_VN).for_each(|k| them(a.lerp(b, k as f64 / (BONG_VN - 1) as f64), v.r as f64));
                    them(loi_gan(self.dau, h).0, v.r as f64);
                }
            }
        }
        (ra, n)
    }

    /// Thử các điểm trên đường biên chỏm của quả cầu (q, rr) (lệch ra ngoài `LE`).
    fn thu_vong(&self, q: DVec3, rr: f64, tot: &mut (DVec3, f64)) -> Option<DVec3> {
        let v = q - self.dau;
        let d = v.length();
        let rr = rr + 2.0 * LE;
        let c = (self.l0 * self.l0 + d * d - rr * rr) / (2.0 * self.l0 * d);
        if d < 1e-12 || !(-1.0..1.0).contains(&c) {
            return None;
        }
        let w = v / d;
        let (e1, e2) = w.any_orthonormal_pair();
        let s = (1.0 - c * c).sqrt();
        (0..SO_VONG).find_map(|i| {
            let (sp, cp) = (std::f64::consts::TAU * i as f64 / SO_VONG as f64).sin_cos();
            self.tinh_chinh(w * c + (e1 * cp + e2 * sp) * s, tot)
        })
    }

    /// Bước 0 + 1: hướng ngoài đầu tiên tìm được (None nếu bất khả), `tot` = điểm hở lớn nhất đã gặp.
    fn tim(&self, tot: &mut (DVec3, f64)) -> Option<DVec3> {
        if let Some(u) = self.trong_tron {
            *tot = (u, self.ho(u).0);
            return None;
        }
        let (chom, n) = self.chom_bong();
        let mut thay = None;
        let kin = phu_kin(&chom[..n], |u, khe| {
            if khe {
                thay = self.tinh_chinh(u, tot);
            } else {
                let g = self.ho(u).0;
                *tot = if g > tot.1 { (u, g) } else { *tot };
            }
            thay.is_some()
        });
        if thay.is_some() || kin {
            return thay;
        }
        for h in self.hinh() {
            let w = (loi_gan(self.dau, h).0 - self.dau).try_normalize().unwrap_or(DVec3::Y);
            if let Some(u) = self.tinh_chinh(-w, tot) {
                return Some(u);
            }
        }
        for h in self.hinh() {
            let (q, r) = loi_gan(self.dau, h);
            let r = r + self.r_cham;
            let mut loi = [Some(q), None, None];
            if let HinhVaCham::VienNang(v) = h {
                loi[1] = Some(v.a.as_dvec3());
                loi[2] = Some(v.b.as_dvec3());
            }
            if let Some(u) = loi.iter().flatten().find_map(|&p| self.thu_vong(p, r, tot)) {
                return Some(u);
            }
        }
        (0..SO_FIB).find_map(|i| self.tinh_chinh(fibonacci(i, SO_FIB), tot))
    }


    /// Lời giải: (điểm trên S, bất khả). `dich` = điểm lấn trên S (hướng mong muốn).
    pub(crate) fn giai(&self, dich: DVec3) -> (DVec3, bool) {
        let u_dich = (dich - self.dau).try_normalize().unwrap_or(DVec3::Y);
        let mut tot = (u_dich, f64::NEG_INFINITY);
        // Ca thường gặp: chiếu từ điểm đích ra khỏi chỏm dọc đường tròn lớn — đã là điểm biên gần đích.
        if self.trong_tron.is_none() {
            if let Some(u) = self.tinh_chinh(u_dich, &mut tot) {
                return (self.dau + u * self.l0, false);
            }
        }
        let u = match self.tim(&mut tot) {
            Some(u) => u,
            None => {
                self.leo(&mut tot);
                if tot.1 < -DUNG_SAI_D {
                    return (self.dau + tot.0 * self.l0, true);
                }
                tot.0
            }
        };
        let u = if self.ho(u_dich).0 < -DUNG_SAI_D { self.chia_doi(u_dich, u) } else { u };
        (self.dau + u * self.l0, false)
    }
}
