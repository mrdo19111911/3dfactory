//! "Hình đã sửa" — các phép sửa cục bộ trên lưới Ở TƯ THẾ, theo mặt nạ mềm của một vùng khớp (luật chung):
//! - `mat_na`: trọng số [0, 1] = (họ xương ≥ 0,5 như bộ đo) × dốc dọc trục quanh đoạn [tu, den] của vùng.
//! - `lam_muot`: Laplace đều có trọng mặt nạ (gỡ nếp gấp / tam giác lật, kéo đều cạnh), rồi
//! - `giu_canh`: thư giãn kéo cạnh về độ dài lúc nghỉ (biến thể cho vùng tam giác bẹp / cạnh co giãn), rồi
//! - `thoi`: thổi theo pháp tuyến × trọng số, dò α (cát tuyến) để V/V0 của vùng về đích (bù co do làm mượt/LBS);
//!   trọng số = mặt nạ (thổi đều) hoặc `trong_bu` (chỉ bù chỗ lõm — chặn lồi mm khi thổi thể tích).

use xuong_do_da::kieu::VungKhop;
use xuong_do_da::the_tich::the_tich_kin;
use xuong_do_da::vung::{doc_truc_f64, ho, tam_doan};
use xuong_kieu::kieu::{phap_tuyen, NhanVat, Vec3};

/// Kề đỉnh CSR (`xuong_kieu::kieu::ke_dinh`).
pub struct Ke {
    pub con_tro: Vec<u32>,
    pub ke: Vec<u32>,
}

impl Ke {
    pub fn moi(nv: &NhanVat) -> Ke {
        let (con_tro, ke) = xuong_kieu::kieu::ke_dinh(&nv.tam, nv.dinh.len());
        Ke { con_tro, ke }
    }
}

/// Mặt nạ thưa (đỉnh, m ∈ (0, 1]) của vùng: m = clamp(2·w_họ − 0,5)·dốc(t), t = toạ độ dọc trục (bội dài xương);
/// dốc = 1 trong [tu, den], giảm tuyến tính về 0 ở khoảng `mo` ngoài hai đầu.
pub fn mat_na(nv: &NhanVat, vung: &VungKhop, mo: f64) -> Vec<(u32, f32)> {
    let Some(da) = nv.da.as_ref().filter(|_| vung.xuong < nv.khung.so_xuong()) else { return Vec::new() };
    let h = ho(&nv.khung, vung.xuong);
    let t = doc_truc_f64(nv, vung.xuong, &nv.dinh);
    let (tu, den) = (vung.tu as f64, vung.den as f64);
    let mut ra = Vec::new();
    for (v, &tv) in t.iter().enumerate().take(nv.dinh.len().min(da.so_dinh())) {
        let doc = if tv < tu { 1.0 - (tu - tv) / mo } else if tv > den { 1.0 - (tv - den) / mo } else { 1.0 };
        if doc <= 0.0 {
            continue;
        }
        let (xs, ws) = da.hang(v);
        let w: f64 = xs.iter().zip(ws).filter(|(x, _)| h.get(**x as usize) == Some(&true)).map(|(_, w)| *w as f64).sum();
        let m = ((2.0 * w - 0.5).clamp(0.0, 1.0) * doc) as f32;
        if m > 1e-4 {
            ra.push((v as u32, m));
        }
    }
    ra
}

/// Làm mượt Laplace đều `lan` lần, bước λ·m trên các đỉnh của mặt nạ (đỉnh khác đứng yên). `tam` = bộ đệm.
pub fn lam_muot(x: &mut [Vec3], mn: &[(u32, f32)], ke: &Ke, lan: usize, lam: f32, tam: &mut Vec<Vec3>) {
    for _ in 0..lan {
        tam.clear();
        for &(v, m) in mn {
            let (a, b) = (ke.con_tro[v as usize] as usize, ke.con_tro[v as usize + 1] as usize);
            let p = x[v as usize];
            if b == a {
                tam.push(p);
                continue;
            }
            let tb = ke.ke[a..b].iter().map(|&u| x[u as usize]).sum::<Vec3>() / (b - a) as f32;
            tam.push(p + (tb - p) * (lam * m));
        }
        for (k, &(v, _)) in mn.iter().enumerate() {
            x[v as usize] = tam[k];
        }
    }
}

/// Thư giãn GIỮ ĐỘ DÀI CẠNH `lan` lần (Jacobi, bước λ·m trên đỉnh mặt nạ): đích của đỉnh v = trung bình theo kề u
/// của x_u + hướng(x_v − x_u)·|nghỉ_v − nghỉ_u| — kéo mỗi cạnh về độ dài lúc nghỉ thay vì co về trọng tâm như Laplace.
pub fn giu_canh(x: &mut [Vec3], nghi: &[Vec3], mn: &[(u32, f32)], ke: &Ke, lan: usize, lam: f32, tam: &mut Vec<Vec3>) {
    for _ in 0..lan {
        tam.clear();
        for &(v, m) in mn {
            let (a, b) = (ke.con_tro[v as usize] as usize, ke.con_tro[v as usize + 1] as usize);
            let p = x[v as usize];
            if b == a {
                tam.push(p);
                continue;
            }
            let q = ke.ke[a..b]
                .iter()
                .map(|&u| x[u as usize] + (p - x[u as usize]).normalize_or_zero() * nghi[v as usize].distance(nghi[u as usize]))
                .sum::<Vec3>()
                / (b - a) as f32;
            tam.push(p + (q - p) * (lam * m));
        }
        for (k, &(v, _)) in mn.iter().enumerate() {
            x[v as usize] = tam[k];
        }
    }
}

/// Tam giác của vùng đo thể tích (chọn ở nghỉ, như bộ đo `the_tich::ti_le_the_tich`).
pub fn tam_vung(nv: &NhanVat, vung: &VungKhop) -> Vec<[u32; 3]> {
    tam_doan(nv, vung.xuong, vung.tu, vung.den).iter().map(|&k| nv.tam[k as usize]).collect()
}

/// Trọng số "bù lõm" (m): w_v = m_v·max(0, L − (r1 − r0)), r0 = |nghỉ_v − c0|, r1 = |x_v − c1| (c = (tâm khớp nghỉ,
/// tâm khớp ở tư thế), đúng đại lượng của thước lồi/lõm), L = `tran_loi` (m, lồi sẵn có của lưới tắt ở ô, ≥ 0).
/// Đỉnh bị LBS kéo lại gần tâm khớp được đẩy ra nhiều nhất; với α ≤ 1 không đỉnh nào bị đẩy quá mức lồi L sẵn có
/// ⇒ thổi thể tích mà không tạo lồi mới (chặn lồi mm).
pub fn trong_bu(x: &[Vec3], nghi: &[Vec3], mn: &[(u32, f32)], c: (Vec3, Vec3), tran_loi: f32) -> Vec<(u32, f32)> {
    mn.iter()
        .filter_map(|&(v, m)| {
            let d = tran_loi - (x[v as usize].distance(c.1) - nghi[v as usize].distance(c.0));
            (d > 1e-6).then_some((v, m * d))
        })
        .collect()
}

/// Kẹp lồi sau khi thổi: đỉnh v của mặt nạ có d = r1 − r0 (như `trong_bu`) vượt max(L, d trước khi thổi) bị kéo lùi
/// (nội suy tuyến tính giữa `truoc` — vị trí trước khi thổi, cùng thứ tự `mn` — và vị trí sau) cho tới đúng mức đó
/// ⇒ thổi không bao giờ làm lồi mm của vùng vượt lồi sẵn có.
pub fn kep_loi(x: &mut [Vec3], truoc: &[Vec3], nghi: &[Vec3], mn: &[(u32, f32)], c: (Vec3, Vec3), tran_loi: f32) {
    for (&(v, _), &p0) in mn.iter().zip(truoc) {
        let (v, r0) = (v as usize, nghi[v as usize].distance(c.0));
        let (d0, d1) = (p0.distance(c.1) - r0, x[v].distance(c.1) - r0);
        let lim = tran_loi.max(d0);
        if d1 > lim + 1e-7 {
            let t = ((lim - d0) / (d1 - d0)).clamp(0.0, 1.0);
            x[v] = p0 + (x[v] - p0) * t;
        }
    }
}

/// Thổi `x` theo pháp tuyến × trọng số `w` (đỉnh, hệ số) để V/V0 của vùng (tam giác `tv`, `v` = (V0, V/V0 đích))
/// về đích; α dò bằng cát tuyến trong `mien` = [thấp, cao]. Trả α đã dùng. `x` sửa tại chỗ; `phap` = bộ đệm.
/// Thổi đều cũ: w = mặt nạ, miền ±trần (m). Bù lõm: w = `trong_bu`, miền [0, 1].
pub fn thoi(x: &mut [Vec3], tam: &[[u32; 3]], w: &[(u32, f32)], tv: &[[u32; 3]], v: (f64, f64), mien: (f32, f32), phap: &mut Vec<Vec3>) -> f32 {
    let (v0, v_dich) = v;
    if tv.is_empty() || w.is_empty() || v0 <= 0.0 {
        return 0.0;
    }
    phap_tuyen(x, tam, phap);
    let goc: Vec<Vec3> = w.iter().map(|&(v, _)| x[v as usize]).collect();
    let dat = |x: &mut [Vec3], a: f32| -> f64 {
        for (k, &(v, m)) in w.iter().enumerate() {
            x[v as usize] = goc[k] + phap[v as usize] * (a * m);
        }
        the_tich_kin(x, tv) / v0 - v_dich
    };
    let (mut a0, mut f0) = (0.0f32, dat(x, 0.0));
    let mut a1 = 0.05 * if f0 < 0.0 { mien.1 } else { mien.0 };
    let mut f1 = dat(x, a1);
    for _ in 0..6 {
        if f1.abs() < 1e-5 || (f1 - f0).abs() < 1e-12 {
            break;
        }
        let a2 = (a1 as f64 - f1 * (a1 - a0) as f64 / (f1 - f0)).clamp(mien.0 as f64, mien.1 as f64) as f32;
        (a0, f0) = (a1, f1);
        a1 = a2;
        f1 = dat(x, a1);
    }
    a1
}
