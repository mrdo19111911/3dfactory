//! KHÔNG DÙNG (thử lượt 4, 2026-12-16, đã bỏ: xem `chan_doan_hong_hinh_2026-12-15.md` mục 10). Không nằm trong `lib.rs`.
//! Vừa dáng mảnh Cung/Rong ở dáng nghỉ KHÔNG xé lưới (2026-12-16, `ke_hoach/bao_cao/chan_doan_hong_hinh_2026-12-15.md`
//! mục 10). Đo trước đó: đường cũ dời TỪNG ĐỈNH (co/nở một chiều + đẩy chốt + thoát khe) làm giày công sở 324 cạnh
//! giãn > 2× (cạnh dài nhất 17,5×), váy 133.
//! - Cung: chỉ biến đổi CỨNG theo từng ĐẢO liên thông (kề lan: gộp đỉnh trùng chỗ ở đường may UV) bằng
//!   `cung_day::day_khoi` (khớp hình cứng rồi tịnh tiến) tới khe `khoang` — không đỉnh nào dời riêng.
//! - Rong: chạy đường cũ, rồi làm TRƠN trường dời (`tron_vec`, bán kính `ThamSoVua::ban_kinh_tron`); đỉnh nào sau làm
//!   trơn nằm TRONG thân (kc < 0) thì lấy lại vị trí của đường cũ (không để xuyên mới).
//! Tất định, tuần tự.

use crate::cung_day::day_khoi;
use crate::kieu::{TruongKc, Vec3};
use crate::vua_dang_tron::{canh_trung_binh, tham_so_tron, tron_vec, KeDinh};

/// Các đảo liên thông theo `ke` (chỉ số đỉnh, thứ tự tất định theo đỉnh nhỏ nhất).
pub fn dao(ke: &KeDinh, n: usize) -> Vec<Vec<usize>> {
    let mut da = vec![false; n];
    let mut ra = Vec::new();
    for s in 0..n {
        if da[s] {
            continue;
        }
        let (mut d, mut i) = (vec![s], 0);
        da[s] = true;
        while i < d.len() {
            for &w in ke.cua(d[i]) {
                if !std::mem::replace(&mut da[w as usize], true) {
                    d.push(w as usize);
                }
            }
            i += 1;
        }
        ra.push(d);
    }
    ra
}

/// Đẩy cứng từng đảo của `dinh` ra khỏi thân tới khe `khoang`. Trả số đảo đã dời.
pub fn vua_cung(dinh: &mut [Vec3], kl: &KeDinh, kc: &dyn TruongKc, khoang: f32) -> u32 {
    let mut so = 0;
    for d in dao(kl, dinh.len()) {
        let mut x: Vec<Vec3> = d.iter().map(|&i| dinh[i]).collect();
        if x.iter().any(|p| !p.is_finite()) {
            continue;
        }
        let kq = day_khoi(&mut x, kc, khoang);
        so += (kq.doi_max > 0.0) as u32;
        d.iter().zip(&x).for_each(|(&i, p)| dinh[i] = *p);
    }
    so
}

/// Làm trơn trường dời `dinh − goc` của mảnh Rong; đỉnh trơn rơi vào trong thân giữ vị trí cũ. Trả số đỉnh giữ cũ.
pub fn tron_rong(dinh: &mut [Vec3], goc: &[Vec3], kl: &KeDinh, kc: &dyn TruongKc, ban_kinh: f32, buoc_max: u32) -> u32 {
    let n = dinh.len();
    if n == 0 {
        return 0;
    }
    let u0: Vec<Vec3> = dinh.iter().zip(goc).map(|(a, b)| *a - *b).collect();
    let (alpha, buoc) = tham_so_tron(canh_trung_binh(goc, kl), ban_kinh, kl.ke.len() as f32 / n as f32, buoc_max);
    let u = tron_vec(&u0, &vec![1.0; n], kl, alpha, buoc);
    let mut giu = 0;
    for i in 0..n {
        let p = goc[i] + u[i];
        if p.is_finite() && kc.kc(p).0 >= 0.0 {
            dinh[i] = p;
        } else {
            giu += 1;
        }
    }
    giu
}
