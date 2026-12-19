//! CÂN BẰNG LẶP TRÊN TƯ THẾ KHÓ (thử nghiệm sau DA-5.1, TUỲ CHỌN, mặc định TẮT; không có bản Python).
//! Bảng K của `can.rs` cân thể tích (nghiệm gần 0 nhất). Ở góc gập lớn (hàng φ ≥ `phi_tu_do`, theo biên độ của bảng,
//! không theo tên tư thế / tên xương), ô nào còn tam giác LẬT (cùng định nghĩa thước cổng: ⟨R̄·n₀, n₁⟩ < 0, R̄ = trung
//! bình 3 đỉnh của Σ w·M[:3,:3]) trong vùng trộn của khớp thì tìm lại K trong [−tran_boi·k_tran, +tran_boi·k_tran]
//! sao cho số lật ít nhất (hoà → gần K cũ nhất): lưới thô rồi lặp thu hẹp quanh điểm tốt nhất, dừng khi hết lật,
//! hết cải thiện hoặc đủ `so_vong`. Nhanh: đỉnh LBS tuyến tính theo K (x = x₀ + K·u), R̄ không phụ thuộc K, nên mỗi
//! tam giác là đa thức bậc 2 của K — tính hệ số một lần mỗi ô, mỗi lần thử K chỉ O(số tam giác vùng trộn).
//! KẾT QUẢ THỬ (2026-12-10, `xuong-do-da/tests/can_lap_cong.rs`): KHÔNG ĐẠT, giữ TẮT. K không gỡ được lật gối 120
//! dáng 2 (thử K hằng −0,6…1: tốt nhất 16/18 so với 17/19 — số này chỉ đúng cho gối dáng 2).
//! TÁC HẠI TOÀN CỤC KHI BẬT (người kiểm đo, dáng mặc định Antonia): ô N 170 → 160 (hông/khuỷu 140 mất ô),
//! háng 90° V 0,998 → 0,772, |V thân−1| 0,0109 → 0,0819, lệch cắt 0,179 → 1,51 mm.

use glam::{DMat3, DVec3};
use xuong_kieu::kieu::NhanVat;

use crate::ban_le_tinh::{HeSo, NghiSua, PHI_BANG_DO, SO_PSI};
use crate::can::{luoi_truc, q_tu_truc_goc64, thu_gon, vung, Mo};
use crate::kieu::{BangK, GhiPhu, LoiPhu};

/// Tham số cân lặp. `Default` = TẮT (`bat = false`): mọi hàm ở đây trả nguyên đầu vào.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CauHinhLap {
    pub bat: bool,
    /// Hàng φ (độ) được cân lại: φ ≥ phi_tu_do.
    pub phi_tu_do: f64,
    /// Biên kẹp K khi cân lại = tran_boi · k_tran.
    pub tran_boi: f64,
    /// Số vòng lặp tối đa (vòng 0 = lưới thô).
    pub so_vong: usize,
    /// Số điểm thử mỗi vòng.
    pub so_mau: usize,
}

impl Default for CauHinhLap {
    fn default() -> Self {
        CauHinhLap { bat: false, phi_tu_do: 90.0, tran_boi: 2.0, so_vong: 6, so_mau: 33 }
    }
}

impl CauHinhLap {
    /// Bản bật với tham số mặc định.
    pub fn bat() -> Self {
        CauHinhLap { bat: true, ..Default::default() }
    }
}

/// Đếm lật theo K: mỗi tam giác c₀ + c₁K + c₂K² (lật khi < 0).
struct DaThuc(Vec<[f64; 3]>);

impl DaThuc {
    fn dem(&self, k: f64) -> usize {
        self.0.iter().filter(|c| c[0] + k * (c[1] + k * c[2]) < 0.0).count()
    }
}

/// K có ít lật nhất trong [−l, l] (hoà → gần `k0`), bắt đầu từ `k0`; lặp thu hẹp. Trả (K, số lật).
fn tim_k(dt: &DaThuc, k0: f64, l: f64, ch: &CauHinhLap) -> (f64, usize) {
    let mut tot = (k0, dt.dem(k0));
    let (mut tam, mut nua) = (0.0, l);
    let n = ch.so_mau.max(2);
    for _ in 0..ch.so_vong {
        if tot.1 == 0 {
            break;
        }
        let truoc = tot;
        for i in 0..n {
            let k = (tam - nua + 2.0 * nua * i as f64 / (n - 1) as f64).clamp(-l, l);
            let d = dt.dem(k);
            if d < tot.1 || (d == tot.1 && (k - k0).abs() < (tot.0 - k0).abs()) {
                tot = (k, d);
            }
        }
        if tot.1 >= truoc.1 {
            break; // hết cải thiện
        }
        tam = tot.0;
        nua *= 4.0 / (n - 1) as f64;
    }
    tot
}

/// Hệ số bậc 2 theo K của ⟨R̄·n₀, n₁(K)⟩ mỗi tam giác (đánh số lại theo `chon`) khi gập riêng khớp theo `q`.
fn da_thuc(mo: &Mo, ng: &NghiSua, chon: &[usize], tam: &[[u32; 3]], q: glam::DQuat) -> DaThuc {
    let x0 = mo.lbs_con(chon, ng, q, HeSo::EpK(0.0));
    let u: Vec<DVec3> = mo.lbs_con(chon, ng, q, HeSo::EpK(1.0)).iter().zip(&x0).map(|(a, b)| *a - *b).collect();
    let m3: Vec<DMat3> = mo.ma_tran_con(ng, q, HeSo::EpK(0.0)).into_iter().map(DMat3::from_mat4).collect();
    let r: Vec<DMat3> = chon.iter().map(|&v| {
        let (x, w) = mo.da.hang(v);
        x.iter().zip(w).fold(DMat3::ZERO, |s, (&b, &t)| s + m3[b as usize] * t as f64)
    }).collect();
    DaThuc(tam.iter().map(|t| {
        let [a, b, c] = t.map(|i| i as usize);
        let n0 = (mo.dinh[chon[b]] - mo.dinh[chon[a]]).cross(mo.dinh[chon[c]] - mo.dinh[chon[a]]);
        let rn = (r[a] + r[b] + r[c]) * (1.0 / 3.0) * n0;
        let (e1, e2, f1, f2) = (x0[b] - x0[a], x0[c] - x0[a], u[b] - u[a], u[c] - u[a]);
        [rn.dot(e1.cross(e2)), rn.dot(e1.cross(f2) + f1.cross(e2)), rn.dot(f1.cross(f2))]
    }).collect())
}

/// Bảng K mới của một ghi (đã có `bang_k`) và (số lật trước, sau) cộng trên các ô cân lại.
fn can_mot(mo: &Mo, g: &GhiPhu, ch: &CauHinhLap, k_tran: f64) -> Result<Option<(BangK, [usize; 2])>, LoiPhu> {
    let Some(bang) = g.bang_k.as_ref().filter(|b| b.so_phi == PHI_BANG_DO.len() && b.so_psi == SO_PSI) else {
        return Ok(None);
    };
    let ng = NghiSua::moi(g, mo.kh, mo.kh)?;
    let mui: Vec<usize> = ng.mui.iter().map(|m| m.0).collect();
    let tam_i = vung(mo.kh, mo.da, mo.tam, ng.idu, &mui);
    if tam_i.is_empty() {
        return Ok(None);
    }
    let (chon, tam) = thu_gon(mo.tam, &tam_i, mo.dinh.len());
    let (truc, mut moi, mut dem) = (luoi_truc(), bang.clone(), [0usize; 2]);
    for i in (0..PHI_BANG_DO.len()).filter(|&i| PHI_BANG_DO[i] as f64 >= ch.phi_tu_do) {
        for j in 0..SO_PSI {
            let o = i * SO_PSI + j;
            let dt = da_thuc(mo, &ng, &chon, &tam, q_tu_truc_goc64(truc[o]));
            let (k, n) = tim_k(&dt, bang.k[o], ch.tran_boi * k_tran, ch);
            dem[0] += dt.dem(bang.k[o]);
            dem[1] += n;
            moi.k[o] = (k * 1e5).round_ties_even() / 1e5;
        }
    }
    Ok(Some((moi, dem)))
}

/// Cân lặp mọi ghi sửa khớp (không phải xoắn) trong `ghi` trên `nv_phu` (đã có xương của `ghi`). Tắt → không đổi.
/// Trả (số lật trước, sau) cộng trên mọi ô đã xét — để báo cáo.
pub fn can_lap(nv_phu: &NhanVat, ghi: &mut [GhiPhu], ch: &CauHinhLap, k_tran: f64) -> Result<[usize; 2], LoiPhu> {
    let mut tong = [0usize; 2];
    if !ch.bat {
        return Ok(tong);
    }
    let mo = Mo::moi(nv_phu)?;
    for g in ghi.iter_mut().filter(|g| g.loai != "xoan") {
        if let Some((b, d)) = can_mot(&mo, g, ch, k_tran)? {
            g.bang_k = Some(b);
            tong = [tong[0] + d[0], tong[1] + d[1]];
        }
    }
    Ok(tong)
}

/// Bản sao `nv_phu` với bảng K đã cân lặp (ghi trong `ghi_chu`). Tắt → bản sao y nguyên.
pub fn can_lap_nv(nv_phu: &NhanVat, ch: &CauHinhLap, k_tran: f64) -> Result<NhanVat, LoiPhu> {
    let mut ra = nv_phu.clone();
    if !ch.bat {
        return Ok(ra);
    }
    let mut ghi = GhiPhu::doc_tu(nv_phu)?;
    can_lap(nv_phu, &mut ghi, ch, k_tran)?;
    GhiPhu::ghi_vao(&ghi, &mut ra);
    Ok(ra)
}
