//! "Họ" xương và chọn tam giác/đỉnh của đoạn [tu, den] quanh xương, chọn ở TƯ THẾ NGHỈ.
//! Chuyển từ Python: `do_da._ho`, `_dinh_ho`, `_doc_truc`, `tam_doan` (tính f64 như numpy).

use xuong_kieu::kieu::*;

/// f32 → f64 theo số thập phân ngắn nhất (−0,4f32 → −0,4 đúng như literal Python), để biên [tu, den]
/// so sánh giống hệt Python thay vì lệch 6e-9 do đổi kiểu nhị phân.
pub fn f64_gon(x: f32) -> f64 {
    x.to_string().parse().unwrap_or(x as f64)
}

/// Mặt nạ (theo xương) họ của xương `i`: `i` và con cháu, cha của `i`, và các xương phụ (lớp ≠ Chinh) là con của cha.
/// Đúng như Python: chỉ duyệt xương SAU `i` (xương phụ con của cha nằm trước `i` không vào họ).
pub fn ho(khung: &BoKhung, i: usize) -> Vec<bool> {
    let b = khung.so_xuong();
    let mut ho = vec![false; b];
    if i >= b {
        return ho;
    }
    let c = khung.xuong[i].cha;
    ho[i] = true;
    for j in i + 1..b {
        if let Some(p) = khung.xuong[j].cha {
            if ho[p] || (Some(p) == c && khung.xuong[j].lop != LopXuong::Chinh) {
                ho[j] = true;
            }
        }
    }
    if let Some(c) = c {
        ho[c] = true;
    }
    ho
}

/// Mặt nạ (theo đỉnh): đỉnh có tổng trọng số thuộc họ của xương `i` ≥ 0,5 (không có da → toàn false).
pub fn dinh_ho(nv: &NhanVat, i: usize) -> Vec<bool> {
    let Some(da) = &nv.da else {
        return vec![false; nv.dinh.len()];
    };
    let h = ho(&nv.khung, i);
    (0..nv.dinh.len())
        .map(|v| {
            if v >= da.so_dinh() {
                return false;
            }
            let (xs, ws) = da.hang(v);
            let tong: f64 = xs.iter().zip(ws).filter(|(&x, _)| h.get(x as usize) == Some(&true)).map(|(_, &w)| w as f64).sum();
            tong >= 0.5
        })
        .collect()
}

/// Toạ độ dọc trục (f64) xương `i` lúc nghỉ: (p − đầu)·cột Y / dai (0 = đầu, 1 = đuôi).
/// Xương `i` không có (khung rỗng/thiếu) → NaN cho mọi điểm (không thuộc đoạn nào), không panic.
pub fn doc_truc_f64(nv: &NhanVat, i: usize, diem: &[Vec3]) -> Vec<f64> {
    let Some(x) = nv.khung.xuong.get(i) else {
        return vec![f64::NAN; diem.len()];
    };
    let (dau, truc) = (x.nghi.col(3).truncate().as_dvec3(), x.nghi.col(1).truncate().as_dvec3());
    let dai = x.dai as f64;
    diem.iter().map(|p| (p.as_dvec3() - dau).dot(truc) / dai).collect()
}

/// Toạ độ dọc trục xương `i` lúc nghỉ (0 = đầu, 1 = đuôi; theo cột Y của `nghi`, chia `dai`).
pub fn doc_truc(nv: &NhanVat, i: usize, diem: &[Vec3]) -> Vec<f32> {
    doc_truc_f64(nv, i, diem).into_iter().map(|t| t as f32).collect()
}

/// Mặt nạ đỉnh: t ∈ [tu, den] (lúc nghỉ) và thuộc họ xương `i`.
fn mat_na_doan(nv: &NhanVat, i: usize, tu: f32, den: f32) -> Vec<bool> {
    if i >= nv.khung.so_xuong() {
        return vec![false; nv.dinh.len()];
    }
    let (tu, den) = (f64_gon(tu), f64_gon(den));
    let t = doc_truc_f64(nv, i, &nv.dinh);
    let h = dinh_ho(nv, i);
    t.iter().zip(&h).map(|(&t, &h)| t >= tu && t <= den && h).collect()
}

/// Chỉ số đỉnh của đoạn [tu, den] thuộc họ xương `i` (dùng cho bán kính lát, mỏm).
pub fn dinh_doan(nv: &NhanVat, i: usize, tu: f32, den: f32) -> Vec<u32> {
    mat_na_doan(nv, i, tu, den).iter().enumerate().filter(|(_, &b)| b).map(|(k, _)| k as u32).collect()
}

/// Chỉ số (trong `nv.tam`) các tam giác có cả 3 đỉnh trong đoạn [tu, den] và thuộc họ xương `i`.
pub fn tam_doan(nv: &NhanVat, i: usize, tu: f32, den: f32) -> Vec<u32> {
    let m = mat_na_doan(nv, i, tu, den);
    nv.tam
        .iter()
        .enumerate()
        .filter(|(_, t)| t.iter().all(|&v| m.get(v as usize) == Some(&true)))
        .map(|(k, _)| k as u32)
        .collect()
}
