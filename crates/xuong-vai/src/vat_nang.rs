//! VẬT VA CHẠM RẺ ĐI THEO XƯƠNG cho đường nhanh của áo (thay `KcLuoi`/`KcHop` dựng lại mỗi khung).
//!
//! Dựng MỘT lần lúc mặc: `xuong_va_cham::suy_luoi::suy_tu_luoi` (viên nang/cầu bao ≥ 92 % đỉnh da trong 4,9 mm, lồi
//! ≤ 9,7 mm) trên thân NGHỈ với ma trận ĐƠN VỊ → hình ở hệ lưới nghỉ, nên mỗi khung chỉ nhân ma trận DA của xương
//! (cùng phép biến đổi cứng LBS dùng cho xương đó). Chọn xương theo luật chung: xương trội (trọng số ≥ 0,5) của các
//! đỉnh thân nằm trong hộp bao vùng cần (mảnh rộng) nới `BIEN_VUNG`.
//!
//! Truy vấn: lưới ô đều `O_LUOI` dựng lại mỗi khung (O(S + số ô phủ)); mỗi ô giữ các hình có hộp bao nới `BIEN_LUOI`
//! chạm ô → kc(p) ĐÚNG như min qua mọi hình khi kc thật < `BIEN_LUOI`; xa hơn trả giá trị ≥ `BIEN_LUOI` (hoặc
//! `KC_XA`). Mọi ngưỡng của bộ giải/đẩy (≤ 1 cm) nằm trong vùng đúng. Tất định (thứ tự hình cố định).

use crate::kieu::{ThanMac, TruongKc, Vec3};
use std::arch::x86_64::*;
use xuong_kieu::kieu::{BoVaCham, HinhVaCham, Mat4};
use xuong_va_cham::kieu::KC_XA;
use xuong_va_cham::suy_luoi::suy_tu_luoi;
use xuong_va_cham::the_gioi::{hinh_ra_the_gioi, kc_hinh};

/// Lề (m) của hộp bao hình khi xếp vào ô: kc < lề thì đúng tuyệt đối.
pub const BIEN_LUOI: f32 = 0.03;
/// Cạnh ô lưới (m).
pub const O_LUOI: f32 = 0.04;
/// Lề (m) nới hộp bao vùng cần khi chọn xương. ĐO 2026-12-15: 0,15 bỏ sót cẳng chân (gấu váy `vay_xanh_mu` cách gối
/// > 15 cm lúc nghỉ nhưng chạm cẳng chân khi chuyển động) → xuyên 50 mm; 0,5 → 5,9 mm (131 hình, cập nhật 0,14 ms).
pub const BIEN_VUNG: f32 = 0.5;

/// Hình đã ở thế giới, dạng đo nhanh: đoạn a + t·ab (cầu: ab = 0), bán kính r.
#[derive(Clone, Copy, Debug, Default)]
#[repr(C, align(16))]
struct Nhanh {
    a: Vec3,
    nghich_l2: f32,
    ab: Vec3,
    r: f32,
}

impl Nhanh {
    fn tu(h: &HinhVaCham) -> Nhanh {
        let (a, b, r) = match h {
            HinhVaCham::Cau(c) => (c.tam, c.tam, c.r),
            HinhVaCham::VienNang(v) => (v.a, v.b, v.r),
        };
        let l2 = (b - a).length_squared();
        Nhanh { a, ab: b - a, nghich_l2: if l2 > 0.0 { 1.0 / l2 } else { 0.0 }, r }
    }
    fn hop(&self, bien: f32) -> (Vec3, Vec3) {
        let b = self.a + self.ab;
        let e = Vec3::splat(self.r + bien);
        (self.a.min(b) - e, self.a.max(b) + e)
    }
}

/// Hình của `ds` (chỉ số tăng dần) gần p nhất: (khoảng cách, chỉ số), bốn hình một lúc (SSE2); hoà → chỉ số nhỏ.
#[inline]
#[target_feature(enable = "sse2")]
fn gan_nhat(nhanh: &[Nhanh], ds: &[u32], p: Vec3) -> (f32, u32) {
    let p = p.to_array().map(|c| _mm_set1_ps(c));
    let cham = |u: [__m128; 3], v: [__m128; 3]| _mm_add_ps(_mm_add_ps(_mm_mul_ps(u[0], v[0]), _mm_mul_ps(u[1], v[1])), _mm_mul_ps(u[2], v[2]));
    let (mut tot, mut ma) = (_mm_set1_ps(KC_XA), _mm_set1_epi32(-1));
    for k in ds.chunks(4) {
        // Cuối danh sách thiếu thì lặp lại hình cuối.
        let i = [0, 1, 2, 3].map(|j| k[j.min(k.len() - 1)]);
        // SAFETY: `Nhanh` là 8 số thực liền nhau (`repr(C)`), thẳng hàng 16.
        let (mut u, mut v) = (i.map(|i| unsafe { _mm_load_ps((&raw const nhanh[i as usize]).cast()) }), i.map(|i| unsafe { _mm_load_ps((&raw const nhanh[i as usize].ab).cast()) }));
        for m in [&mut u, &mut v] {
            let [a, b, c, d] = m;
            _MM_TRANSPOSE4_PS(a, b, c, d);
        }
        let pa = [0, 1, 2].map(|c| _mm_sub_ps(p[c], u[c]));
        let t = _mm_min_ps(_mm_max_ps(_mm_mul_ps(cham(pa, [v[0], v[1], v[2]]), u[3]), _mm_setzero_ps()), _mm_set1_ps(1.0));
        let q = [0, 1, 2].map(|c| _mm_sub_ps(p[c], _mm_add_ps(u[c], _mm_mul_ps(v[c], t))));
        let d = _mm_sub_ps(_mm_sqrt_ps(cham(q, q)), v[3]);
        let gan = _mm_castps_si128(_mm_cmplt_ps(d, tot));
        let so = _mm_set_epi32(i[3] as i32, i[2] as i32, i[1] as i32, i[0] as i32);
        (tot, ma) = (_mm_min_ps(d, tot), _mm_or_si128(_mm_and_si128(gan, so), _mm_andnot_si128(gan, ma)));
    }
    let (mut d, mut m) = ([0.0f32; 4], [0u32; 4]);
    // SAFETY: hai mảng đích dài đúng 16 byte.
    unsafe { (_mm_storeu_ps(d.as_mut_ptr(), tot), _mm_storeu_si128(m.as_mut_ptr().cast(), ma)) };
    (1..4).fold((d[0], m[0]), |t, j| if (d[j], m[j]) < t { (d[j], m[j]) } else { t })
}

/// Vật va chạm của thân theo xương. `Send + Clone`, không trạng thái toàn cục.
#[derive(Clone, Debug, Default)]
pub struct VatNang {
    /// Hình ở hệ lưới NGHỈ (`xuong` = chỉ số xương; ma trận da đưa ra thế giới).
    pub bo: BoVaCham,
    the_gioi: Vec<HinhVaCham>,
    nhanh: Vec<Nhanh>,
    goc: Vec3,
    n: [i32; 3],
    dau: Vec<u32>,
    ds: Vec<u32>,
}

impl VatNang {
    /// Bọc bộ hình có sẵn (hệ lưới nghỉ). Chưa `cap_nhat` thì đứng ở dáng nghỉ.
    pub fn tu_bo(bo: BoVaCham) -> VatNang {
        let mut v = VatNang { bo, ..Default::default() };
        let mt: Vec<Mat4> = vec![Mat4::IDENTITY; v.bo.hinh.iter().map(xuong_cua).max().map_or(0, |x| x + 1)];
        v.cap_nhat(&mt);
        v
    }

    /// Suy hình cho các xương trội của đỉnh thân trong hộp bao `vung` nới `BIEN_VUNG` (BLOCKING, ~giây; gọi được ở
    /// luồng nền). `vung` rỗng → mọi xương.
    pub fn moi(than: &ThanMac, vung: &[Vec3]) -> VatNang {
        let (lo, hi) = vung.iter().fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |a, p| (a.0.min(*p), a.1.max(*p)));
        let (lo, hi) = (lo - Vec3::splat(BIEN_VUNG), hi + Vec3::splat(BIEN_VUNG));
        let mut co = vec![false; than.khung.xuong.len()];
        for (i, p) in than.dinh.iter().enumerate() {
            if !vung.is_empty() && !(p.cmpge(lo).all() && p.cmple(hi).all()) {
                continue;
            }
            let (xs, ws) = than.da.hang(i);
            if let Some((&x, _)) = xs.iter().zip(ws).find(|x| *x.1 >= 0.5) {
                co[x as usize] = true;
            }
        }
        let ten: Vec<&str> = than.khung.xuong.iter().zip(&co).filter(|x| *x.1).map(|x| x.0.ten.as_str()).collect();
        let mt = vec![Mat4::IDENTITY; than.khung.xuong.len()];
        VatNang::tu_bo(suy_tu_luoi(than.khung, &mt, than.dinh, than.tam, than.da, &ten))
    }

    /// Số hình.
    pub fn so_hinh(&self) -> usize { self.bo.hinh.len() }

    /// Hình ở thế giới của khung gần nhất.
    pub fn hinh(&self) -> &[HinhVaCham] {
        &self.the_gioi
    }

    /// Đầu hình dời xa nhất (m) nếu thân đi từ khung gần nhất sang `mt`.
    pub fn doi_xa(&self, mt: &[Mat4]) -> f32 {
        self.bo.hinh.iter().zip(&self.nhanh).map(|(h, c)| {
            let m = Nhanh::tu(&hinh_ra_the_gioi(h, mt.get(xuong_cua(h)).unwrap_or(&Mat4::IDENTITY)));
            m.a.distance(c.a).max((m.a + m.ab).distance(c.a + c.ab))
        }).fold(0.0, f32::max)
    }

    /// MỘT khung: `mt` = ma trận DA (thế giới khung × nghịch nghỉ) — cùng ma trận của LBS. Không cấp phát khi cỡ
    /// không đổi. O(S + số ô hình phủ).
    pub fn cap_nhat(&mut self, mt: &[Mat4]) {
        self.the_gioi.clear();
        self.the_gioi.extend(self.bo.hinh.iter().map(|h| hinh_ra_the_gioi(h, mt.get(xuong_cua(h)).unwrap_or(&Mat4::IDENTITY))));
        self.nhanh.clear();
        self.nhanh.extend(self.the_gioi.iter().map(Nhanh::tu));
        self.dung_luoi();
    }

    fn dung_luoi(&mut self) {
        let (lo, hi) = self.nhanh.iter().map(|h| h.hop(BIEN_LUOI)).fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |a, b| (a.0.min(b.0), a.1.max(b.1)));
        self.dau.clear();
        self.ds.clear();
        if !(lo.is_finite() && hi.is_finite()) {
            self.n = [0; 3];
            return;
        }
        self.goc = lo;
        let n = ((hi - lo) / O_LUOI).ceil().max(Vec3::ONE);
        self.n = [n.x as i32, n.y as i32, n.z as i32];
        let so_o = self.n.iter().map(|&k| k as usize).product::<usize>();
        self.dau.resize(so_o + 1, 0);
        // Hai lượt: đếm rồi điền (CSR); hình theo thứ tự chỉ số → danh sách mỗi ô tăng dần.
        for lan in 0..2 {
            for (k, h) in self.nhanh.iter().enumerate() {
                let (a, b) = h.hop(BIEN_LUOI);
                let (i0, i1) = (self.o(a), self.o(b));
                for z in i0[2]..=i1[2] {
                    for y in i0[1]..=i1[1] {
                        for x in i0[0]..=i1[0] {
                            let c = self.chi_so([x, y, z]);
                            if lan == 0 {
                                self.dau[c + 1] += 1;
                            } else {
                                let vt = self.dau[c] as usize;
                                self.ds[vt] = k as u32;
                                self.dau[c] += 1;
                            }
                        }
                    }
                }
            }
            if lan == 0 {
                (0..so_o).for_each(|c| self.dau[c + 1] += self.dau[c]);
                self.ds.resize(self.dau[so_o] as usize, 0);
            } else {
                // `dau[c]` đã tiến tới đầu ô c + 1: dời lại.
                (1..=so_o).rev().for_each(|c| self.dau[c] = self.dau[c - 1]);
                self.dau[0] = 0;
            }
        }
    }

    #[inline]
    fn o(&self, p: Vec3) -> [i32; 3] {
        let q = (p - self.goc) / O_LUOI;
        [(q.x as i32).clamp(0, self.n[0] - 1), (q.y as i32).clamp(0, self.n[1] - 1), (q.z as i32).clamp(0, self.n[2] - 1)]
    }

    #[inline]
    fn chi_so(&self, i: [i32; 3]) -> usize {
        ((i[2] * self.n[1] + i[1]) * self.n[0] + i[0]) as usize
    }
}

fn xuong_cua(h: &HinhVaCham) -> usize {
    match h {
        HinhVaCham::Cau(c) => c.xuong as usize,
        HinhVaCham::VienNang(v) => v.xuong as usize,
    }
}

impl TruongKc for VatNang {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        if self.n[0] == 0 || !p.is_finite() {
            return (KC_XA, Vec3::Y);
        }
        // Ép kiểu cắt về 0 = làm tròn xuống khi q ≥ 0 (không gọi `floor` của thư viện C).
        let q = (p - self.goc) / O_LUOI;
        let i = [q.x as i32, q.y as i32, q.z as i32];
        if q.min_element() < 0.0 || (0..3).any(|k| i[k] >= self.n[k]) {
            return (KC_XA, Vec3::Y);
        }
        let c = self.chi_so(i);
        // SAFETY: mọi x86-64 có SSE2.
        let (_, k) = unsafe { gan_nhat(&self.nhanh, &self.ds[self.dau[c] as usize..self.dau[c + 1] as usize], p) };
        self.the_gioi.get(k as usize).map_or((KC_XA, Vec3::Y), |h| kc_hinh(p, h))
    }
    fn lip(&self) -> f32 {
        BIEN_LUOI
    }
    fn song_song(&self) -> Option<&(dyn TruongKc + Sync)> {
        Some(self)
    }
}
