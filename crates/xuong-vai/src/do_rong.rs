//! Chạy + đo mô phỏng mảnh rộng trên chu kỳ đi bộ GIẢ (VAI-3.3): mỗi khung đặt tư thế (`DiBoGia::tu_the`),
//! biến đổi lưới thân nghỉ theo hông, bước vải (collider lấy đúng thời điểm từng bước con), rồi đo xuyên viên nang (proxy và lưới đẹp), giãn, NaN.
//! Thời gian chỉ tính phần bước. Đo xuyên O(n · số hình) mỗi khung.

use crate::kieu::{Manh, TruongKc, Vec3};
use crate::kieu_rong::{BoMoPhongRong, DiBoGia, SoDoRong};
use std::time::Instant;
use xuong_kieu::kieu::{bam_f32, HinhVaCham};
use xuong_va_cham::the_gioi::kc_hinh;

/// Ngưỡng xuyên đếm (mét).
pub const NGUONG_XUYEN: f32 = 0.001;

/// Dời mọi đỉnh về hệ cục bộ gốc `goc` (p − goc).
pub fn doi_goc(dinh: &[Vec3], goc: Vec3) -> Vec<Vec3> {
    dinh.iter().map(|&p| p - goc).collect()
}

/// Mảnh dời về gốc `goc`.
pub fn manh_doi_goc(m: &Manh, goc: Vec3) -> Manh {
    Manh { dinh: doi_goc(&m.dinh, goc), ..m.clone() }
}

/// (xuyên max mm, số đỉnh xuyên > `NGUONG_XUYEN`). Kc không hữu hạn → NaN (không che).
pub fn do_xuyen_kc(x: &[Vec3], vc: &dyn TruongKc) -> (f32, u32) {
    let (mut m, mut n) = (0.0f32, 0u32);
    for &p in x {
        let d = vc.kc(p).0;
        if !d.is_finite() {
            return (f32::NAN, n);
        }
        m = m.max(-d);
        n += (-d > NGUONG_XUYEN) as u32;
    }
    (m * 1000.0, n)
}

/// Bản đứng yên của chu kỳ (mọi biên độ 0) — dùng để lắng.
pub fn dung_yen(d: &DiBoGia) -> DiBoGia {
    DiBoGia { bien_dui: 0.0, lac_ngang: 0.0, nhun: 0.0, xoay: 0.0, ..*d }
}

/// Chạy `so_khung` khung bước `dt` từ thời điểm `t0` (khung k dùng tư thế t0 + (k+1)·dt). `than_nghi`/`tam_than`
/// = lưới thân nghỉ ở hệ cục bộ (cùng topology lúc khởi tạo `bo`). `do_dep` = đo cả lưới đẹp mỗi khung.
/// Gặp lỗi bộ giải / NaN → dừng, `nan = true`.
#[allow(clippy::too_many_arguments)]
pub fn chay_di_bo(
    bo: &mut BoMoPhongRong,
    than_nghi: &[Vec3],
    tam_than: &[[u32; 3]],
    di: &DiBoGia,
    so_khung: u32,
    dt: f32,
    t0: f32,
    do_dep: bool,
) -> SoDoRong {
    let mut s = SoDoRong::default();
    let mut than = than_nghi.to_vec();
    let mut truoc = bo.mp.vai.x.clone();
    let mut ns = 0u128;
    for k in 0..so_khung {
        let (t_dau, tt) = (t0 + k as f32 * dt, di.tu_the(t0 + (k + 1) as f32 * dt));
        than.iter_mut().zip(than_nghi).for_each(|(q, &p)| *q = tt.hong.transform_point3(p));
        truoc.copy_from_slice(&bo.mp.vai.x);
        let bd = Instant::now();
        let kq = bo.buoc_theo(&than, tam_than, |a| di.tu_the(t_dau + a * dt).vc, dt);
        ns += bd.elapsed().as_nanos();
        s.so_khung = k + 1;
        let sv = xuong_pbd::so_do::do_vai(&bo.mp.vai, &bo.mp.keo, bo.mp.ts.trong_luc);
        if kq.is_err() || sv.nan {
            s.nan = true;
            break;
        }
        s.gian_max = s.gian_max.max(sv.gian_max);
        let (m, n) = do_xuyen_kc(&bo.mp.vai.x, &tt.vc);
        (s.xuyen_max_mm, s.so_xuyen_1mm) = (gop_max(s.xuyen_max_mm, m), s.so_xuyen_1mm + n as u64);
        if do_dep {
            let (m, n) = do_xuyen_kc(&bo.dinh_dep(), &tt.vc);
            (s.xuyen_dep_max_mm, s.so_xuyen_dep_1mm) = (gop_max(s.xuyen_dep_max_mm, m), s.so_xuyen_dep_1mm + n as u64);
        }
        s.cham_dui_max = s.cham_dui_max.max(dem_cham(&bo.mp.vai.x, &tt.vc.hinh[1..], 2.0 * bo.mp.ts.day));
        let dich = bo.mp.vai.x.iter().zip(&truoc).map(|(a, b)| (*a - *b).length()).fold(0.0f32, f32::max);
        s.dich_cuoi_mm = dich * 1000.0;
    }
    s.ms_khung = ns as f64 / 1e6 / s.so_khung.max(1) as f64;
    let bit: Vec<f32> = bo.mp.vai.x.iter().flat_map(|p| p.to_array()).collect();
    s.bam = bam_f32(&bit);
    s
}

/// Số đỉnh có kc tới một trong `hinh` < `nguong`.
pub fn dem_cham(x: &[Vec3], hinh: &[HinhVaCham], nguong: f32) -> u32 {
    x.iter().filter(|&&p| hinh.iter().any(|h| kc_hinh(p, h).0 < nguong)).count() as u32
}

/// max giữ NaN (không che).
fn gop_max(a: f32, b: f32) -> f32 {
    if a.is_nan() || b.is_nan() { f32::NAN } else { a.max(b) }
}
