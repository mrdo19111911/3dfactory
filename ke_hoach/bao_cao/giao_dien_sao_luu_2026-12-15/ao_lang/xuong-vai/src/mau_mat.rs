//! Ràng buộc MẪU MẶT của vừa dáng (VAI-2.8): đỉnh áo ôm đã ở ngoài da nhưng MẶT tam giác vẫn cắt qua da
//! (tam giác dài bắc qua vùng cong/lồi hoặc bắc cầu khe). Đo bằng mẫu mặt: trọng tâm + 3 trung điểm cạnh.
//!
//! Luật chung: mẫu có kc < `ho` → cần dời mẫu một đoạn (ho − kc) dọc pháp tuyến kc; chia cho ba đỉnh theo toạ
//! độ trọng tâm (nghiệm bình phương tối thiểu: Δv_i = w_i·δ / Σw²). Jacobi: cộng dồn mọi mẫu, trung bình có
//! trọng số w_i mỗi đỉnh, làm trơn độ dời một lượt trên lưới (không gãy nếp), chặn tổng độ dời mỗi đỉnh
//! `tran_doi` (không thổi phồng; phần còn lại BÁO, không che), rồi đẩy lại đỉnh ra ≥ khoảng hở
//! (`day_ao_dem`) → không đỉnh nào chui vào da. Thứ tự tam giác/đỉnh cố định, không HashMap → lặp lại bit.
//! Mẫu bắc cầu khe sâu hàng chục mm (cạnh nối hai phần thân) không sửa được bằng dời đỉnh trong trần.

use crate::day_ao::day_ao_dem;
use crate::kieu::{TruongKc, Vec3};
use crate::vua_dang_tron::KeDinh;

/// Toạ độ trọng tâm 4 mẫu mỗi tam giác (trọng tâm, trung điểm ab, bc, ca).
const MAU: [[f32; 3]; 4] = [[1.0 / 3.0; 3], [0.5, 0.5, 0.0], [0.0, 0.5, 0.5], [0.5, 0.0, 0.5]];

/// Tham số (mét).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoMau {
    /// Khoảng hở đích tại mẫu mặt (nhỏ hơn khoảng hở đỉnh: chỉ cần mặt không cắt da).
    pub ho: f32,
    pub luot: u32,
    /// Trần tổng độ dời mỗi đỉnh.
    pub tran_doi: f32,
    /// Hệ số làm trơn độ dời với láng giềng (0 = tắt).
    pub tron: f32,
}

impl Default for ThamSoMau {
    fn default() -> Self {
        ThamSoMau { ho: 0.001, luot: 8, tran_doi: 0.02, tron: 0.25 }
    }
}

/// Số đo bước mẫu mặt.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SoDoMau {
    /// Số mẫu dưới da (kc < 0) trước / sau.
    pub lun_truoc: u32,
    pub lun_sau: u32,
    /// Số mẫu còn dưới khoảng hở đích sau.
    pub duoi_ho_sau: u32,
    /// Độ dời tổng mỗi đỉnh (mm): p50 / max trên đỉnh có dời; số đỉnh chạm trần.
    pub doi_p50_mm: f32,
    pub doi_max_mm: f32,
    pub so_cham_tran: u32,
    /// Diện tích tam giác trước / sau (m²).
    pub dien_tich_truoc: f32,
    pub dien_tich_sau: f32,
}

/// Số mẫu mặt có kc < `nguong` (kc không hữu hạn: bỏ qua).
pub fn dem_mau(dinh: &[Vec3], tam: &[[u32; 3]], kc: &dyn TruongKc, nguong: f32) -> u32 {
    let mut dem = 0;
    for t in tam {
        let [a, b, c] = t.map(|i| dinh[i as usize]);
        for w in MAU {
            let d = kc.kc(a * w[0] + b * w[1] + c * w[2]).0;
            dem += (d < nguong) as u32;
        }
    }
    dem
}

/// Tổng diện tích tam giác (cộng f64 theo thứ tự).
pub fn dien_tich(dinh: &[Vec3], tam: &[[u32; 3]]) -> f32 {
    let mut s = 0.0f64;
    for t in tam {
        let [a, b, c] = t.map(|i| dinh[i as usize]);
        s += 0.5 * (b - a).cross(c - a).length() as f64;
    }
    s as f32
}

/// Bộ nhớ kc của mẫu mỗi tam giác (chỉ đo lại tam giác có đỉnh đã dời → nhanh).
struct NhoMau {
    d: Vec<[f32; 4]>,
    n: Vec<[Vec3; 4]>,
}

fn do_lai(nho: &mut NhoMau, k: usize, v: [Vec3; 3], kc: &dyn TruongKc) {
    for (j, w) in MAU.iter().enumerate() {
        let (d, n) = if v[0].is_finite() && v[1].is_finite() && v[2].is_finite() {
            kc.kc(v[0] * w[0] + v[1] * w[1] + v[2] * w[2])
        } else {
            (f32::NAN, Vec3::ZERO)
        };
        (nho.d[k][j], nho.n[k][j]) = (d, n);
    }
}

fn dem_nho(nho: &NhoMau, nguong: f32) -> u32 {
    nho.d.iter().flatten().filter(|&&d| d < nguong).count() as u32
}

/// Cộng dồn độ dời mong muốn từ mọi mẫu vi phạm (đọc bộ nhớ), trung bình có trọng số mỗi đỉnh vào `dv`.
fn gop(tam: &[[u32; 3]], nho: &NhoMau, ho: f32, dv: &mut [Vec3], wt: &mut [f32]) -> u32 {
    dv.fill(Vec3::ZERO);
    wt.fill(0.0);
    let mut vp = 0;
    for (k, t) in tam.iter().enumerate() {
        for (j, w) in MAU.iter().enumerate() {
            let (d, n) = (nho.d[k][j], nho.n[k][j]);
            if !(d < ho) || !n.is_finite() {
                continue;
            }
            vp += 1;
            let tong2 = w[0] * w[0] + w[1] * w[1] + w[2] * w[2];
            for a in 0..3 {
                if w[a] > 0.0 {
                    let i = t[a] as usize;
                    dv[i] += (w[a] * w[a] * (ho - d) / tong2) * n;
                    wt[i] += w[a];
                }
            }
        }
    }
    for i in 0..dv.len() {
        if wt[i] > 0.0 {
            dv[i] /= wt[i];
        }
    }
    vp
}

/// Ràng buộc mẫu mặt trên một mảnh ôm (luật ở đầu tệp). `khoang` = khoảng hở đỉnh.
pub fn mau_mat(dinh: &mut [Vec3], tam: &[[u32; 3]], ke: &KeDinh, kc: &dyn TruongKc, khoang: f32, ts: &ThamSoMau) -> SoDoMau {
    let n = dinh.len();
    let goc = dinh.to_vec();
    let mut s = SoDoMau { dien_tich_truoc: dien_tich(dinh, tam), ..Default::default() };
    let mut nho = NhoMau { d: vec![[f32::NAN; 4]; tam.len()], n: vec![[Vec3::ZERO; 4]; tam.len()] };
    for (k, t) in tam.iter().enumerate() {
        do_lai(&mut nho, k, t.map(|i| dinh[i as usize]), kc);
    }
    s.lun_truoc = dem_nho(&nho, 0.0);
    let (mut dv, mut wt, mut tron) = (vec![Vec3::ZERO; n], vec![0.0f32; n], vec![Vec3::ZERO; n]);
    for luot in 0..=ts.luot {
        if gop(tam, &nho, ts.ho, &mut dv, &mut wt) == 0 || luot == ts.luot {
            break;
        }
        let truoc = dinh.to_vec();
        for i in 0..n {
            let ds = ke.cua(i);
            let tb = if ds.is_empty() { dv[i] } else { ds.iter().fold(Vec3::ZERO, |a, &j| a + dv[j as usize]) / ds.len() as f32 };
            tron[i] = dv[i] * (1.0 - ts.tron) + tb * ts.tron;
            if tron[i] == Vec3::ZERO || !dinh[i].is_finite() {
                continue;
            }
            let tong = dinh[i] + tron[i] - goc[i];
            let l = tong.length();
            dinh[i] = if l > ts.tran_doi { goc[i] + tong * (ts.tran_doi / l) } else { goc[i] + tong };
        }
        // Đẩy lại ra ≥ khoảng hở chỉ các đỉnh đã dời; đo lại tam giác có đỉnh dời.
        let doi: Vec<usize> = (0..n).filter(|&i| dinh[i] != truoc[i]).collect();
        let mut tap: Vec<Vec3> = doi.iter().map(|&i| dinh[i]).collect();
        day_ao_dem(&mut tap, kc, khoang);
        for (&i, p) in doi.iter().zip(tap) {
            dinh[i] = p;
        }
        let mut da_doi = vec![false; n];
        doi.iter().for_each(|&i| da_doi[i] = dinh[i] != truoc[i]);
        for (k, t) in tam.iter().enumerate() {
            if t.iter().any(|&i| da_doi[i as usize]) {
                do_lai(&mut nho, k, t.map(|i| dinh[i as usize]), kc);
            }
        }
    }
    let mut doi: Vec<f32> = (0..n).map(|i| (dinh[i] - goc[i]).length()).filter(|&l| l > 1e-9).collect();
    doi.sort_by(|a, b| a.total_cmp(b));
    s.doi_p50_mm = doi.get(doi.len() / 2).map_or(0.0, |l| l * 1000.0);
    s.doi_max_mm = doi.last().map_or(0.0, |l| l * 1000.0);
    s.so_cham_tran = doi.iter().filter(|&&l| l >= ts.tran_doi - 1e-6).count() as u32;
    s.lun_sau = dem_nho(&nho, 0.0);
    s.duoi_ho_sau = dem_nho(&nho, ts.ho);
    s.dien_tich_sau = dien_tich(dinh, tam);
    s
}
