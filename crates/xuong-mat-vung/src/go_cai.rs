//! GỠ CẶP MÔI CÀI SẴN của lưới nghỉ (MAT-5.6 × 5.7; quyết định người dùng 2026-12-11 "Cho code tự gỡ"): lưới nguồn
//! có các cặp cạnh–tam giác môi trên × môi dưới cắt nhau quanh khe môi (cài răng lược). Gỡ MỘT lần lúc nạp/dựng,
//! luật chung (không tên nhân vật, không chỉ số cứng), giữ topology; kết quả là delta đỉnh cộng vào lưới nghỉ.
//!
//! Thuật toán (lặp tới khi sạch, mỗi vòng trên dáng hiện thời p = nghỉ + delta):
//! 1. Dò (`go_cai_cap`): cặp cạnh môi này × tam giác môi kia cắt nhau (băm không gian chỉ vùng môi); pháp tuyến
//!    tam giác hướng về môi kia (môi dưới: theo trục lên của miệng, môi trên: ngược). Đầu cạnh nằm trong môi kia ra
//!    ngoài nửa (độ sâu + khe), tam giác lùi nửa còn lại; thêm đỉnh môi cách mặt môi kia < khe lùi nửa phần thiếu.
//! 2. Gộp đẩy cùng đỉnh, đối xứng hoá ràng buộc qua gương (`go_cai_lan`).
//! 3. Lan ĐIỀU HOÀ trên kề vùng môi (đỉnh bị đẩy cố định, cách ≥ bán kính lan → 0): mặt không gãy; hai môi chỉ nối
//!    nhau ở khoé nên trường môi trên không kéo môi dưới.
//! 4. Cộng vào delta, đối xứng hoá delta (trung bình với gương).
//! Cuối: đếm cặp trước/sau, dời lớn nhất/p95, lật tam giác, cặp cắt với vật cản (răng) trước/sau.

use crate::go_cai_cap::{canh_cua, cap_moi, cat_cap, rang_buoc, BoMoi};
use crate::go_cai_lan::{gop_day, kiem_lat, lan_dieu_hoa_tu};
use crate::kieu::{LoiMat, Vec3};
use crate::moi_guong::doi_xung_truong;

/// Nhãn đỉnh: ngoài vùng môi, môi trên, môi dưới.
pub const NGOAI: u8 = 0;
pub const TREN: u8 = 1;
pub const DUOI: u8 = 2;

/// Lề (m) quanh hộp bao vùng môi khi lọc tam giác vật cản.
const LE_CHAN: f32 = 2.0e-3;

/// Đầu vào gỡ cài.
pub struct VaoGoCai<'a> {
    /// Lưới nghỉ (chỉ đọc).
    pub dinh: &'a [Vec3],
    /// Tam giác da.
    pub tam: &'a [[u32; 3]],
    /// Nhãn từng đỉnh (`NGOAI`/`TREN`/`DUOI`); vùng môi = nhãn khác `NGOAI`, delta chỉ khác 0 trong vùng này.
    pub nhan: &'a [u8],
    /// Trục lên của miệng (môi trên ở phía này của môi dưới).
    pub len: Vec3,
    /// Đỉnh gương (x → −x); rỗng = không đối xứng hoá.
    pub guong: &'a [Option<u32>],
    /// Tam giác vật cản (răng, lưỡi): chỉ để kiểm không tạo cặp cắt mới với môi.
    pub chan: &'a [[u32; 3]],
}

/// Tham số (mét). `go_cai_moi::tham_so_theo_rong` đổi từ phần rộng miệng.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoGoCai {
    /// Khe đích giữa hai môi sau gỡ (biên cho ngưỡng xuyên 0,1 mm).
    pub khe: f32,
    /// Bán kính trắc địa lan điều hoà.
    pub ban_kinh_lan: f32,
    /// Dời lớn nhất cho phép; vượt → lỗi (không gỡ).
    pub dich_toi_da: f32,
    /// Số vòng dò–đẩy tối đa.
    pub vong: usize,
    /// Phần thiếu khe < `dung` × khe coi là đạt.
    pub dung: f32,
    /// Độ sâu lớn nhất xét "đỉnh nằm sau mặt môi kia" (không cần cạnh cắt).
    pub sau_do: f32,
    /// Chế độ KHÉP (> 0): đỉnh đối diện môi kia cách < `keo` thì kéo lại tới khe (`go_cai_khep`); 0 = chỉ gỡ.
    pub keo: f32,
}

impl Default for ThamSoGoCai {
    fn default() -> Self {
        ThamSoGoCai { khe: 1.0e-4, ban_kinh_lan: 4.0e-3, dich_toi_da: 7.0e-4, vong: 40, dung: 0.05, sau_do: 1.0e-3, keo: 0.0 }
    }
}

/// Kết quả gỡ cài.
#[derive(Clone, Debug, Default)]
pub struct GoCai {
    /// Delta đỉnh (dài bằng số đỉnh), cộng vào lưới nghỉ.
    pub delta: Vec<Vec3>,
    /// Cặp cắt trong vùng môi (môi trên × dưới + dải hai môi dính nhau ở khoé) trước/sau và độ sâu lớn nhất (m).
    pub so_cap_truoc: usize,
    pub so_cap_sau: usize,
    pub sau_truoc: f32,
    pub sau_sau: f32,
    /// Dời lớn nhất, p95 trên các đỉnh dời (m), số đỉnh dời (> 1 µm).
    pub dich_max: f32,
    pub dich_p95: f32,
    pub so_dinh_dich: usize,
    pub so_vong: usize,
    /// Tam giác vùng môi lật, góc xoay pháp tuyến lớn nhất (độ).
    pub lat: usize,
    pub goc_max: f32,
    /// Cặp cắt môi × vật cản trước/sau.
    pub cap_chan_truoc: usize,
    pub cap_chan_sau: usize,
    /// Lệch đối xứng lớn nhất của delta (m).
    pub lech_guong: f32,
}

/// Cặp cắt môi (hai chiều) với vật cản `chan` trên dáng `p`.
fn dem_chan(bo: &BoMoi, p: &[Vec3], chan: &[[u32; 3]]) -> usize {
    if chan.is_empty() {
        return 0;
    }
    cat_cap(p, &bo.canh_vung, chan).len() + cat_cap(p, &canh_cua(chan), &bo.tam_vung).len()
}

/// (số cặp, sâu nhất) trong vùng môi.
fn dem_moi(bo: &BoMoi, p: &[Vec3]) -> (usize, f32) {
    let c = cap_moi(bo, p);
    (c.len(), c.iter().map(|x| x.2).fold(0.0, f32::max))
}

/// Gỡ cài: xem đầu tệp.
pub fn go_cai(vao: &VaoGoCai, ts: &ThamSoGoCai) -> Result<GoCai, LoiMat> {
    let n = vao.dinh.len();
    if vao.nhan.len() != n {
        return Err(LoiMat::KichThuoc { vat: "nhãn môi".into(), can: n, co: vao.nhan.len() });
    }
    if let Some(&i) = vao.tam.iter().chain(vao.chan).flatten().find(|&&i| i as usize >= n) {
        return Err(LoiMat::KichThuoc { vat: "tam giác".into(), can: i as usize + 1, co: n });
    }
    let bo = BoMoi::dung(vao);
    // Vật cản: chỉ tam giác chạm hộp bao vùng môi (nới `LE_CHAN`) — dời ≤ `dich_toi_da` nên phần xa không thể cắt.
    let (lo, hi) = bo.tam_vung.iter().flatten().fold((Vec3::MAX, Vec3::MIN), |(a, b), &i| (a.min(vao.dinh[i as usize]), b.max(vao.dinh[i as usize])));
    let le = Vec3::splat(LE_CHAN.max(2.0 * ts.dich_toi_da));
    let chan: Vec<[u32; 3]> = vao.chan.iter().filter(|t| t.iter().any(|&i| { let q = vao.dinh[i as usize]; q.cmpge(lo - le).all() && q.cmple(hi + le).all() })).copied().collect();
    let mut g = GoCai { delta: vec![Vec3::ZERO; n], ..Default::default() };
    g.cap_chan_truoc = dem_chan(&bo, vao.dinh, &chan);
    let mut p = vao.dinh.to_vec();
    let mut sach = false;
    // Đích TÍCH LUỸ của các đỉnh đã từng bị đẩy: mỗi vòng giải lại trường điều hoà cho TOÀN delta từ các đích này
    // (không cộng dồn phần lan của từng vòng — tránh đẩy thừa ở đỉnh tự do đã tách đủ).
    let mut dich: Vec<Option<Vec3>> = vec![None; n];
    let mut keo_duoc = if ts.keo > 0.0 { vec![false; n] } else { Vec::new() };
    for vong in 0..ts.vong {
        // Chế độ khép: tập đỉnh được kéo chốt ở vòng đầu (khe ở lưới nghỉ < `keo`) — không lan dây chuyền.
        let (day, so, sau) = rang_buoc(&bo, &p, vao.len, ts, vong == 0, &mut keo_duoc);
        if vong == 0 {
            (g.so_cap_truoc, g.sau_truoc) = (so, sau);
        }
        if day.is_empty() {
            (g.so_cap_sau, g.sau_sau, sach) = (so, sau, true);
            break;
        }
        for (i, t) in gop_day(n, &day, vao.guong) {
            let d = &mut dich[i as usize];
            *d = Some(d.unwrap_or(g.delta[i as usize]) + t);
        }
        let co_dinh: Vec<(u32, Vec3)> = (0..n).filter_map(|i| dich[i].map(|d| (i as u32, d))).collect();
        g.delta = lan_dieu_hoa_tu(&bo.ke, vao.dinh, &co_dinh, ts.ban_kinh_lan, &g.delta);
        if !vao.guong.is_empty() {
            doi_xung_truong(&mut g.delta, vao.guong);
        }
        p.iter_mut().zip(vao.dinh.iter().zip(&g.delta)).for_each(|(q, (a, d))| *q = *a + *d);
        g.so_vong = vong + 1;
    }
    if !sach {
        (g.so_cap_sau, g.sau_sau) = dem_moi(&bo, &p);
    }
    g.cap_chan_sau = dem_chan(&bo, &p, &chan);
    (g.lat, g.goc_max) = kiem_lat(vao.tam, vao.dinh, &p);
    let mut dai: Vec<f32> = g.delta.iter().map(|d| d.length()).filter(|&x| x > 1e-6).collect();
    dai.sort_by(f32::total_cmp);
    g.so_dinh_dich = dai.len();
    g.dich_max = dai.last().copied().unwrap_or(0.0);
    g.dich_p95 = dai.get(((dai.len().max(1) - 1) as f32 * 0.95).round() as usize).copied().unwrap_or(0.0);
    g.lech_guong = (0..n)
        .filter_map(|i| vao.guong.get(i).copied().flatten().map(|j| g.delta[i].distance(crate::moi_guong::lat(g.delta[j as usize]))))
        .fold(0.0, f32::max);
    if g.dich_max > ts.dich_toi_da {
        return Err(LoiMat::Khac(format!("gỡ cài dời {:.3} mm > giới hạn {:.3} mm", g.dich_max * 1e3, ts.dich_toi_da * 1e3)));
    }
    Ok(g)
}

#[cfg(test)]
#[path = "go_cai_thu.rs"]
mod thu;
