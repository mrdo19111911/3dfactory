//! Bám thanh trượt (VAI-2.5): ghi mỗi đỉnh áo theo (tam giác thân, toạ độ trọng tâm, độ cao dọc pháp tuyến
//! nội suy của thân); khi thân đổi dáng (thanh trượt), dựng lại đỉnh áo:
//! p = Σ bary_k · x_k + cao · n̂(bary), n̂ = chuẩn hoá(Σ bary_k · n_k), n_k = pháp tuyến đỉnh thân.
//! Lúc bám: tam giác = tam giác gần nhất (cây hộp bao của `KcLuoi`), rồi giải Newton 3×3 (f64) tìm
//! (bary, cao) để công thức trên trả ĐÚNG p ở lưới gốc (bary có thể ra ngoài tam giác chút ít). Newton không
//! hội tụ → xấp xỉ bằng điểm gần nhất (đếm được qua `bam_luoi_dem`). Dùng chung cho proxy (lưới đẹp bám proxy).

use crate::kieu::{AnhXaBam, Manh, ThanMac, Vec3};
use xuong_kieu::lbs::phap_tuyen;
use xuong_va_cham::kc_luoi::{diem_gan_tam_giac, KcLuoi};

/// Số vòng Newton tối đa; dư |F| dưới `DU_NEWTON` (m) là hội tụ.
const VONG_NEWTON: usize = 12;
const DU_NEWTON: f64 = 1e-7;
/// Bary Newton nhỏ hơn mức này = ngoại suy quá xa → bỏ, dùng điểm gần nhất.
const BARY_THAP_NHAT: f64 = -0.25;

/// Kiểm lưới đầu vào: mọi đỉnh hữu hạn, chỉ số tam giác trong phạm vi. `ten` để ghi lỗi.
pub fn kiem_luoi(ten: &str, dinh: &[Vec3], tam: &[[u32; 3]]) -> Result<(), String> {
    if let Some(i) = dinh.iter().position(|p| !p.is_finite()) {
        return Err(format!("{ten}: đỉnh {i} không hữu hạn ({:?})", dinh[i]));
    }
    if let Some(t) = tam.iter().position(|t| t.iter().any(|&i| i as usize >= dinh.len())) {
        return Err(format!("{ten}: tam giác {t} = {:?} trỏ ra ngoài {} đỉnh", tam[t], dinh.len()));
    }
    Ok(())
}

/// Kiểm lưới đích có ít nhất một tam giác diện tích > 0 (toàn suy biến → lỗi).
pub fn kiem_khong_suy_bien(ten: &str, dinh: &[Vec3], tam: &[[u32; 3]]) -> Result<(), String> {
    let co = tam.iter().any(|t| {
        let [a, b, c] = t.map(|i| dinh[i as usize]);
        (b - a).cross(c - a).length_squared() > 0.0
    });
    if co { Ok(()) } else { Err(format!("{ten}: lưới rỗng hoặc mọi tam giác suy biến ({} tam giác)", tam.len())) }
}

/// Giải Newton (bary u, v của đỉnh b, c; h) cho a + u·e1 + v·e2 + h·N(u, v) = p, N = nội suy pháp tuyến
/// chưa chuẩn hoá. Trả (bary, cao = h·|N|) hoặc None nếu không hội tụ / ngoại suy quá xa.
pub(crate) fn giai_newton(p: Vec3, x: [Vec3; 3], n: [Vec3; 3], b0: Vec3) -> Option<(Vec3, f32)> {
    let d = |v: Vec3| [v.x as f64, v.y as f64, v.z as f64];
    let (xa, e1, e2) = (d(x[0]), d(x[1] - x[0]), d(x[2] - x[0]));
    let (na, f1, f2) = (d(n[0]), d(n[1] - n[0]), d(n[2] - n[0]));
    let pp = d(p);
    let (mut u, mut v) = (b0.y as f64, b0.z as f64);
    let nn = |u: f64, v: f64| [0, 1, 2].map(|k| na[k] + u * f1[k] + v * f2[k]);
    let n0 = nn(u, v);
    let n2 = n0.iter().map(|a| a * a).sum::<f64>();
    if !(n2 > 0.0) {
        return None;
    }
    let mut h = (0..3).map(|k| (pp[k] - xa[k] - u * e1[k] - v * e2[k]) * n0[k]).sum::<f64>() / n2;
    for _ in 0..VONG_NEWTON {
        let nv = nn(u, v);
        let f = [0, 1, 2].map(|k| xa[k] + u * e1[k] + v * e2[k] + h * nv[k] - pp[k]);
        if f.iter().map(|a| a * a).sum::<f64>().sqrt() < DU_NEWTON {
            let bary = Vec3::new((1.0 - u - v) as f32, u as f32, v as f32);
            let l = nv.iter().map(|a| a * a).sum::<f64>().sqrt();
            let ok = (1.0 - u - v).min(u).min(v) >= BARY_THAP_NHAT && l > 0.0 && h.is_finite();
            return ok.then_some((bary, (h * l) as f32));
        }
        let c1 = [0, 1, 2].map(|k| e1[k] + h * f1[k]);
        let c2 = [0, 1, 2].map(|k| e2[k] + h * f2[k]);
        let [du, dv, dh] = giai_3x3(c1, c2, nv, f)?;
        (u, v, h) = (u - du, v - dv, h - dh);
    }
    None
}

/// Giải [c1 c2 c3]·x = f (Cramer, f64); định thức ~0 → None.
fn giai_3x3(c1: [f64; 3], c2: [f64; 3], c3: [f64; 3], f: [f64; 3]) -> Option<[f64; 3]> {
    let det = |a: [f64; 3], b: [f64; 3], c: [f64; 3]| {
        a[0] * (b[1] * c[2] - b[2] * c[1]) - b[0] * (a[1] * c[2] - a[2] * c[1]) + c[0] * (a[1] * b[2] - a[2] * b[1])
    };
    let dt = det(c1, c2, c3);
    if !(dt.abs() > 1e-30) {
        return None;
    }
    Some([det(f, c2, c3) / dt, det(c1, f, c3) / dt, det(c1, c2, f) / dt])
}

/// Bám đỉnh `dinh` vào lưới đích; trả (ánh xạ, số đỉnh phải xấp xỉ vì Newton không hội tụ). Lỗi: đỉnh không
/// hữu hạn, chỉ số sai, lưới đích rỗng/toàn suy biến.
pub fn bam_luoi_dem(dinh: &[Vec3], dich_dinh: &[Vec3], dich_tam: &[[u32; 3]]) -> Result<(AnhXaBam, u32), String> {
    kiem_luoi("đỉnh bám", dinh, &[])?;
    kiem_luoi("lưới đích", dich_dinh, dich_tam)?;
    kiem_khong_suy_bien("lưới đích", dich_dinh, dich_tam)?;
    let kc = KcLuoi::moi(dich_dinh, dich_tam);
    let mut pt = Vec::new();
    phap_tuyen(dich_dinh, dich_tam, &mut pt);
    let n = dinh.len();
    let mut ax = AnhXaBam { tam_than: Vec::with_capacity(n), bary: Vec::with_capacity(n), cao: Vec::with_capacity(n) };
    let mut so_xap_xi = 0u32;
    for &p in dinh {
        let (q, ti) = kc.diem_gan(p);
        let t = dich_tam[ti as usize];
        let x = t.map(|i| dich_dinh[i as usize]);
        let nk = t.map(|i| pt[i as usize]);
        let b0 = diem_gan_tam_giac(p, x[0], x[1], x[2]).1;
        let (bary, cao) = giai_newton(p, x, nk, b0).unwrap_or_else(|| {
            so_xap_xi += 1;
            let nh = (b0.x * nk[0] + b0.y * nk[1] + b0.z * nk[2]).normalize_or(Vec3::Y);
            (b0, (p - q).dot(nh))
        });
        ax.tam_than.push(ti);
        ax.bary.push(bary);
        ax.cao.push(cao);
    }
    Ok((ax, so_xap_xi))
}

/// Bám đỉnh `dinh` vào lưới đích (`dich_dinh`, `dich_tam`). Đầu vào hỏng → panic kèm lý do (dùng
/// `bam_luoi_dem` để nhận `Err`).
pub fn bam_luoi(dinh: &[Vec3], dich_dinh: &[Vec3], dich_tam: &[[u32; 3]]) -> AnhXaBam {
    bam_luoi_dem(dinh, dich_dinh, dich_tam).unwrap_or_else(|e| panic!("bam_luoi: {e}")).0
}

/// Bám mảnh áo vào thân (trả lỗi thay vì panic).
pub fn thu_bam(m: &Manh, than: &ThanMac) -> Result<AnhXaBam, String> {
    bam_luoi_dem(&m.dinh, than.dinh, than.tam).map(|r| r.0)
}

/// Bám mảnh áo vào thân. Đầu vào hỏng → panic kèm lý do (dùng `thu_bam` để nhận `Err`).
pub fn bam(m: &Manh, than: &ThanMac) -> AnhXaBam {
    bam_luoi(&m.dinh, than.dinh, than.tam)
}

/// Dựng lại đỉnh áo trên thân mới (cùng topology `tam_than`).
pub fn ap_bam(ax: &AnhXaBam, dinh_than_moi: &[Vec3], tam_than: &[[u32; 3]]) -> Vec<Vec3> {
    let mut ra = vec![Vec3::ZERO; ax.tam_than.len()];
    ap_bam_vao(ax, dinh_than_moi, tam_than, &mut ra);
    ra
}

/// Như `ap_bam` nhưng ghi vào `ra` (`ra.len() == ax.tam_than.len()`). Cấp phát đúng một mảng pháp tuyến
/// đỉnh thân; muốn không cấp phát → tự tính pháp tuyến (`xuong_kieu::lbs::phap_tuyen`) rồi gọi `ap_bam_pt`.
/// Thân có đỉnh không hữu hạn → đỉnh áo liên quan ra NaN (không che), đếm bằng giá trị trả của `ap_bam_pt`.
pub fn ap_bam_vao(ax: &AnhXaBam, dinh_than_moi: &[Vec3], tam_than: &[[u32; 3]], ra: &mut [Vec3]) {
    let mut pt = Vec::new();
    phap_tuyen(dinh_than_moi, tam_than, &mut pt);
    ap_bam_pt(ax, dinh_than_moi, tam_than, &pt, ra);
}

/// Lõi áp bám, không cấp phát: `pt` = pháp tuyến đỉnh thân mới. Trả số đỉnh áo ra không hữu hạn.
pub fn ap_bam_pt(ax: &AnhXaBam, dinh: &[Vec3], tam: &[[u32; 3]], pt: &[Vec3], ra: &mut [Vec3]) -> u32 {
    assert_eq!(ra.len(), ax.tam_than.len(), "ap_bam: ra phải cùng số đỉnh với ánh xạ");
    let mut hong = 0u32;
    for (i, o) in ra.iter_mut().enumerate() {
        let t = tam[ax.tam_than[i] as usize];
        let b = ax.bary[i];
        let [a, bb, c] = t.map(|k| k as usize);
        let x = b.x * dinh[a] + b.y * dinh[bb] + b.z * dinh[c];
        let n = (b.x * pt[a] + b.y * pt[bb] + b.z * pt[c]).normalize();
        *o = x + ax.cao[i] * n;
        hong += (!o.is_finite()) as u32;
    }
    hong
}
