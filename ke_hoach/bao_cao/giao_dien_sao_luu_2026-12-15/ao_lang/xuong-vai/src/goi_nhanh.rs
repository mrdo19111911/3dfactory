//! Hai việc chống KHUNG VỌT của đường nhanh (đo 2026-12-16, `tests/do_ao_nhanh_kb.rs`: khung đầu và mọi khung thả ghim
//! tốn 160–200 ms vì CẢ `xuong_pbd::goi::Goi` của bước nhanh LẪN gói bên trong `BoGiai` dựng lại; 76 ms/lần là
//! `neo_nhieu::dung_neo_nhieu` — neo tầm xa, chỉ bộ giải dùng):
//! 1. `goi_keo`: gói kéo cho giới hạn giãn tính thẳng (cùng thứ tự từ ghim ra như `Goi`: trắc địa `trac_dia_mat` →
//!    sắp → `xen_ke`, cùng w hiệu dụng) mà KHÔNG dựng neo tầm xa / tô màu uốn — ~1–2 ms thay vì ~78 ms.
//! 2. `dung_nen`: dựng `BoGiai` mới cho tập ghim mới ở LUỒNG NỀN bằng một bước con trên bản sao vải (gói + neo được dựng
//!    trong đó), để bước nhanh thay bộ giải sau đúng `KHUNG_CHO_DUNG` khung (chờ cố định → tất định).

use crate::kieu::{RangBuocKeo, RangBuocUon, ThamSoVai, TruongKc, Vai, Vec3};
use std::thread::JoinHandle;
use xuong_pbd::buoc::BoGiai;
use xuong_pbd::kieu::Ghim;
use xuong_pbd::nhan::GoiKeo;
use xuong_pbd::trac_dia_mat::trac_dia_mat;
use xuong_pbd::xen_ke::{xen_ke, XEN_KEO};

/// Số khung chờ bộ giải mới dựng ở luồng nền trước khi áp việc thả ghim (0,1 s ở 60 khung/s; dựng ~80 ms). ĐO 2026-12-16
/// (lượt 7): khi khung chạy liên tục ~8 ms (phép đo, không phải app 60 khung/s) luồng dựng chưa xong → khung thay bộ
/// giải chờ 40–45 ms; 12 khung hết chờ nhưng 6 tư thế xấu đi (váy giãn max 61,5 → 180,9 %) → giữ 6.
pub const KHUNG_CHO_DUNG: u32 = 6;

/// Gói kéo (thứ tự + w hai đầu) như `Goi::cap_nhat` dựng cho `w` (w hiệu dụng: ghim cứng = 0), `g`, bước `dt`.
pub fn goi_keo(w: &[f32], k: &[RangBuocKeo], u: &[RangBuocUon], g: &[Ghim], dt: f32) -> Vec<GoiKeo> {
    let n = w.len();
    let (kc, _) = trac_dia_mat(n, k, u, g);
    let f = |i: u32| kc.get(i as usize).copied().unwrap_or(f64::INFINITY);
    let khoa = |r: &RangBuocKeo| f(r.a).min(f(r.b));
    let mut tt: Vec<u32> = (0..k.len() as u32).collect();
    tt.sort_by(|&p, &q| khoa(&k[p as usize]).total_cmp(&khoa(&k[q as usize])).then(p.cmp(&q)));
    let tt = xen_ke(&tt, |j| [k[j as usize].a, k[j as usize].b, u32::MAX, u32::MAX], XEN_KEO);
    let nk = (dt * dt).recip();
    let hop = |i: u32| (i as usize) < n;
    tt.iter().filter_map(|&j| {
        let r = &k[j as usize];
        if !(hop(r.a) && hop(r.b)) {
            return None;
        }
        let (wa, wb, alpha) = (w[r.a as usize], w[r.b as usize], r.mem * nk);
        let mau = wa + wb + alpha;
        (mau > 0.0 && mau.is_finite()).then(|| GoiKeo { a: r.a, b: r.b, l0: r.l0, wa, wb, alpha, nghich_mau: mau.recip() })
    }).collect()
}

/// Collider rỗng cho bước dựng nền (chỉ cần bộ giải dựng gói).
struct KhongVat;

impl TruongKc for KhongVat {
    fn kc(&self, _p: Vec3) -> (f32, Vec3) {
        (f32::MAX, Vec3::Y)
    }
}

/// Dựng ở luồng nền một `BoGiai` đã có gói cho tập ghim `g` (chạy một bước con trên BẢN SAO `vai`, bỏ kết quả).
pub fn dung_nen(vai: Vai, k: Vec<RangBuocKeo>, u: Vec<RangBuocUon>, g: Vec<Ghim>, ts: ThamSoVai, dt: f32) -> JoinHandle<BoGiai> {
    std::thread::spawn(move || {
        let (mut vai, mut giai) = (vai, BoGiai::default());
        let _ = giai.buoc(&mut vai, &k, &u, &g, &KhongVat, &ts, dt);
        giai
    })
}
