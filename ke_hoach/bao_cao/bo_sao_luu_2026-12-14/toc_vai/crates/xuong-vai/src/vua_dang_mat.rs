//! NÂNG MẶT áo ôm ra ngoài da (VAI-2.6 / 2.3) — THỬ, CHƯA NỐI vào `vua_dang` (đo 2026-12-13, `tests/vua_mau.rs`: chỉ
//! quan_tam đỡ chút 97 → 94 mẫu, 74 → 69 mm; thời gian vừa dáng ×2–3,5; cho mặt thắng cuối thì cạnh max tăng).
//! Ý định: sau đẩy chốt + thoát khe, ĐỈNH áo đã ở ngoài da nhưng MẶT tam giác còn cắt qua da (tam giác to bắc qua chỗ da lồi — xương đòn, cổ, mông —
//! hoặc đỉnh mép bị kẹp). `mau_mat` (Jacobi trung bình, 4 mẫu, trần 20 mm) không gỡ nổi chỗ sâu 20–74 mm.
//!
//! Luật chung:
//! 1. Mẫu theo kích thước: mỗi tam giác lấy 4 mẫu chuẩn (trọng tâm + 3 trung điểm cạnh — cùng thước `vua_dang_so`)
//!    cộng lưới tỉ cự bậc s = ⌈cạnh dài nhất / `o`⌉ (kẹp [2, `tran_bac`]) bỏ 3 đỉnh → tam giác to có mẫu dày.
//! 2. Gauss–Seidel, thứ tự tam giác cố định: mẫu sâu nhất có kc < `ho` → nâng cả tam giác dọc pháp tuyến da tại mẫu
//!    đó một đoạn δ = min(ho − kc, `buoc`), chia cho 3 đỉnh theo toạ độ tỉ cự (nghiệm chuẩn nhỏ nhất Δv_i = w_i·δ/Σw²).
//!    Không có trần tổng độ dời: chỗ áo nằm sâu bao nhiêu thì nâng bấy nhiêu, mỗi lượt ≤ `buoc` (thổi dần).
//! 3. Xen giới hạn cạnh (`keo_canh`, Jacobi) SAU mỗi lượt chiếu: trần mỗi cạnh = max(dài lúc vào, ρ × dài gốc),
//!    ρ = max(`ti_canh`, p99 tỉ số cạnh lúc vào) → lân cận bị kéo theo tam giác được nâng (làm trơn tự nhiên) mà
//!    p99 / max tỉ số cạnh không tăng (đo 2026-12-13: cho mặt thắng cuối thì cạnh max tăng, mẫu sâu hơn).
//! 4. Đẩy lại đỉnh đã dời ra ≥ khoảng hở (`day_ao_dem`). Lặp tới hết vi phạm hoặc hết `luot`. Chỗ áo quá chật (tam
//!    giác đã giãn hơn p99 bắc qua chỗ lồi) vẫn lún: muốn gỡ phải giãn cạnh hơn max hiện tại hoặc dàn lại đỉnh
//!    theo tiếp tuyến (chưa làm).
//! Bộ nhớ Lipschitz (|kc(p) − kc(q)| ≤ |p − q|): mỗi tam giác nhớ vị trí 3 đỉnh + kc mẫu nhỏ nhất lúc đo; mẫu dời
//! ≤ dời đỉnh lớn nhất → tam giác có kc_min − dời ≥ ho không đo lại. Không đổi topology; thứ tự cố định, không
//! HashMap → lặp lại bit.

use crate::day_ao::day_ao_dem;
use crate::kieu::{TruongKc, Vec3};
use crate::mau_mat::{dem_mau, dien_tich, SoDoMau};
use crate::vua_dang_canh::{ds_canh, keo_canh};
use crate::vua_dang_so::ti_canh;
use crate::vua_dang_tron::KeDinh;

/// 4 mẫu chuẩn (trọng tâm, trung điểm ab, bc, ca).
const MAU4: [[f32; 3]; 4] = [[1.0 / 3.0; 3], [0.5, 0.5, 0.0], [0.0, 0.5, 0.5], [0.5, 0.0, 0.5]];

/// Tham số (mét).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoMat {
    /// Cỡ ô lấy mẫu.
    pub o: f32,
    /// Trần bậc lưới tỉ cự mỗi tam giác.
    pub tran_bac: u32,
    /// Khoảng hở đích tại mẫu mặt.
    pub ho: f32,
    /// Độ nâng tối đa mỗi lần chiếu.
    pub buoc: f32,
    pub luot: u32,
    /// Tỉ số dài cạnh / gốc luôn cho phép (cạnh dài hơn lúc vào thì trần = dài lúc vào).
    pub ti_canh: f32,
    pub vong_canh: u32,
    pub he_so: f32,
}

impl Default for ThamSoMat {
    fn default() -> Self {
        ThamSoMat { o: 0.005, tran_bac: 8, ho: 0.001, buoc: 0.005, luot: 24, ti_canh: 1.2, vong_canh: 4, he_so: 0.9 }
    }
}

/// Toạ độ tỉ cự các mẫu của tam giác `v` (luật 1) vào `ra`.
fn mau_cua(v: [Vec3; 3], ts: &ThamSoMat, ra: &mut Vec<[f32; 3]>) {
    ra.clear();
    ra.extend(MAU4);
    let l = v[0].distance(v[1]).max(v[1].distance(v[2])).max(v[2].distance(v[0]));
    let s = ((l / ts.o).ceil().min(ts.tran_bac as f32) as u32).max(2);
    if s <= 2 {
        return;
    }
    let f = 1.0 / s as f32;
    for i in 0..=s {
        for j in 0..=s - i {
            let k = s - i - j;
            if i < s && j < s && k < s {
                ra.push([i as f32 * f, j as f32 * f, k as f32 * f]);
            }
        }
    }
}

/// Mẫu sâu nhất của tam giác: (kc, toạ độ tỉ cự, hướng thoát). Không mẫu hữu hạn → kc = +∞.
fn sau_nhat(v: [Vec3; 3], kc: &dyn TruongKc, ts: &ThamSoMat, buf: &mut Vec<[f32; 3]>) -> (f32, [f32; 3], Vec3) {
    mau_cua(v, ts, buf);
    let mut x = (f32::INFINITY, [0.0; 3], Vec3::ZERO);
    for &w in buf.iter() {
        let (d, n) = kc.kc(v[0] * w[0] + v[1] * w[1] + v[2] * w[2]);
        if d.is_finite() && n.is_finite() && d < x.0 {
            x = (d, w, n);
        }
    }
    x
}

/// Một lượt chiếu Gauss–Seidel (luật 2). Trả số tam giác vi phạm.
fn chieu(dinh: &mut [Vec3], tam: &[[u32; 3]], kc: &dyn TruongKc, ts: &ThamSoMat, nho: &mut [([Vec3; 3], f32)], buf: &mut Vec<[f32; 3]>) -> u32 {
    let mut vp = 0;
    for (k, t) in tam.iter().enumerate() {
        let t = t.map(|i| i as usize);
        let v = t.map(|i| dinh[i]);
        if !v.iter().all(|p| p.is_finite()) {
            continue;
        }
        let (p0, d0) = nho[k];
        let m = (0..3).map(|a| v[a].distance(p0[a])).fold(0.0f32, f32::max);
        if d0 - m >= ts.ho {
            continue;
        }
        let (d, w, n) = sau_nhat(v, kc, ts, buf);
        nho[k] = (v, d);
        if !(d < ts.ho) {
            continue;
        }
        vp += 1;
        let delta = (ts.ho - d).min(ts.buoc);
        let tong2 = w[0] * w[0] + w[1] * w[1] + w[2] * w[2];
        for a in 0..3 {
            dinh[t[a]] += (w[a] * delta / tong2) * n;
        }
    }
    vp
}

/// Nâng mặt một mảnh ôm (luật ở đầu tệp). `goc` = vị trí gốc (dài cạnh nghỉ), `khoang` = khoảng hở đỉnh.
pub fn nang_mat(dinh: &mut [Vec3], goc: &[Vec3], tam: &[[u32; 3]], ke: &KeDinh, kc: &dyn TruongKc, khoang: f32, ts: &ThamSoMat) -> SoDoMau {
    let n = dinh.len();
    let vao = dinh.to_vec();
    let mut s = SoDoMau { dien_tich_truoc: dien_tich(dinh, tam), lun_truoc: dem_mau(dinh, tam, kc, 0.0), ..Default::default() };
    // Trần cạnh = max(dài lúc vào, ρ × gốc), ρ = max(`ti_canh`, p99 tỉ số lúc vào) → p99 và max không tăng.
    let rho = ti_canh(&vao, goc, tam).0.max(ts.ti_canh);
    let canh: Vec<(u32, u32, f32)> = ds_canh(goc, ke)
        .into_iter()
        .map(|(a, b, l0)| (a, b, vao[a as usize].distance(vao[b as usize]).max(rho * l0) / ts.ti_canh))
        .filter(|c| c.2.is_finite())
        .collect();
    let mut nho = vec![([Vec3::ZERO; 3], f32::NEG_INFINITY); tam.len()];
    let (mut sua, mut dem, mut buf) = (vec![Vec3::ZERO; n], vec![0u32; n], Vec::new());
    for _ in 0..ts.luot {
        let truoc = dinh.to_vec();
        if chieu(dinh, tam, kc, ts, &mut nho, &mut buf) == 0 {
            break;
        }
        keo_canh(dinh, &canh, ts.ti_canh, ts.vong_canh, ts.he_so, (&mut sua, &mut dem));
        let doi: Vec<usize> = (0..n).filter(|&i| dinh[i] != truoc[i]).collect();
        let mut tap: Vec<Vec3> = doi.iter().map(|&i| dinh[i]).collect();
        day_ao_dem(&mut tap, kc, khoang);
        for (&i, p) in doi.iter().zip(tap) {
            dinh[i] = p;
        }
    }
    let mut doi: Vec<f32> = (0..n).map(|i| (dinh[i] - vao[i]).length()).filter(|&l| l > 1e-9).collect();
    doi.sort_by(|a, b| a.total_cmp(b));
    s.doi_p50_mm = doi.get(doi.len() / 2).map_or(0.0, |l| l * 1000.0);
    s.doi_max_mm = doi.last().map_or(0.0, |l| l * 1000.0);
    s.lun_sau = dem_mau(dinh, tam, kc, 0.0);
    s.duoi_ho_sau = dem_mau(dinh, tam, kc, ts.ho);
    s.dien_tich_sau = dien_tich(dinh, tam);
    s
}
