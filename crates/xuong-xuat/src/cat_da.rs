//! Đóng gói Da CSR → mảng K cố định cho JOINTS_n/WEIGHTS_n (Python: `_glb_xuong.cat_trong_so`, `them_da`).
//!
//! Hai đường cắt, chung một bước đóng gói (`dong_bang`):
//! - `dong_goi` — đúng Python từng bit: cắt bằng `Da::cat_k` của lõi (KIEN_TRUC #13; giữ K xương nặng nhất, sắp ổn
//!   định giảm dần, chuẩn hoá lại). K = bội 4 trong 4..64 hoặc 0 (= đủ dùng). So đáp án `xuong/vang/xuat`.
//!   Cắt + đóng gói gộp một lượt (`cat_dong_bang`, trùng bit `Da::cat_k` + `dong_bang`); `dong_goi_song_song` chạy
//!   nó trên luồng riêng.
//! - `dong_goi_luat` — K ĐÍCH tuỳ ý 1..64 (vd VRM = 4, da mặc định = 6): cắt bằng LUẬT miền DA `xuong_da::cat_k`
//!   (chọn tập giữ + khớp lại trọng số minimax, cần bộ khung), rồi đệm lên bội 4: K ≤ 4 → một bộ JOINTS_0/WEIGHTS_0,
//!   K 5–8 → hai bộ JOINTS_0/1 + WEIGHTS_0/1, … (`so_bo`).
//!
//! Bất biến đầu ra: hàng sắp giảm dần, Σw = 1, ô trọng số 0 → khớp 0, đỉnh không trọng số → (xương 0, w = 1).

use crate::kieu::{DaK, KieuKhop, LoiXuat};
use xuong_kieu::kieu::{BoKhung, Da};

/// K lớn nhất glTF/ứng dụng cho phép (16 bộ VEC4).
pub const K_TOI_DA: usize = 64;

/// XUAT-2.4 — K "đủ dùng" (tuỳ chọn 0) = max(4, bội 4 ≥ số xương có w > 0 nhiều nhất một đỉnh) (Python `ghi_glb`).
/// Bão hoà ở 255 (không phải bội 4 → `dong_goi` báo lỗi) khi một đỉnh nghe quá 252 xương.
pub fn k_du_dung(da: &Da) -> u8 {
    u8::try_from(k_du_dung_usize(da)).unwrap_or(u8::MAX)
}

fn k_du_dung_usize(da: &Da) -> usize {
    let dung = da
        .con_tro
        .windows(2)
        .map(|c| da.trong_so.get(c[0] as usize..c[1] as usize).map_or(0, |w| w.iter().filter(|&&x| x > 0.0).count()))
        .max()
        .unwrap_or(1);
    4usize.max(dung.div_ceil(4) * 4)
}

/// XUAT-2.4 — kiểu chỉ số khớp: > 255 xương → U16, còn lại U8 (Python `them_da`).
pub fn kieu_khop(so_xuong: usize) -> KieuKhop {
    if so_xuong > 255 {
        KieuKhop::U16
    } else {
        KieuKhop::U8
    }
}

/// Số bộ JOINTS_n/WEIGHTS_n cho K đích: ⌈k/4⌉ (1..4 → 1, 5..8 → 2, …); k = 0 → 0.
pub fn so_bo(k_dich: usize) -> usize {
    k_dich.div_ceil(4)
}

/// XUAT-2.4 — đóng gói: `k` = 0 (đủ dùng) hoặc bội 4 trong 4..64 (khác → `DauVaoSai`). Giữ K xương nặng nhất
/// (sắp ổn định giảm dần), chuẩn hoá Σ = 1, đệm 0; ô trọng số 0 → khớp 0; đỉnh rỗng → gắn cứng xương 0.
/// Pass: chỉ số khớp golden 100%; trọng số ≤ 1e-7; phần cắt ≤ 1e-9; Σw = 1 ± 1e-5; ô 0 → khớp 0; > 255 xương → u16.
/// `cat_lon_nhat` = `phan_cat` (f64, như Python) ép về f32.
pub fn dong_goi(da: &Da, k: u8, so_xuong: usize) -> Result<DaK, LoiXuat> {
    let sach = kiem_da(da, so_xuong)?;
    let da = sach.as_ref().unwrap_or(da);
    let kk = if k == 0 { k_du_dung_usize(da) } else { k as usize };
    if !kk.is_multiple_of(4) || !(4..=K_TOI_DA).contains(&kk) {
        return Err(LoiXuat::DauVaoSai(format!("K = {kk}: cần bội 4 trong 4..{K_TOI_DA}, hoặc 0 (= đủ dùng)")));
    }
    Ok(cat_dong_bang(da, kk, so_xuong, phan_cat(da, kk) as f32))
}

/// Số ô da tối thiểu để `dong_goi_song_song` tách luồng (ít hơn thì chạy tại chỗ: lập luồng tốn ~0,1 ms).
const O_TACH_LUONG: usize = 1 << 15;

/// `da.map(|d| dong_goi(d, k, so_xuong))` chạy trên luồng riêng SONG SONG với `viec` (chạy ở luồng hiện tại) khi da
/// đủ lớn; nhỏ thì chạy lần lượt. Kết quả tất định (hai bên không chung dữ liệu ghi). Trả (da đã đóng gói, kết quả `viec`).
pub fn dong_goi_song_song<R>(
    da: Option<&Da>,
    k: u8,
    so_xuong: usize,
    viec: impl FnOnce() -> R,
) -> (Result<Option<DaK>, LoiXuat>, R) {
    match da {
        Some(d) if d.trong_so.len() >= O_TACH_LUONG => std::thread::scope(|s| {
            let h = s.spawn(move || dong_goi(d, k, so_xuong));
            let r = viec();
            let dak = h.join().unwrap_or_else(|e| std::panic::resume_unwind(e));
            (dak.map(Some), r)
        }),
        _ => (da.map(|d| dong_goi(d, k, so_xuong)).transpose(), viec()),
    }
}

/// = `dong_bang(&da.cat_k(k).0, k, so_xuong, cat)` trong MỘT lượt, không dựng `Da` trung gian. Trùng từng bit: cùng
/// sắp ổn định giảm dần, cùng phép tính f64 của `Da::cat_k` (tong, tong_giu, w/tong/tong_giu) và cùng luật `dong_bang`.
fn cat_dong_bang(da: &Da, k: usize, so_xuong: usize, cat: f32) -> DaK {
    let n = da.so_dinh();
    let mut khop = vec![0u16; n * k];
    let mut trong_so = vec![0f32; n * k];
    let mut thu_tu: Vec<usize> = Vec::new();
    for i in 0..n {
        let (x, w) = da.hang(i);
        thu_tu.clear();
        thu_tu.extend(0..w.len());
        thu_tu.sort_by(|&a, &b| w[b].total_cmp(&w[a]));
        let tong: f64 = w.iter().map(|&v| v as f64).sum();
        let giu = &thu_tu[..k.min(w.len())];
        let tong_giu: f64 = giu.iter().map(|&j| w[j] as f64 / tong).sum();
        let o = i * k;
        for (t, &j) in giu.iter().enumerate() {
            let v = (if tong_giu > 0.0 { w[j] as f64 / tong / tong_giu } else { w[j] as f64 }) as f32;
            trong_so[o + t] = v;
            khop[o + t] = if v == 0.0 { 0 } else { x[j] as u16 };
        }
        let hang = o..o + giu.len();
        if trong_so[hang.clone()].iter().map(|&w| w as f64).sum::<f64>() <= 0.0 {
            trong_so[hang.clone()].fill(0.0);
            khop[hang].fill(0);
            trong_so[o] = 1.0;
        }
    }
    DaK { k: k as u8, kieu_khop: kieu_khop(so_xuong), khop, trong_so, cat_lon_nhat: cat }
}

/// Phần trọng số bị cắt lớn nhất trên một đỉnh khi giữ `k` xương nặng nhất, tính ở f64 đúng công thức Python
/// (`Σ w bỏ / Σ w` sau khi kẹp w < 0 về 0; đỉnh tổng 0 bỏ qua). `k = 0` → 0.
pub fn phan_cat(da: &Da, k: usize) -> f64 {
    if k == 0 {
        return 0.0;
    }
    let mut lon = 0.0f64;
    let mut w: Vec<f64> = Vec::new();
    for c in da.con_tro.windows(2) {
        let Some(hang) = da.trong_so.get(c[0] as usize..c[1] as usize) else { continue };
        if hang.len() <= k {
            continue;
        }
        w.clear();
        w.extend(hang.iter().map(|&x| (x as f64).max(0.0)));
        let tong: f64 = w.iter().sum();
        if tong <= 0.0 {
            continue;
        }
        w.sort_by(|a, b| b.total_cmp(a));
        let bo: f64 = w[k..].iter().sum();
        lon = lon.max(bo / tong);
    }
    lon
}

/// Đóng gói theo K ĐÍCH `k_dich` (1..64) bằng luật cắt của miền DA (`xuong_da::cat_k::cat_k`, cần `khung`); số cột =
/// bội 4 ≥ `k_dich` (`so_bo` bộ VEC4). `cat_lon_nhat` = w BỎ lớn nhất trên một đỉnh (`bo_max` của miền DA).
/// Dùng cho đường VRM (k = 4) và GLB thường giữ k = 6 của da mặc định (đệm thành 8, hai bộ).
pub fn dong_goi_luat(da: &Da, khung: &BoKhung, k_dich: usize) -> Result<DaK, LoiXuat> {
    let so_xuong = khung.so_xuong();
    if !(1..=K_TOI_DA).contains(&k_dich) {
        return Err(LoiXuat::DauVaoSai(format!("K đích = {k_dich}: cần 1..{K_TOI_DA}")));
    }
    let sach = kiem_da(da, so_xuong)?;
    let da = sach.as_ref().unwrap_or(da);
    let (cat_xong, bo) = xuong_da::cat_k::cat_k(da, khung, k_dich);
    dong_bang(&cat_xong, so_bo(k_dich) * 4, so_xuong, bo)
}

/// Kiểm CSR + chỉ số xương; w không hữu hạn → Err. Có w < 0 → trả bản đã bỏ các ô đó (= kẹp về 0 của Python).
fn kiem_da(da: &Da, so_xuong: usize) -> Result<Option<Da>, LoiXuat> {
    let sai = |s: String| Err(LoiXuat::DauVaoSai(format!("da: {s}")));
    let ct = &da.con_tro;
    if ct.first().is_some_and(|&c| c != 0) || ct.windows(2).any(|c| c[1] < c[0]) {
        return sai("con_tro phải bắt đầu 0 và không giảm".into());
    }
    let cuoi = ct.last().map_or(0, |&c| c as usize);
    if da.xuong.len() != cuoi || da.trong_so.len() != cuoi {
        return sai(format!("con_tro cuối {cuoi}, xuong {}, trong_so {}", da.xuong.len(), da.trong_so.len()));
    }
    if so_xuong > 65536 {
        return sai(format!("{so_xuong} xương vượt u16"));
    }
    if let Some(&x) = da.xuong.iter().find(|&&x| x as usize >= so_xuong) {
        return sai(format!("chỉ số xương {x} ≥ số xương {so_xuong}"));
    }
    if da.trong_so.iter().any(|w| !w.is_finite()) {
        return sai("trọng số không hữu hạn".into());
    }
    if da.trong_so.iter().all(|&w| w >= 0.0) {
        return Ok(None);
    }
    let mut ra = Da { con_tro: vec![0], ..Default::default() };
    for c in ct.windows(2) {
        for j in c[0] as usize..c[1] as usize {
            if da.trong_so[j] > 0.0 {
                ra.xuong.push(da.xuong[j]);
                ra.trong_so.push(da.trong_so[j]);
            }
        }
        ra.con_tro.push(ra.xuong.len() as u32);
    }
    Ok(Some(ra))
}

/// Ghi bảng N×`k` từ da ĐÃ CẮT (mỗi hàng ≤ k ô, sắp giảm dần, Σ ≈ 1): đệm 0, w = 0 → khớp 0, hàng tổng ≤ 0 →
/// (xương 0, w = 1).
fn dong_bang(da: &Da, k: usize, so_xuong: usize, cat: f32) -> Result<DaK, LoiXuat> {
    let n = da.so_dinh();
    let mut khop = vec![0u16; n * k];
    let mut trong_so = vec![0f32; n * k];
    for (i, c) in da.con_tro.windows(2).enumerate() {
        let (a, b) = (c[0] as usize, c[1] as usize);
        let (Some(xs), Some(ws)) = (da.xuong.get(a..b), da.trong_so.get(a..b)) else {
            return Err(LoiXuat::DauVaoSai(format!("da đã cắt: hàng {i} ngoài mảng")));
        };
        if xs.len() > k {
            return Err(LoiXuat::DauVaoSai(format!("da đã cắt: đỉnh {i} còn {} > {k} xương", xs.len())));
        }
        let o = i * k;
        if ws.iter().map(|&w| w as f64).sum::<f64>() <= 0.0 {
            trong_so[o] = 1.0;
            continue;
        }
        for (j, (&x, &w)) in xs.iter().zip(ws).enumerate() {
            trong_so[o + j] = w;
            khop[o + j] = if w == 0.0 { 0 } else { x as u16 };
        }
    }
    Ok(DaK { k: k as u8, kieu_khop: kieu_khop(so_xuong), khop, trong_so, cat_lon_nhat: cat })
}
