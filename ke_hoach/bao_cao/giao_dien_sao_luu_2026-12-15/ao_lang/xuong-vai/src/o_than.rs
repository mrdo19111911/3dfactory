//! Cây hộp bao trên thân cho đẩy áo nhanh (VAI-2.7, `day_ao::DayAoNhanh`). Dựng MỘT lần lúc tạo (chia trung vị
//! trọng tâm theo trục dài, so sánh (toạ độ, chỉ số) → xác định), mỗi khung chỉ KHỚP LẠI hộp từ dưới lên (không
//! sắp, không cấp phát): hộp vị trí + hộp pháp tuyến mỗi nút. Dùng cho:
//! - `o_than_nguy`: đánh dấu tam giác NGUY — có tam giác khác cách ≤ m mà pháp tuyến ngược nhau quá ~96° (nếp gập
//!   LBS tự chồng, hai phần thân áp/xuyên nhau). Duyệt cặp nút, cắt tỉa bằng hộp pháp tuyến (mặt cong trơn, cạnh
//!   lồi 90° không nguy).
//! - `o_than_gan`: `an_toan(p, d)` = không tam giác nguy nào trong bán kính d của p (thường chỉ kiểm gốc);
//!   `gan_nhat(p, r)` = tam giác gần nhất CHÍNH XÁC (cho số ít đỉnh gần vùng nguy).

use crate::kieu::Vec3;
use crate::mat_tam::MatTam;

/// Trọng số pháp tuyến (mét) khi chia nút lúc dựng.
pub const HE_SO_PHAP: f32 = 0.05;
/// Số tam giác tối đa mỗi lá.
pub const LA_TOI_DA: usize = 4;

/// Nút cây: `so > 0` → lá chứa `la[con..con + so]`; `so = 0` → hai con `con`, `con + 1` (luôn sau cha).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NutCay {
    pub lo: Vec3,
    pub hi: Vec3,
    /// Hộp pháp tuyến (bỏ tam giác suy biến; không có → 0).
    pub n_lo: Vec3,
    pub n_hi: Vec3,
    pub con: u32,
    pub so: u32,
}

/// Cây hộp bao thân (dựng một lần, khớp lại mỗi khung).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OThan {
    pub(crate) nut: Vec<NutCay>,
    /// Chỉ số tam giác theo thứ tự lá.
    pub(crate) la: Vec<u32>,
    pub(crate) co_cay: bool,
    /// Tam giác / nút nguy ở khung này: = `tem`.
    pub(crate) tam_nguy: Vec<u32>,
    pub(crate) nut_nguy: Vec<u32>,
    pub(crate) tem: u32,
    pub(crate) co_nguy: bool,
    /// Hộp LÚC DỰNG của mỗi nút; (trọng tâm, bán kính bao) lúc dựng của mỗi tam giác (nhận ra phần thân xa nhau lúc
    /// dựng mà nay sát nhau).
    pub(crate) nghi_hop: Vec<(Vec3, Vec3)>,
    pub(crate) nghi_tam: Vec<(Vec3, f32)>,
    /// Lưới ô thô đánh dấu hộp lá nguy (lọc nhanh cho `an_toan`): gốc, cạnh ô tầng 0, kích thước, tem mỗi tầng.
    pub(crate) o_goc: Vec3,
    pub(crate) o_canh: f32,
    pub(crate) o_kich: [i32; 3],
    pub(crate) o_nguy: [Vec<u32>; SO_TANG_O],
}

/// Số tầng lưới ô thô (tầng ℓ cạnh c·2^ℓ).
pub const SO_TANG_O: usize = 4;

/// Khoảng cách² từ p tới hộp.
#[inline]
pub(crate) fn kc2_hop(p: Vec3, lo: Vec3, hi: Vec3) -> f32 {
    (lo - p).max(p - hi).max(Vec3::ZERO).length_squared()
}

impl OThan {
    /// Dựng cây từ thân lúc tạo: chia trung vị theo trục dài nhất của điểm 6 chiều (trọng tâm, `HE_SO_PHAP` ·
    /// pháp tuyến) — nút gom tam giác gần nhau VÀ cùng hướng, để hộp pháp tuyến hẹp sớm (cắt tỉa `danh_dau_nguy`).
    pub fn moi(dinh: &[Vec3], tam: &[[u32; 3]]) -> OThan {
        let diem: Vec<[f32; 6]> = tam
            .iter()
            .map(|t| {
                let [a, b, c] = t.map(|i| dinh[i as usize]);
                let (o, n) = ((a + b + c) / 3.0, (b - a).cross(c - a).normalize_or_zero() * HE_SO_PHAP);
                [o.x, o.y, o.z, n.x, n.y, n.z]
            })
            .collect();
        let mut c = OThan { la: (0..tam.len() as u32).collect(), ..Default::default() };
        if tam.is_empty() {
            return c;
        }
        c.nut.push(NutCay { con: 0, so: tam.len() as u32, ..Default::default() });
        let mut ngan = vec![0usize];
        while let Some(i) = ngan.pop() {
            let (dau, so) = (c.nut[i].con as usize, c.nut[i].so as usize);
            if so <= LA_TOI_DA {
                continue;
            }
            let ds = &mut c.la[dau..dau + so];
            let mut rong = [0.0f32; 6];
            for (k, r) in rong.iter_mut().enumerate() {
                let (lo, hi) = ds.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(l, h), &t| (l.min(diem[t as usize][k]), h.max(diem[t as usize][k])));
                *r = hi - lo;
            }
            let truc = (0..6).fold(0, |m, k| if rong[k] > rong[m] { k } else { m });
            ds.sort_unstable_by(|&a, &b| diem[a as usize][truc].total_cmp(&diem[b as usize][truc]).then(a.cmp(&b)));
            let giua = so / 2;
            let con = c.nut.len() as u32;
            c.nut.push(NutCay { con: dau as u32, so: giua as u32, ..Default::default() });
            c.nut.push(NutCay { con: (dau + giua) as u32, so: (so - giua) as u32, ..Default::default() });
            (c.nut[i].con, c.nut[i].so) = (con, 0);
            ngan.extend([con as usize + 1, con as usize]);
        }
        c.dung_nghi(dinh, tam);
        c
    }

    /// Hộp lúc dựng mỗi nút (từ dưới lên) + trọng tâm/bán kính lúc dựng mỗi tam giác.
    fn dung_nghi(&mut self, dinh: &[Vec3], tam: &[[u32; 3]]) {
        self.nghi_tam = tam.iter().map(|t| {
            let [a, b, c] = t.map(|i| dinh[i as usize]);
            let o = (a + b + c) / 3.0;
            (o, (a - o).length().max((b - o).length()).max((c - o).length()))
        }).collect();
        self.nghi_hop = vec![(Vec3::INFINITY, Vec3::NEG_INFINITY); self.nut.len()];
        for i in (0..self.nut.len()).rev() {
            let n = self.nut[i];
            self.nghi_hop[i] = if n.so > 0 {
                self.la[n.con as usize..(n.con + n.so) as usize].iter().flat_map(|&t| tam[t as usize])
                    .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(l, h), v| (l.min(dinh[v as usize]), h.max(dinh[v as usize])))
            } else {
                let ((a0, a1), (b0, b1)) = (self.nghi_hop[n.con as usize], self.nghi_hop[n.con as usize + 1]);
                (a0.min(b0), a1.max(b1))
            };
        }
    }

    /// Khớp lại hộp vị trí + hộp pháp tuyến cho tư thế `dinh` (cùng topology `tam` lúc dựng; `mat` của khung này).
    /// Thân không hữu hạn → không có cây (`an_toan` luôn true, `gan_nhat` None).
    pub fn khop(&mut self, dinh: &[Vec3], tam: &[[u32; 3]], mat: &[MatTam]) {
        for i in (0..self.nut.len()).rev() {
            let n = self.nut[i];
            let (mut lo, mut hi, mut nlo, mut nhi) = (Vec3::INFINITY, Vec3::NEG_INFINITY, Vec3::INFINITY, Vec3::NEG_INFINITY);
            if n.so > 0 {
                for &t in &self.la[n.con as usize..(n.con + n.so) as usize] {
                    let [a, b, c] = tam[t as usize].map(|v| dinh[v as usize]);
                    (lo, hi) = (lo.min(a).min(b).min(c), hi.max(a).max(b).max(c));
                    let m = mat[t as usize].n;
                    if m != Vec3::ZERO {
                        (nlo, nhi) = (nlo.min(m), nhi.max(m));
                    }
                }
                if !(nlo.x <= nhi.x) {
                    (nlo, nhi) = (Vec3::ZERO, Vec3::ZERO);
                }
            } else {
                let (a, b) = (self.nut[n.con as usize], self.nut[n.con as usize + 1]);
                (lo, hi, nlo, nhi) = (a.lo.min(b.lo), a.hi.max(b.hi), a.n_lo.min(b.n_lo), a.n_hi.max(b.n_hi));
            }
            (self.nut[i].lo, self.nut[i].hi, self.nut[i].n_lo, self.nut[i].n_hi) = (lo, hi, nlo, nhi);
        }
        self.co_cay = self.nut.first().is_some_and(|r| (r.hi - r.lo).is_finite());
    }

    /// Lưới ô thô (cạnh 2m) trên hộp gốc: đánh dấu mọi ô (mọi tầng) chạm hộp một lá nguy (sau `danh_dau_nguy`).
    pub(crate) fn ve_o_nguy(&mut self, m: f32) {
        let goc = self.nut[0];
        let c = (2.0 * m).max((goc.hi - goc.lo).max_element() / 256.0).max(1e-6);
        (self.o_goc, self.o_canh) = (goc.lo, c);
        self.o_kich = (((goc.hi - goc.lo) / c).floor() + 1.0).to_array().map(|x| x as i32);
        for l in 0..SO_TANG_O {
            let n: usize = self.o_kich.iter().map(|&k| ((k + (1 << l) - 1) >> l) as usize).product();
            self.o_nguy[l].resize(n, 0);
        }
        for i in 0..self.nut.len() {
            let n = self.nut[i];
            if n.so == 0 || self.nut_nguy[i] != self.tem {
                continue;
            }
            let (a, b) = (self.o_cua(n.lo), self.o_cua(n.hi));
            for l in 0..SO_TANG_O {
                let kl = self.o_kich.map(|k| (k + (1 << l) - 1) >> l);
                for z in (a[2] >> l)..=(b[2] >> l) {
                    for y in (a[1] >> l)..=(b[1] >> l) {
                        for x in (a[0] >> l)..=(b[0] >> l) {
                            self.o_nguy[l][((z * kl[1] + y) * kl[0] + x) as usize] = self.tem;
                        }
                    }
                }
            }
        }
    }

    /// Ô tầng 0 (kẹp vào lưới) chứa điểm.
    pub(crate) fn o_cua(&self, v: Vec3) -> [i32; 3] {
        let f = ((v - self.o_goc) / self.o_canh).floor().to_array();
        [0, 1, 2].map(|i| (f[i] as i32).clamp(0, self.o_kich[i] - 1))
    }
}
