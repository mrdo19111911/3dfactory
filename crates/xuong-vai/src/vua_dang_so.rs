//! Chỉ số chất lượng một mảnh sau vừa dáng (VAI-2.3) để CHỌN giữa hai cách vừa (đường cũ / thổi dần): tỉ số dài cạnh
//! sau / gốc (p99, max; cạnh gốc ≥ 0,1 mm, mỗi cạnh một lần), mẫu mặt dưới da (trọng tâm + 3 trung điểm cạnh có
//! kc < 0: số lượng, độ sâu lớn nhất), xuyên đỉnh lớn nhất. Cùng định nghĩa với `tests/vua_canh.rs`.
//! Luật chọn: cách mới chỉ được nhận khi KHÔNG TỆ HƠN cách cũ ở MỌI chỉ số (trội Pareto yếu) → không chỉ số nào lùi.

use crate::kieu::{TruongKc, Vec3};

/// Chỉ số chất lượng (mét / tỉ số).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ChatLuong {
    pub ti_p99: f32,
    pub ti_max: f32,
    pub mau_lun: u32,
    pub mau_sau: f32,
    pub xuyen: f32,
}

/// Tỉ số cạnh (p99, max) của `sau` so với `goc` — không hỏi trường kc.
pub fn ti_canh(sau: &[Vec3], goc: &[Vec3], tam: &[[u32; 3]]) -> (f32, f32) {
    let mut ti = Vec::with_capacity(tam.len() * 3);
    for t in tam {
        for k in 0..3 {
            let (a, b) = (t[k] as usize, t[(k + 1) % 3] as usize);
            let l0 = goc[a].distance(goc[b]);
            if a < b && l0 >= 1e-4 && l0.is_finite() {
                ti.push(sau[a].distance(sau[b]) / l0);
            }
        }
    }
    ti.retain(|x| x.is_finite());
    ti.sort_by(|a, b| a.total_cmp(b));
    match ti.last() {
        Some(&m) => (ti[((ti.len() - 1) as f32 * 0.99).round() as usize], m),
        None => (0.0, 0.0),
    }
}

/// Mẫu mặt dưới da (số, sâu max) và xuyên đỉnh max.
fn do_kc(sau: &[Vec3], tam: &[[u32; 3]], kc: &dyn TruongKc, c: &mut ChatLuong) {
    for t in tam {
        let [a, b, cc] = t.map(|i| sau[i as usize]);
        for m in [(a + b + cc) / 3.0, (a + b) * 0.5, (b + cc) * 0.5, (cc + a) * 0.5] {
            let d = kc.kc(m).0;
            if d < 0.0 {
                c.mau_lun += 1;
                c.mau_sau = c.mau_sau.max(-d);
            }
        }
    }
    c.xuyen = sau.iter().filter(|p| p.is_finite()).map(|&p| -kc.kc(p).0).fold(0.0f32, f32::max);
}

/// Đo đủ chỉ số của `sau` so với `goc` (cùng chỉ số đỉnh, cùng tam giác).
pub fn chat_luong(sau: &[Vec3], goc: &[Vec3], tam: &[[u32; 3]], kc: &dyn TruongKc) -> ChatLuong {
    let (ti_p99, ti_max) = ti_canh(sau, goc, tam);
    let mut c = ChatLuong { ti_p99, ti_max, ..Default::default() };
    do_kc(sau, tam, kc, &mut c);
    c
}

/// `moi` không tệ hơn `cu` ở mọi chỉ số. Đo tỉ số cạnh trước (không hỏi trường); tệ hơn → dừng sớm.
pub fn moi_khong_te_hon(moi: &[Vec3], cu: &[Vec3], goc: &[Vec3], tam: &[[u32; 3]], kc: &dyn TruongKc) -> bool {
    let (a, b) = (ti_canh(moi, goc, tam), ti_canh(cu, goc, tam));
    if a.0 > b.0 || a.1 > b.1 {
        return false;
    }
    khong_te_hon(&chat_luong(moi, goc, tam, kc), &chat_luong(cu, goc, tam, kc))
}

/// `a` không tệ hơn `b` ở mọi chỉ số.
pub fn khong_te_hon(a: &ChatLuong, b: &ChatLuong) -> bool {
    a.ti_p99 <= b.ti_p99 && a.ti_max <= b.ti_max && a.mau_lun <= b.mau_lun && a.mau_sau <= b.mau_sau && a.xuyen <= b.xuyen
}
