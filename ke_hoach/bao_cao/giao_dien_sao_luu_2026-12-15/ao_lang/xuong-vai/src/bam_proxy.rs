//! Bám lưới đẹp vào proxy (VAI-3.2). Proxy gộp đỉnh hay có tam giác gập/pháp tuyến đỉnh lệch, nên Newton của
//! `bam_truot` trên MỘT tam giác gần nhất hay trượt. Ở đây thử Newton trên tam giác gần nhất (cây hộp bao của
//! `KcLuoi`) rồi trên mọi tam giác của vòng 1 quanh 3 đỉnh của nó (CSR đỉnh → tam giác); nhận nghiệm có |cao|
//! nhỏ nhất. Không tam giác nào hội tụ → điểm gần nhất + cao dọc pháp tuyến nội suy (đếm `so_xap_xi`).
//! Công thức dựng lại y hệt `bam_truot::ap_bam` nên `AnhXaBam` dùng chung; cộng thêm PHẦN DƯ (p gốc − dựng lại)
//! lưu trong khung tam giác (`khung_tam`) khi dư > `DU_BO_QUA` → ở tư thế nghỉ dựng lại đúng mọi đỉnh (kể cả
//! đỉnh xấp xỉ ở góc nhọn/mép), khi proxy biến dạng phần dư đi theo khung tam giác.
//!
//! PHÁP TUYẾN ĐỈNH YẾU (gói sửa VAI-3.5): đỉnh proxy ở chỗ gập kín có các pháp tuyến mặt gần triệt tiêu nhau
//! (|Σ n_t| / Σ |n_t| < `TIN_PT_MIN`, đo được 1e-5) → hướng pháp tuyến đỉnh chỉ do làm tròn quyết định, xoay
//! proxy là hướng đổi tuỳ ý → lưới đẹp lệch tới 8,6 mm khi proxy CHUYỂN ĐỘNG CỨNG. Đỉnh đẹp bám vào tam giác có
//! đỉnh như vậy (trọng số > 0) bỏ phần "cao × pháp tuyến nội suy" (cao = 0), giữ TOÀN BỘ độ lệch trong khung
//! tam giác (luôn xác định với tam giác không suy biến) → đồng biến với chuyển động cứng tới sai số làm tròn.

use crate::bam_truot::{giai_newton, kiem_khong_suy_bien, kiem_luoi};
use crate::kieu::{AnhXaBam, Vec3};
use xuong_kieu::lbs::phap_tuyen;
use xuong_va_cham::kc_luoi::{diem_gan_tam_giac, KcLuoi};

/// CSR đỉnh → tam giác (thứ tự tam giác tăng dần).
fn dinh_tam(so_dinh: usize, tam: &[[u32; 3]]) -> (Vec<u32>, Vec<u32>) {
    let mut con_tro = vec![0u32; so_dinh + 1];
    tam.iter().flatten().for_each(|&i| con_tro[i as usize + 1] += 1);
    for i in 0..so_dinh {
        con_tro[i + 1] += con_tro[i];
    }
    let mut ghi = con_tro.clone();
    let mut ds = vec![0u32; tam.len() * 3];
    for (ti, t) in tam.iter().enumerate() {
        for &i in t {
            ds[ghi[i as usize] as usize] = ti as u32;
            ghi[i as usize] += 1;
        }
    }
    (con_tro, ds)
}

/// Phần dư nhỏ hơn mức này (m) coi là 0 (không lưu, không cần khung).
pub const DU_BO_QUA: f32 = 1e-5;
/// Độ tin pháp tuyến đỉnh tối thiểu |Σ n_t| / Σ |n_t| (sai hướng do làm tròn ~1e-7 / độ tin; × cao ≤ 5 cm
/// phải ≪ 1 mm).
pub const TIN_PT_MIN: f32 = 1e-3;

/// Độ tin pháp tuyến mỗi đỉnh: |Σ n_t| / Σ |n_t| (n_t = tích có hướng chưa chuẩn hoá, như `phap_tuyen`).
pub fn do_tin_phap_tuyen(dinh: &[Vec3], tam: &[[u32; 3]]) -> Vec<f32> {
    let (mut tong, mut do_lon) = (vec![Vec3::ZERO; dinh.len()], vec![0f32; dinh.len()]);
    for t in tam {
        let [a, b, c] = t.map(|i| i as usize);
        let n = (dinh[b] - dinh[a]).cross(dinh[c] - dinh[a]);
        for i in [a, b, c] {
            tong[i] += n;
            do_lon[i] += n.length();
        }
    }
    tong.iter().zip(&do_lon).map(|(t, &l)| if l > 0.0 { t.length() / l } else { 0.0 }).collect()
}

/// Dựng lại đỉnh đẹp (như `bam_truot::ap_bam_pt`, cùng phép tính từng bit) nhưng đỉnh cao = 0 KHÔNG dùng
/// pháp tuyến nội suy (tránh 0 × NaN khi pháp tuyến nội suy triệt tiêu). `pt` = pháp tuyến đỉnh proxy.
pub fn ap_bam_proxy(ax: &AnhXaBam, dinh: &[Vec3], tam: &[[u32; 3]], pt: &[Vec3], ra: &mut [Vec3]) {
    for (i, o) in ra.iter_mut().enumerate() {
        let [a, bb, c] = tam[ax.tam_than[i] as usize].map(|k| k as usize);
        let b = ax.bary[i];
        let x = b.x * dinh[a] + b.y * dinh[bb] + b.z * dinh[c];
        *o = if ax.cao[i] == 0.0 { x } else { x + ax.cao[i] * (b.x * pt[a] + b.y * pt[bb] + b.z * pt[c]).normalize() };
    }
}

/// Khung trực chuẩn của tam giác (e1 dọc cạnh 0→1, e2, pháp tuyến). Tam giác suy biến → NaN (không che).
pub fn khung_tam(x: [Vec3; 3]) -> [Vec3; 3] {
    let e1 = (x[1] - x[0]).normalize();
    let n = (x[1] - x[0]).cross(x[2] - x[0]).normalize();
    [e1, n.cross(e1), n]
}

/// Cộng phần dư khung vào đỉnh dựng lại `ra` (`lech` rỗng → không làm gì; dư 0 → bỏ qua, không cần khung).
pub fn cong_lech(ax: &AnhXaBam, lech: &[Vec3], dinh: &[Vec3], tam: &[[u32; 3]], ra: &mut [Vec3]) {
    for ((o, l), &ti) in ra.iter_mut().zip(lech).zip(&ax.tam_than) {
        if *l != Vec3::ZERO {
            let k = khung_tam(tam[ti as usize].map(|i| dinh[i as usize]));
            *o += k[0] * l.x + k[1] * l.y + k[2] * l.z;
        }
    }
}

/// Bám `dinh` vào lưới proxy; trả (ánh xạ, phần dư khung mỗi đỉnh, số đỉnh phải xấp xỉ, dư lớn nhất m). Lỗi:
/// đầu vào không hữu hạn/chỉ số sai/suy biến. Đỉnh bám vào tam giác có pháp tuyến đỉnh yếu → cao = 0 (xem đầu file).
pub fn bam_vao_proxy(dinh: &[Vec3], pd: &[Vec3], pt_tam: &[[u32; 3]]) -> Result<(AnhXaBam, Vec<Vec3>, u32, f32), String> {
    kiem_luoi("đỉnh bám", dinh, &[])?;
    kiem_luoi("proxy", pd, pt_tam)?;
    kiem_khong_suy_bien("proxy", pd, pt_tam)?;
    let kc = KcLuoi::moi(pd, pt_tam);
    let mut pt = Vec::new();
    phap_tuyen(pd, pt_tam, &mut pt);
    let (con_tro, ds) = dinh_tam(pd.len(), pt_tam);
    let n = dinh.len();
    let mut ax = AnhXaBam { tam_than: Vec::with_capacity(n), bary: Vec::with_capacity(n), cao: Vec::with_capacity(n) };
    let mut xap_xi = 0u32;
    let mut ung_vien: Vec<u32> = Vec::new();
    for &p in dinh {
        let (q, t0) = kc.diem_gan(p);
        ung_vien.clear();
        ung_vien.push(t0);
        for &v in &pt_tam[t0 as usize] {
            ung_vien.extend_from_slice(&ds[con_tro[v as usize] as usize..con_tro[v as usize + 1] as usize]);
        }
        ung_vien[1..].sort_unstable();
        let mut tot: Option<(u32, Vec3, f32)> = None;
        for (k, &ti) in ung_vien.iter().enumerate() {
            if (k > 1 && ung_vien[k - 1] == ti) || (k > 0 && ti == t0) {
                continue;
            }
            let t = pt_tam[ti as usize];
            let x = t.map(|i| pd[i as usize]);
            let b0 = diem_gan_tam_giac(p, x[0], x[1], x[2]).1;
            if let Some((b, c)) = giai_newton(p, x, t.map(|i| pt[i as usize]), b0) {
                if tot.is_none_or(|(_, _, c0)| c.abs() < c0.abs()) {
                    tot = Some((ti, b, c));
                }
            }
        }
        let (ti, b, c) = tot.unwrap_or_else(|| {
            xap_xi += 1;
            let t = pt_tam[t0 as usize];
            let x = t.map(|i| pd[i as usize]);
            let b0 = diem_gan_tam_giac(p, x[0], x[1], x[2]).1;
            let nh = (b0.x * pt[t[0] as usize] + b0.y * pt[t[1] as usize] + b0.z * pt[t[2] as usize]).normalize_or(Vec3::Y);
            (t0, b0, (p - q).dot(nh))
        });
        ax.tam_than.push(ti);
        ax.bary.push(b);
        ax.cao.push(c);
    }
    let tin = do_tin_phap_tuyen(pd, pt_tam);
    for ((ti, b), c) in ax.tam_than.iter().zip(&ax.bary).zip(ax.cao.iter_mut()) {
        let t = pt_tam[*ti as usize];
        if [b.x, b.y, b.z].iter().zip(t).any(|(&w, i)| w != 0.0 && !(tin[i as usize] >= TIN_PT_MIN)) {
            *c = 0.0;
        }
    }
    // Phần dư: dựng lại bằng đúng công thức áp dụng rồi lấy hiệu, đổi sang khung tam giác.
    let mut dung = vec![Vec3::ZERO; n];
    ap_bam_proxy(&ax, pd, pt_tam, &pt, &mut dung);
    let mut du_max = 0.0f32;
    let lech: Vec<Vec3> = dinh
        .iter()
        .zip(&dung)
        .zip(&ax.tam_than)
        .map(|((&p, &q), &ti)| {
            let d = p - q;
            du_max = if d.is_nan() || du_max.is_nan() { f32::NAN } else { du_max.max(d.length()) };
            if d.length() <= DU_BO_QUA {
                return Vec3::ZERO;
            }
            let k = khung_tam(pt_tam[ti as usize].map(|i| pd[i as usize]));
            Vec3::new(d.dot(k[0]), d.dot(k[1]), d.dot(k[2]))
        })
        .collect();
    Ok((ax, lech, xap_xi, du_max))
}
