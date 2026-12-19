//! Thể tích lưới tam giác bằng định lý phân kỳ (f64 bên trong), mảnh hở được đóng bằng nắp quạt.
//! Chuyển từ Python: `do_da._the_tich_kin`, `do_da.the_tich_doan`, `do_da.ti_le_the_tich`.

use std::collections::{HashMap, HashSet};

use crate::kieu::VungKhop;
use xuong_kieu::kieu::*;

/// Gốc phân kỳ như Python: trung bình các đỉnh KHÔNG TRÙNG được tam giác dùng (`x[np.unique(tam)].mean(0)`).
fn goc_phan_ky(dinh: &[Vec3], tam: &[[u32; 3]]) -> DVec3 {
    let mut dung: Vec<u32> = tam.iter().flatten().copied().collect();
    dung.sort_unstable();
    dung.dedup();
    let tong: DVec3 = dung.iter().map(|&i| dinh[i as usize].as_dvec3()).sum();
    tong / dung.len().max(1) as f64
}

/// Σ (a−o)·((b−o)×(c−o)) (chưa chia 6).
fn tong_mat(dinh: &[Vec3], tam: &[[u32; 3]], o: DVec3) -> f64 {
    let lay = |i: u32| dinh[i as usize].as_dvec3() - o;
    tam.iter().map(|t| lay(t[0]).dot(lay(t[1]).cross(lay(t[2])))).sum()
}

/// Thể tích CÓ DẤU (m³) của lưới tam giác: Σ (a−o)·((b−o)×(c−o)) / 6, o = trung bình các đỉnh không trùng được
/// dùng (như Python, giảm sai số làm tròn khi lưới xa gốc). Lưới kín, tam giác ngược chiều kim đồng hồ nhìn từ
/// ngoài → dương; đảo chiều mọi tam giác → đổi dấu. Lưới hở: kết quả phụ thuộc `o` (cần nắp, xem `the_tich_kin`).
pub fn the_tich_co_dau(dinh: &[Vec3], tam: &[[u32; 3]]) -> f64 {
    if tam.is_empty() {
        return 0.0;
    }
    tong_mat(dinh, tam, goc_phan_ky(dinh, tam)) / 6.0
}

/// Cạnh biên có hướng (i, j): cạnh có hướng của tam giác mà cạnh ngược (j, i) không có. Giữ bội và thứ tự
/// như Python (`canh[~np.isin(khoá, khoá ngược)]`, cạnh 01 mọi tam giác, rồi 12, rồi 20).
pub fn canh_bien(tam: &[[u32; 3]]) -> Vec<(u32, u32)> {
    let canh: Vec<(u32, u32)> =
        [(0, 1), (1, 2), (2, 0)].iter().flat_map(|&(a, b)| tam.iter().map(move |t| (t[a], t[b]))).collect();
    let co: HashSet<(u32, u32)> = canh.iter().copied().collect();
    canh.into_iter().filter(|&(i, j)| !co.contains(&(j, i))).collect()
}

fn goc_cay(cha: &mut HashMap<u32, u32>, mut x: u32) -> u32 {
    while let Some(&p) = cha.get(&x) {
        if p == x {
            break;
        }
        let pp = *cha.get(&p).unwrap_or(&p);
        cha.insert(x, pp);
        x = p;
    }
    x
}

/// Nhóm cạnh biên theo thành phần liên thông (vô hướng) — mỗi nhóm là một "vòng" để đóng nắp.
pub fn vong_bien(bien: &[(u32, u32)]) -> Vec<Vec<(u32, u32)>> {
    let mut cha: HashMap<u32, u32> = HashMap::new();
    for &(i, j) in bien {
        cha.entry(i).or_insert(i);
        cha.entry(j).or_insert(j);
        let (a, b) = (goc_cay(&mut cha, i), goc_cay(&mut cha, j));
        if a != b {
            cha.insert(a.max(b), a.min(b));
        }
    }
    let mut nhom: HashMap<u32, usize> = HashMap::new();
    let mut ra: Vec<Vec<(u32, u32)>> = Vec::new();
    for &e in bien {
        let g = goc_cay(&mut cha, e.0);
        let k = *nhom.entry(g).or_insert_with(|| {
            ra.push(Vec::new());
            ra.len() - 1
        });
        ra[k].push(e);
    }
    ra
}

/// Thể tích (m³, ≥ 0) của mảnh lưới sau khi đóng nắp quạt mọi vòng biên: mỗi vòng nối về tâm của nó (trung bình
/// đỉnh đầu các cạnh biên của vòng, kể cả bội), tam giác nắp (j, i, tâm) cho cạnh biên (i, j). Lưới kín → không nắp.
pub fn the_tich_kin(dinh: &[Vec3], tam: &[[u32; 3]]) -> f64 {
    if tam.is_empty() {
        return 0.0;
    }
    let o = goc_phan_ky(dinh, tam);
    let lay = |i: u32| dinh[i as usize].as_dvec3() - o;
    let mut v = tong_mat(dinh, tam, o);
    for vong in vong_bien(&canh_bien(tam)) {
        let m: DVec3 = vong.iter().map(|e| dinh[e.0 as usize].as_dvec3()).sum::<DVec3>() / vong.len() as f64 - o;
        v += vong.iter().map(|&(i, j)| lay(j).dot(lay(i).cross(m))).sum::<f64>();
    }
    v.abs() / 6.0
}

/// Thể tích phần lưới quanh vùng khớp, đo trên toạ độ `dinh_moi` (tam giác chọn ở tư thế nghỉ).
pub fn the_tich_doan(nv: &NhanVat, dinh_moi: &[Vec3], vung: &VungKhop) -> f64 {
    let chon = crate::vung::tam_doan(nv, vung.xuong, vung.tu, vung.den);
    let tam: Vec<[u32; 3]> = chon.iter().map(|&k| nv.tam[k as usize]).collect();
    the_tich_kin(dinh_moi, &tam)
}

/// V/V0 (f64) quanh vùng khớp; tam giác chọn một lần cho cả hai lần đo.
pub fn ti_le_the_tich_f64(nv: &NhanVat, dinh_moi: &[Vec3], vung: &VungKhop) -> f64 {
    let chon = crate::vung::tam_doan(nv, vung.xuong, vung.tu, vung.den);
    let tam: Vec<[u32; 3]> = chon.iter().map(|&k| nv.tam[k as usize]).collect();
    the_tich_kin(dinh_moi, &tam) / the_tich_kin(&nv.dinh, &tam).max(1e-30)
}

/// V/V0 quanh vùng khớp: thể tích ở `dinh_moi` chia thể tích ở `nv.dinh` (mẫu ≥ 1e-30 như Python).
pub fn ti_le_the_tich(nv: &NhanVat, dinh_moi: &[Vec3], vung: &VungKhop) -> f32 {
    ti_le_the_tich_f64(nv, dinh_moi, vung) as f32
}
