//! Đo "% điểm ảnh da lộ trong vùng áo" (VAI-2.6) bằng bộ dựng ảnh tối giản trên CPU: chiếu trực giao theo
//! `HUONG` cố định, bộ đệm độ sâu f32, không khử mặt sau (để thấy được lỗ thủng nhìn vào mặt trong thân).
//! Mỗi hướng dựng 3 ảnh: (A) thân đã ẩn + áo → nhãn; (B) áo một mình → vùng áo = điểm thấy MẶT NGOÀI áo
//! (mặt ngoài theo hình học `mat_ngoai::co_lat`, không theo chiều quấn tam giác của tệp)
//! (nhìn xiên qua cổ/gấu hở thấy mặt trong áo và da trong khe 5 mm là hình học thật, không phải da xuyên áo;
//! mặt nạ nào cũng không xoá được mà không thủng thân); (C) thân đủ + áo → có phủ.
//! da_lo = điểm trong vùng áo mà A là DA mặt trước của tam giác thân "dưới áo" (`duoi_ao`; da cổ/tay hở
//! ngoài áo nằm trước lưng áo là hợp lệ, không tính); thung = điểm C có phủ mà A là nền hoặc DA mặt sau.
//! Khung ảnh khớp hộp bao của áo (chiếu) + 5 % lề, điểm ảnh vuông. Tuần tự, thứ tự cố định → lặp lại bit.
//! Đây là thước đo trên dữ liệu đưa vào; ảnh mặt nạ màu thật (6 tư thế) do XEM chụp.

use crate::kieu::{SoDoDaLo, Vec3};
use crate::mat_ngoai::co_lat;

/// Hướng nhìn (camera nhìn THEO hướng này): 8 hướng ngang + 4 hướng chéo lên/xuống.
pub const HUONG: [[f32; 3]; 12] = [
    [0.0, 0.0, -1.0], [0.7071, 0.0, -0.7071], [1.0, 0.0, 0.0], [0.7071, 0.0, 0.7071],
    [0.0, 0.0, 1.0], [-0.7071, 0.0, 0.7071], [-1.0, 0.0, 0.0], [-0.7071, 0.0, -0.7071],
    [0.0, -0.6, -0.8], [0.0, 0.6, -0.8], [0.0, -0.6, 0.8], [0.0, 0.6, 0.8],
];

const NEN: u8 = 0;
const DA_TRUOC: u8 = 1;
const DA_SAU: u8 = 2;
const AO: u8 = 3;
const DA_DUOI: u8 = 4;

/// Lưới tam giác mượn.
pub type LuoiMuon<'a> = (&'a [Vec3], &'a [[u32; 3]]);

/// Một khung nhìn: hệ trục chiếu + bộ đệm.
struct Khung {
    u: Vec3,
    v: Vec3,
    d: Vec3,
    goc: [f32; 2],
    co: f32,
    n: usize,
    sau: Vec<f32>,
    nhan: Vec<u8>,
}

impl Khung {
    fn xoa(&mut self) {
        self.sau.fill(f32::INFINITY);
        self.nhan.fill(NEN);
    }

    /// Vẽ tam giác; `nhan` = Some(x) dùng x, None = DA_SAU nếu thấy mặt trong, không thì `da_truoc`. Mặt thấy là
    /// mặt trong ⇔ quay lưng camera theo chiều quấn, đảo khi `lat` (pháp tuyến quấn hướng vào thân, `mat_ngoai`).
    fn ve(&mut self, a: Vec3, b: Vec3, c: Vec3, nhan: Option<u8>, da_truoc: u8, lat: bool) {
        let chieu = |p: Vec3| [(p.dot(self.u) - self.goc[0]) / self.co, (p.dot(self.v) - self.goc[1]) / self.co, p.dot(self.d)];
        let (pa, pb, pc) = (chieu(a), chieu(b), chieu(c));
        let dt = (pb[0] - pa[0]) * (pc[1] - pa[1]) - (pc[0] - pa[0]) * (pb[1] - pa[1]);
        if !(dt.abs() > 0.0) {
            return;
        }
        let nh = nhan.unwrap_or(if ((b - a).cross(c - a).dot(self.d) < 0.0) != lat { da_truoc } else { DA_SAU });
        let lo = |k: usize| pa[k].min(pb[k]).min(pc[k]).floor().max(0.0) as usize;
        let hi = |k: usize| (pa[k].max(pb[k]).max(pc[k]).ceil().max(0.0) as usize).min(self.n);
        for y in lo(1)..hi(1) {
            for x in lo(0)..hi(0) {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let w = |p: [f32; 3], q: [f32; 3]| ((q[0] - p[0]) * (py - p[1]) - (px - p[0]) * (q[1] - p[1])) / dt;
                let (wa, wb, wc) = (w(pb, pc), w(pc, pa), w(pa, pb));
                if wa < 0.0 || wb < 0.0 || wc < 0.0 {
                    continue;
                }
                let z = wa * pa[2] + wb * pb[2] + wc * pc[2];
                let i = y * self.n + x;
                if z < self.sau[i] {
                    self.sau[i] = z;
                    self.nhan[i] = nh;
                }
            }
        }
    }

    /// `lat` = cờ lật mỗi tam giác (rỗng = không lật).
    fn ve_luoi(&mut self, l: LuoiMuon, an: &[bool], duoi: &[bool], nhan: Option<u8>, mat_truoc: u8, lat: &[bool]) {
        for (ti, t) in l.1.iter().enumerate() {
            if !an.get(ti).copied().unwrap_or(false) {
                let [a, b, c] = t.map(|i| l.0[i as usize]);
                let lt = lat.get(ti).copied().unwrap_or(false);
                self.ve(a, b, c, nhan, if duoi.get(ti).copied().unwrap_or(duoi.is_empty()) { mat_truoc } else { DA_TRUOC }, lt);
            }
        }
    }
}

/// Đo da lộ / thủng trên `co_anh`×`co_anh` điểm ảnh mỗi hướng của `HUONG`. `an` = mặt nạ thân (rỗng = không
/// ẩn); `duoi_ao` = tam giác thân nằm dưới áo (rỗng = mọi tam giác). Áo rỗng → số đo 0.
pub fn do_da_lo(than: LuoiMuon, an: &[bool], duoi_ao: &[bool], ao: &[LuoiMuon], co_anh: usize) -> SoDoDaLo {
    do_da_lo_huong(than, an, duoi_ao, ao, co_anh, &HUONG)
}

/// Như `do_da_lo` với danh sách hướng nhìn tuỳ chọn (cộng dồn theo thứ tự).
pub fn do_da_lo_huong(than: LuoiMuon, an: &[bool], duoi_ao: &[bool], ao: &[LuoiMuon], co_anh: usize, huong: &[[f32; 3]]) -> SoDoDaLo {
    let mut s = SoDoDaLo::default();
    // Mặt ngoài áo theo hình học (không theo chiều quấn của tệp) — tính một lần cho mọi hướng.
    let lat = if huong.is_empty() { Vec::new() } else { co_lat(than, ao) };
    for &h in huong {
        let d = Vec3::from_array(h).normalize();
        let u = if d.y.abs() > 0.9 { Vec3::X } else { Vec3::Y.cross(d).normalize() };
        let v = d.cross(u);
        let (mut lo, mut hi) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
        for p in ao.iter().flat_map(|l| l.1.iter().flatten().map(|&i| l.0[i as usize])) {
            let q = [p.dot(u), p.dot(v)];
            for k in 0..2 {
                lo[k] = lo[k].min(q[k]);
                hi[k] = hi[k].max(q[k]);
            }
        }
        if !(hi[0] >= lo[0]) {
            continue;
        }
        let co = (hi[0] - lo[0]).max(hi[1] - lo[1]) * 1.1 / co_anh as f32;
        let tam = [0.5 * (lo[0] + hi[0]), 0.5 * (lo[1] + hi[1])];
        let goc = [tam[0] - 0.5 * co_anh as f32 * co, tam[1] - 0.5 * co_anh as f32 * co];
        let mut k = Khung { u, v, d, goc, co, n: co_anh, sau: vec![0.0; co_anh * co_anh], nhan: vec![0; co_anh * co_anh] };
        k.xoa();
        k.ve_luoi(than, an, duoi_ao, None, DA_DUOI, &[]);
        ao.iter().for_each(|&l| k.ve_luoi(l, &[], &[], Some(AO), AO, &[]));
        let anh_a = k.nhan.clone();
        k.xoa();
        // Vùng áo = nơi thấy MẶT NGOÀI áo (mặt trong qua cổ/gấu hở → nhãn DA_SAU, không tính). Mặt ngoài theo
        // `mat_ngoai::co_lat` — trước 2026-12-12 theo chiều quấn: lớp trong của áo vỏ dày bị tính là mặt ngoài.
        ao.iter().zip(&lat).for_each(|(&l, lt)| k.ve_luoi(l, &[], &[], None, AO, lt));
        let vung: Vec<bool> = k.nhan.iter().map(|&x| x == AO).collect();
        k.xoa();
        k.ve_luoi(than, &[], duoi_ao, None, DA_DUOI, &[]);
        ao.iter().for_each(|&l| k.ve_luoi(l, &[], &[], Some(AO), AO, &[]));
        for i in 0..anh_a.len() {
            s.vung_ao += vung[i] as u64;
            s.da_lo += (vung[i] && anh_a[i] == DA_DUOI) as u64;
            let thung = k.nhan[i] != NEN && matches!(anh_a[i], NEN | DA_SAU);
            s.thung += thung as u64;
            s.thung_ngoai_ao += (thung && !vung[i]) as u64;
        }
    }
    s
}
