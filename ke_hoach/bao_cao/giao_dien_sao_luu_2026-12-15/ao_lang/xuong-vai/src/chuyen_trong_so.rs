//! Chuyển trọng số da thân → mảnh áo (VAI-2.4): đỉnh khớp tốt (cách thân ≤ `KC_KHOP_TOT`, pháp tuyến áo cùng
//! hướng pháp tuyến thân nội suy, cos ≥ `COS_KHOP_TOT`) nhận trực tiếp trọng số nội suy trọng tâm của tam giác
//! thân gần nhất (cây hộp bao của `KcLuoi`); còn lại nội suy Laplacian (Gauss–Seidel `VONG_LAPLACE` vòng, thứ tự
//! đỉnh cố định) từ đỉnh khớp tốt qua cạnh áo. Kết quả: Da CSR theo khung thân, mỗi hàng ≤ `SO_XUONG_TOI_DA`
//! xương, Σw = 1 (± `nguong::TONG_TRONG_SO`, chuẩn hoá ở f64), xếp giảm dần (hoà → chỉ số xương nhỏ trước).

use crate::bam_truot::{kiem_khong_suy_bien, kiem_luoi};
use crate::kieu::{Da, Manh, ThanMac, Vec3};
use crate::trong_so_sach::{lam_sach, ThamSoSach};
use xuong_kieu::lbs::phap_tuyen;
use xuong_va_cham::kc_luoi::{diem_gan_tam_giac, KcLuoi};

/// Số xương tối đa mỗi đỉnh áo (câu hỏi mở 01_loi_nguon #4: 0 hay 8; xuất GLB cắt 4 là việc của XUAT).
pub const SO_XUONG_TOI_DA: usize = 8;
/// Khớp tốt: khoảng cách tới thân tối đa (m) và cos góc pháp tuyến áo–thân tối thiểu.
pub const KC_KHOP_TOT: f32 = 0.05;
pub const COS_KHOP_TOT: f32 = 0.5;
/// Số vòng Gauss–Seidel cho đỉnh khớp kém.
pub const VONG_LAPLACE: usize = 64;

/// Kết quả chi tiết: da + số đỉnh khớp tốt / phải nội suy Laplacian.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KetQuaChuyen {
    pub da: Da,
    pub so_khop_tot: u32,
    pub so_laplace: u32,
}

/// Trọng số trực tiếp (thưa, xếp theo chỉ số xương) + cờ khớp tốt của mỗi đỉnh áo.
fn truc_tiep(m: &Manh, than: &ThanMac) -> (Vec<Vec<(u32, f32)>>, Vec<bool>) {
    let kc = KcLuoi::moi(than.dinh, than.tam);
    let (mut pt_than, mut pt_ao) = (Vec::new(), Vec::new());
    phap_tuyen(than.dinh, than.tam, &mut pt_than);
    phap_tuyen(&m.dinh, &m.tam, &mut pt_ao);
    let mut hang = Vec::with_capacity(m.dinh.len());
    let mut tot = Vec::with_capacity(m.dinh.len());
    for (i, &p) in m.dinh.iter().enumerate() {
        let (q, ti) = kc.diem_gan(p);
        let t = than.tam[ti as usize];
        let [a, b, c] = t.map(|k| than.dinh[k as usize]);
        let w = diem_gan_tam_giac(p, a, b, c).1.to_array();
        let nb = (0..3).fold(Vec3::ZERO, |s, k| s + w[k] * pt_than[t[k] as usize]).normalize_or_zero();
        let cung_huong = m.tam.is_empty() || pt_ao[i].dot(nb) >= COS_KHOP_TOT;
        tot.push((p - q).length() <= KC_KHOP_TOT && cung_huong);
        let mut h: Vec<(u32, f32)> = Vec::with_capacity(6);
        for k in 0..3 {
            let (xs, ws) = than.da.hang(t[k] as usize);
            h.extend(xs.iter().zip(ws).map(|(&x, &v)| (x, w[k] * v)));
        }
        hang.push(gop_theo_xuong(h));
    }
    (hang, tot)
}

/// Gộp ô cùng xương (sắp theo chỉ số xương, cộng theo thứ tự cố định), bỏ ô ≤ 0.
pub(crate) fn gop_theo_xuong(mut h: Vec<(u32, f32)>) -> Vec<(u32, f32)> {
    h.sort_by_key(|e| e.0);
    let mut ra: Vec<(u32, f32)> = Vec::with_capacity(h.len());
    for (x, w) in h {
        match ra.last_mut() {
            Some(l) if l.0 == x => l.1 += w,
            _ => ra.push((x, w)),
        }
    }
    ra.retain(|e| e.1 > 0.0);
    ra
}

/// Danh sách kề (CSR) theo cạnh tam giác áo, đã khử trùng, láng giềng tăng dần.
fn ke_dinh(n: usize, tam: &[[u32; 3]]) -> (Vec<u32>, Vec<u32>) {
    let mut canh: Vec<(u32, u32)> = Vec::with_capacity(tam.len() * 6);
    for t in tam {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            canh.push((a, b));
            canh.push((b, a));
        }
    }
    canh.sort_unstable();
    canh.dedup();
    let mut ct = vec![0u32; n + 1];
    for &(a, _) in &canh {
        ct[a as usize + 1] += 1;
    }
    for i in 0..n {
        ct[i + 1] += ct[i];
    }
    (ct, canh.into_iter().map(|e| e.1).collect())
}

/// Nội suy Laplacian cho đỉnh khớp kém: ma trận dày chỉ trên các xương có mặt (cột nén), Gauss–Seidel.
fn laplace(hang: &mut [Vec<(u32, f32)>], tot: &[bool], tam: &[[u32; 3]]) {
    let kem: Vec<usize> = (0..hang.len()).filter(|&i| !tot[i]).collect();
    if kem.is_empty() || kem.len() == hang.len() {
        return; // không có đỉnh khớp tốt làm biên → giữ trọng số trực tiếp.
    }
    let mut cot: Vec<u32> = hang.iter().flatten().map(|e| e.0).collect();
    cot.sort_unstable();
    cot.dedup();
    let nc = cot.len();
    let mut vi_tri = vec![usize::MAX; hang.len()];
    let mut day = vec![0.0f32; kem.len() * nc];
    for (r, &i) in kem.iter().enumerate() {
        vi_tri[i] = r;
        for &(x, w) in &hang[i] {
            day[r * nc + cot.binary_search(&x).unwrap()] = w;
        }
    }
    let (ct, ke) = ke_dinh(hang.len(), tam);
    let mut tong = vec![0.0f32; nc];
    for _ in 0..VONG_LAPLACE {
        for (r, &i) in kem.iter().enumerate() {
            let lg = &ke[ct[i] as usize..ct[i + 1] as usize];
            if lg.is_empty() {
                continue;
            }
            tong.iter_mut().for_each(|v| *v = 0.0);
            for &j in lg {
                let j = j as usize;
                if tot[j] {
                    for &(x, w) in &hang[j] {
                        tong[cot.binary_search(&x).unwrap()] += w;
                    }
                } else {
                    let rj = vi_tri[j];
                    tong.iter_mut().zip(&day[rj * nc..rj * nc + nc]).for_each(|(s, v)| *s += v);
                }
            }
            let k = 1.0 / lg.len() as f32;
            day[r * nc..r * nc + nc].iter_mut().zip(&tong).for_each(|(d, s)| *d = s * k);
        }
    }
    for (r, &i) in kem.iter().enumerate() {
        hang[i] = (0..nc).filter(|&c| day[r * nc + c] > 0.0).map(|c| (cot[c], day[r * nc + c])).collect();
    }
}

/// Hàng thưa → CSR: xếp giảm dần (hoà → xương nhỏ trước), giữ ≤ `SO_XUONG_TOI_DA`, chuẩn hoá f64.
pub(crate) fn ra_da(hang: &[Vec<(u32, f32)>]) -> Da {
    let mut da = Da { con_tro: Vec::with_capacity(hang.len() + 1), xuong: Vec::new(), trong_so: Vec::new() };
    da.con_tro.push(0);
    for h in hang {
        let mut h = h.clone();
        h.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        h.truncate(SO_XUONG_TOI_DA);
        let tong: f64 = h.iter().map(|e| e.1 as f64).sum();
        for (x, w) in h {
            da.xuong.push(x);
            da.trong_so.push((w as f64 / tong) as f32);
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    da
}

/// Chuyển trọng số, trả lỗi khi: đỉnh áo/thân không hữu hạn, chỉ số tam giác sai, thân rỗng/toàn suy biến,
/// da thân sai số đỉnh hoặc có trọng số không hữu hạn.
pub fn thu_chuyen_trong_so(m: &Manh, than: &ThanMac) -> Result<KetQuaChuyen, String> {
    kiem_luoi("áo", &m.dinh, &m.tam)?;
    kiem_luoi("thân", than.dinh, than.tam)?;
    kiem_khong_suy_bien("thân", than.dinh, than.tam)?;
    if than.da.so_dinh() != than.dinh.len() {
        return Err(format!("da thân có {} đỉnh, lưới thân {}", than.da.so_dinh(), than.dinh.len()));
    }
    if than.da.trong_so.iter().any(|w| !w.is_finite() || *w < 0.0) {
        return Err("da thân có trọng số âm hoặc không hữu hạn".into());
    }
    let (mut hang, tot) = truc_tiep(m, than);
    laplace(&mut hang, &tot, &m.tam);
    let so_khop_tot = tot.iter().filter(|&&t| t).count() as u32;
    let so_laplace = m.dinh.len() as u32 - so_khop_tot;
    let da = lam_sach(&ra_da(&hang), &m.dinh, &m.tam, (than.dinh, than.tam, than.da), &ThamSoSach::default());
    Ok(KetQuaChuyen { da, so_khop_tot, so_laplace })
}

/// Da cho mảnh `m` (số đỉnh = `m.dinh.len()`). Đầu vào hỏng → panic kèm lý do (dùng `thu_chuyen_trong_so`
/// để nhận `Err`).
pub fn chuyen_trong_so(m: &Manh, than: &ThanMac) -> Da {
    thu_chuyen_trong_so(m, than).unwrap_or_else(|e| panic!("chuyen_trong_so: {e}")).da
}

/// Da cho mảnh CỨNG: mọi đỉnh nghe đúng một xương `xuong` với trọng số 1.
pub fn da_mot_xuong(so_dinh: usize, xuong: u32) -> Da {
    Da {
        con_tro: (0..=so_dinh as u32).collect(),
        xuong: vec![xuong; so_dinh],
        trong_so: vec![1.0; so_dinh],
    }
}
