//! Kiểu cuộn môi (MouthRollUpper / MouthRollLower, MAT-5.6) — kiểu "bánh xích": môi là ống tròn bán kính r = nửa độ
//! dày môi (đo trên lưới, từng cột), trục chạy DỌC VIỀN môi qua mép môi; cuộn góc θ thì da trượt quanh mép một
//! cung r·θ — môi đỏ ở mặt trước lăn qua mép vào lòng miệng, da dưới/trên viền môi kéo theo phủ mặt trước.
//!
//! Từng đỉnh đi trên LÁT CẮT của chính lưới nghỉ (mặt phẳng x = hằng trong khung miệng, `moi_cuon_cat`), nên phần
//! trượt giữ đỉnh trên mặt nghỉ: không lớp da nào gập lên lớp khác. Độ trượt Δ(ℓ) theo toạ độ cung ℓ tính từ mép
//! (âm = mặt trước): tăng dần trên mặt trước (giãn), đủ ở mép, giảm tuyến tính trong lòng môi (nén). Ánh xạ
//! ℓ → ℓ + Δ(ℓ) luôn đơn điệu (dΔ/dℓ ≥ −`cuon_ep` > −1: pháp tuyến không đảo) — đó là giới hạn góc cuộn:
//! r·θ ≤ `cuon_ep` × chiều dài lòng môi còn chỗ, và ≤ `cuon_vien` × cao viền môi đỏ. Thêm phần RÚT: chỗ đã lăn lùi
//! về chân môi `cuon_rut` × độ dày (theo √w) để tách khỏi môi kia ở chỗ hai môi cài nhau sẵn. Gần khoé (lát cắt
//! cụt) dời lấy điều hoà từ láng giềng (`moi_cuon_ngan`). Mọi độ dài lấy từ lưới hoặc tỉ lệ rộng miệng.
//! Trộn: đường gãy qua 4 mốc hệ số (`hinh_moc`), không nội suy thẳng.
use crate::kieu::Vec3;
use crate::moi_cuon_cat::{DuongCat, LuoiCat};
use crate::moi_cuon_ngan::{lam_tron, lap_dinh, ngan_cua, DoNgan, SO_NGAN, U_NGAN};
use crate::moi_guong::doi_xung_truong;
use crate::moi_kieu::{em, HinhMoi, ThamSoMoi, CUON_TOI_DA};

/// Cuộn tắt hẳn ở |u| = mức này, mờ dần trong `KHOE_MO` (gần khoé mặt phẳng x = hằng gần tiếp xúc viền môi nên
/// lát cắt không còn tin được).
const KHOE: f32 = 0.85;
const KHOE_MO: f32 = 0.35;
/// Từ |u| này ra khoé không cắt lát nữa: dời lấy điều hoà từ láng giềng (`lap_dinh`). Môi dưới sớm hơn: góc
/// trong khoé môi dưới là nếp da gần nằm ngang nên lát cắt x = hằng không còn mép rõ.
const DIEU_HOA_TREN: f32 = 1.0;
const DIEU_HOA_DUOI: f32 = 0.7;
/// Phần rút kéo dài thêm về khoé so với phần trượt.
const KHOE_RUT: f32 = 0.2;

/// Một đỉnh cuộn: đường cắt qua nó, vị trí cung của đỉnh, chiều vào trong (±1), toạ độ ℓ tính từ mép.
struct DinhCuon {
    i: usize,
    duong: DuongCat,
    s: f32,
    chieu: f32,
    l: f32,
}

/// Mốc hệ số của đường gãy cuộn (mỗi mốc một hình sửa, xem `hinh_moc`).
pub const MOC_CUON: [f32; 4] = [0.25, 0.5, 0.75, 1.0];

/// Hình sửa đường gãy của một núm cuộn: (mốc m_k, delta D_k) sao cho Σ min(w/m_k, 1)·D_k đi qua đúng dáng cuộn ở
/// mọi mốc `MOC_CUON` (cuộn là trượt quanh mép nên nội suy thẳng một hình từ 0 tới 1 cắt qua thân môi). Độ dốc đoạn
/// j là S_j = (X_j − X_{j−1}) / (m_j − m_{j−1}); D_k = m_k (S_k − S_{k+1}).
pub fn hinh_moc(h: &HinhMoi, dinh: &[Vec3], tren: bool) -> Vec<(f32, Vec<Vec3>)> {
    let x = cuon_moi(h, dinh, tren, &MOC_CUON);
    let n = dinh.len();
    let doc: Vec<Vec<Vec3>> = (0..MOC_CUON.len())
        .map(|j| {
            let (m0, x0) = if j == 0 { (0.0, None) } else { (MOC_CUON[j - 1], Some(&x[j - 1])) };
            (0..n).map(|i| (x[j][i] - x0.map_or(Vec3::ZERO, |v| v[i])) / (MOC_CUON[j] - m0)).collect()
        })
        .collect();
    (0..MOC_CUON.len())
        .map(|k| {
            let d = (0..n).map(|i| (doc[k][i] - doc.get(k + 1).map_or(Vec3::ZERO, |v| v[i])) * MOC_CUON[k]).collect();
            (MOC_CUON[k], d)
        })
        .collect()
}

/// Delta của một môi ở từng hệ số trượt `muc` (1 = cuộn đủ góc `ts.cuon_goc`); mỗi phần tử dài bằng số đỉnh.
pub fn cuon_moi(h: &HinhMoi, dinh: &[Vec3], tren: bool, muc: &[f32]) -> Vec<Vec<Vec3>> {
    let ts = &h.ts;
    let n = dinh.len();
    let [ex, ey, ez] = h.truc;
    let x: Vec<f32> = dinh.iter().map(|p| (*p - h.tam).dot(ex)).collect();
    let chon: Vec<bool> = (0..n).map(|i| h.da[i] && h.vung[i] > 0.0 && h.u[i].abs() < U_NGAN).collect();
    let luoi = LuoiCat::dung(&h.ke, &chon);
    let dau = if tren { -1.0 } else { 1.0 };
    let cao = |p: Vec3| dau * (p - h.tam).dot(ey);
    let sau = |p: Vec3| (p - h.tam).dot(ez);
    let khac = |t: &[u32; 3]| t.iter().all(|&i| h.tren[i as usize] != tren);
    let dai = 0.5 * h.rong;
    let dieu_hoa = if tren { DIEU_HOA_TREN } else { DIEU_HOA_DUOI };
    let mut ds = Vec::new();
    let mut thieu = Vec::new();
    let mut ngan = vec![DoNgan::default(); SO_NGAN];
    for i in (0..n).filter(|&i| chon[i] && h.tren[i] == tren && h.m[i] > 0.0) {
        if h.u[i].abs() > dieu_hoa {
            thieu.push(i);
            continue;
        }
        let hai = luoi.hai_chieu(dinh, &x, i as u32, dai, &khac);
        let Some(d) = noi(&hai).and_then(|(duong, s)| do_dinh(&duong, s, &cao, &sau, ts.cuon_do_day).map(|d| (duong, s, d))) else {
            thieu.push(i);
            continue;
        };
        let (duong, s, d) = d;
        let k = ngan_cua(h.u[i]);
        if d.day.is_finite() {
            ngan[k].day += d.day;
            ngan[k].so_day += 1.0;
        }
        ngan[k].long = ngan[k].long.max(d.long);
        ds.push(DinhCuon { i, duong, s, chieu: d.chieu, l: d.l });
    }
    let ngan = lam_tron(ngan);
    let goc = ts.cuon_goc.clamp(0.0, CUON_TOI_DA);
    // Cao viền môi đỏ (mốc giữa gờ) so với đường miệng: trượt quá vài lần mức này không giấu thêm môi đỏ, chỉ nén.
    let vien = h.s[if tren { h.giua_tren } else { h.giua_duoi } as usize].abs();
    let mut ra = vec![vec![Vec3::ZERO; n]; muc.len()];
    for d in &ds {
        let g = ngan[ngan_cua(h.u[d.i])];
        let du = (goc * 0.5 * g.day).min(ts.cuon_ep * g.long).min(ts.cuon_vien * vien);
        let au = h.u[d.i].abs();
        let delta = do_truot(d.l, du, g.long, ts) * em((KHOE - au) / KHOE_MO) * h.vung[d.i];
        // Rút: phần đã lăn lùi về phía chân môi (môi mỏng đi), tách khỏi môi kia ngay từ mốc nhỏ; mờ về khoé chậm
        // hơn phần trượt để chỗ hai môi chạm gần khoé tách ra trước khi da trượt.
        let rut = ts.cuon_rut * g.day * do_truot(d.l, du, g.long, ts) / du.max(1e-9) * em((KHOE + KHOE_RUT - au) / KHOE_MO) * h.vung[d.i];
        if !(delta > 0.0 || rut > 0.0) {
            continue;
        }
        for (r, &k) in ra.iter_mut().zip(muc) {
            r[d.i] = d.duong.tai(d.s + d.chieu * k * delta) - dinh[d.i] - ey * (dau * rut * k.max(0.0).sqrt());
        }
    }
    for r in ra.iter_mut() {
        lap_dinh(r, &thieu, &h.ke);
        doi_xung_truong(r, &h.guong);
    }
    ra
}

/// Ghép hai đường cắt (cùng xuất phát ở đỉnh) thành một: đường 0 đảo chiều + đường 1. Trả đường và cung của đỉnh.
fn noi(hai: &[DuongCat]) -> Option<(DuongCat, f32)> {
    let a = hai.first()?;
    let mut d = DuongCat::default();
    let tong = a.cung[a.cung.len() - 1];
    for k in (0..a.diem.len()).rev() {
        d.diem.push(a.diem[k]);
        d.cung.push(tong - a.cung[k]);
    }
    if let Some(b) = hai.get(1) {
        for k in 1..b.diem.len() {
            d.diem.push(b.diem[k]);
            d.cung.push(tong + b.cung[k]);
        }
    }
    Some((d, tong))
}

/// Số đo trên một lát cắt: chiều vào trong, ℓ của đỉnh, độ dày môi, chiều dài lòng môi sau mép.
struct DoDinh {
    chieu: f32,
    l: f32,
    day: f32,
    long: f32,
}

/// Mép = điểm cao nhất (theo `cao`) trên lát cắt, phải nằm trong đường (không ở hai đầu). Mặt trước = phía có `sau`
/// lớn hơn cạnh mép. Độ dày = khoảng cách hai điểm (trước, lòng) thấp hơn mép `do_day` mét.
fn do_dinh(d: &DuongCat, s: f32, cao: &dyn Fn(Vec3) -> f32, sau: &dyn Fn(Vec3) -> f32, do_day: f32) -> Option<DoDinh> {
    let m = d.diem.len();
    let dinh_cao = (0..m).max_by(|&a, &b| cao(d.diem[a]).total_cmp(&cao(d.diem[b])))?;
    if dinh_cao == 0 || dinh_cao + 1 == m {
        return None;
    }
    let s0 = d.cung[dinh_cao];
    let a0 = 0.25 * do_day;
    let chieu = if sau(d.tai(s0 - a0)) > sau(d.tai(s0 + a0)) { 1.0 } else { -1.0 };
    let muc = cao(d.diem[dinh_cao]) - do_day;
    // Điểm đầu tiên thấp hơn `muc` khi đi từ mép về một phía (±1 theo chỉ số).
    let tim = |buoc: isize| {
        let mut k = dinh_cao as isize;
        while k >= 0 && (k as usize) < m {
            if cao(d.diem[k as usize]) <= muc {
                return Some(d.diem[k as usize]);
            }
            k += buoc;
        }
        None
    };
    let (truoc, long) = if chieu > 0.0 { (tim(-1), tim(1)) } else { (tim(1), tim(-1)) };
    let day = match (truoc, long) {
        (Some(a), Some(b)) => a.distance(b),
        _ => f32::NAN,
    };
    let het = if chieu > 0.0 { d.cung[m - 1] - s0 } else { s0 };
    Some(DoDinh { chieu, l: chieu * (s - s0), day, long: het })
}

/// Độ trượt tại ℓ (âm = mặt trước) với trượt đủ `d`: mặt trước đủ trong |ℓ| ≤ d rồi về 0 qua `cuon_keo`·d (giãn);
/// lòng môi giảm tuyến tính từ d ở mép về 0 ở `long` (nén, độ dốc d/long ≤ `cuon_ep` < 1: pháp tuyến không đảo).
fn do_truot(l: f32, d: f32, long: f32, ts: &ThamSoMoi) -> f32 {
    if d <= 0.0 || !d.is_finite() {
        return 0.0;
    }
    if l <= 0.0 {
        let keo = ts.cuon_keo * d;
        d * em((l + d + keo) / keo)
    } else {
        d * (1.0 - (l / long.max(1e-9)).min(1.0))
    }
}
