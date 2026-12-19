//! Giữ ĐỈNH TRÙNG CHỖ (đường may UV/vật liệu của GLB: cùng vị trí, khác chỉ số) đi cùng nhau qua `mac_nghi`
//! (2026-12-16, `ke_hoach/bao_cao/chan_doan_hong_hinh_2026-12-15.md` mục 11). Đo: lưới công sở ra có hàng trăm cặp
//! đỉnh trùng ở nguồn bị tách > 0,1 mm vì vừa dáng dời TỪNG ĐỈNH → mép rách. Luật chung: nhóm đỉnh trùng của
//! từng mảnh tính MỘT lần ở lưới vào (dung sai `vua_dang_chon::GOP_TRUNG` = 0,1 mm, cùng định nghĩa "trùng" mà
//! vừa dáng đã dùng để lan); vừa dáng chạy trên bản HÀN (`han_manh`: mỗi nhóm một đỉnh) rồi trả vị trí về mọi đỉnh
//! của nhóm — cả nhóm cùng độ dời, lưới liền khi làm trơn/đặt tư thế; da (`mac_nghi_co_da`)
//! của cả nhóm lấy theo đỉnh nhỏ nhất. Không đổi số đỉnh, không đổi tam giác. Tất định.

use crate::kieu::{Manh, Vec3};
use crate::vua_dang_chon::{cap_trung, GOP_TRUNG};
use xuong_kieu::kieu::Da;

/// Nhóm đỉnh trùng chỗ (mỗi nhóm ≥ 2 đỉnh, chỉ số tăng; các nhóm theo đỉnh nhỏ nhất).
pub fn nhom_trung(dinh: &[Vec3]) -> Vec<Vec<u32>> {
    let mut cha: Vec<u32> = (0..dinh.len() as u32).collect();
    fn goc(c: &mut [u32], mut i: u32) -> u32 {
        while c[i as usize] != i {
            c[i as usize] = c[c[i as usize] as usize];
            i = c[i as usize];
        }
        i
    }
    for (a, b) in cap_trung(dinh) {
        let (x, y) = (goc(&mut cha, a), goc(&mut cha, b));
        cha[x.max(y) as usize] = x.min(y);
    }
    let mut ds: Vec<(u32, u32)> = (0..dinh.len() as u32).map(|i| (goc(&mut cha, i), i)).collect();
    ds.sort_unstable();
    let mut ra: Vec<Vec<u32>> = Vec::new();
    for w in ds.chunk_by(|a, b| a.0 == b.0) {
        if w.len() > 1 {
            ra.push(w.iter().map(|x| x.1).collect());
        }
    }
    ra
}

/// Bản HÀN của mảnh: mỗi nhóm thành một đỉnh (vị trí trung bình), tam giác đánh lại chỉ số, bỏ tam giác suy biến; trả
/// kèm ánh xạ đỉnh gốc → đỉnh hàn. Các bước dời theo đỉnh chạy trên bản hàn thì cả nhóm cùng một độ dời, lưới liền.
pub fn han_manh(m: &Manh, nhom: &[Vec<u32>]) -> (Manh, Vec<u32>) {
    let n = m.dinh.len();
    let mut dai: Vec<u32> = (0..n as u32).collect();
    nhom.iter().for_each(|g| g.iter().for_each(|&i| dai[i as usize] = g[0]));
    let mut moi_cs = vec![u32::MAX; n];
    let mut dinh = Vec::new();
    for i in 0..n {
        if dai[i] as usize == i {
            moi_cs[i] = dinh.len() as u32;
            dinh.push(m.dinh[i]);
        }
    }
    let anh_xa: Vec<u32> = (0..n).map(|i| moi_cs[dai[i] as usize]).collect();
    for g in nhom {
        let tb = g.iter().fold(Vec3::ZERO, |s, &i| s + m.dinh[i as usize]) / g.len() as f32;
        if tb.is_finite() {
            dinh[anh_xa[g[0] as usize] as usize] = tb;
        }
    }
    let tam = m.tam.iter().map(|t| t.map(|v| anh_xa[v as usize])).filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2]).collect();
    (Manh { ten: m.ten.clone(), loai: m.loai, lop: m.lop, dinh, tam, ..Default::default() }, anh_xa)
}

/// Chỉ số (trong `truoc`) của từng mảnh của `sau`, khi `sau` là `truoc` đã bỏ bớt mảnh (giữ thứ tự, không sửa mảnh còn
/// lại, như `loc_manh_hong`). Ghép theo thứ tự + tên + đúng từng đỉnh → hai mảnh trùng tên vẫn không nhầm.
pub fn chi_so_sot(truoc: &[Manh], sau: &[Manh]) -> Vec<usize> {
    let mut j = 0;
    sau.iter()
        .map(|m| {
            while truoc[j].ten != m.ten || truoc[j].dinh != m.dinh {
                j += 1;
            }
            j += 1;
            j - 1
        })
        .collect()
}

/// Gán mọi đỉnh của mỗi nhóm vị trí trung bình của nhóm (bỏ qua nhóm có đỉnh không hữu hạn).
pub fn dong_bo_vi_tri(dinh: &mut [Vec3], nhom: &[Vec<u32>]) {
    for g in nhom {
        let tong = g.iter().fold(Vec3::ZERO, |s, &i| s + dinh[i as usize]);
        let tb = tong / g.len() as f32;
        if tb.is_finite() {
            g.iter().for_each(|&i| dinh[i as usize] = tb);
        }
    }
}

/// Số đỉnh của các nhóm nằm cách đỉnh đầu nhóm > `GOP_TRUNG` (đỉnh trùng ở nguồn bị tách).
pub fn dem_tach(dinh: &[Vec3], nhom: &[Vec<u32>]) -> usize {
    nhom.iter().map(|g| g[1..].iter().filter(|&&i| dinh[i as usize].distance(dinh[g[0] as usize]) > GOP_TRUNG).count()).sum()
}

/// Da của mọi đỉnh trong nhóm = da của đỉnh đầu nhóm (dựng lại CSR). `da` phải đúng số đỉnh, không thì giữ nguyên.
pub fn dong_bo_da(da: &mut Da, nhom: &[Vec<u32>], so_dinh: usize) {
    if da.con_tro.len() != so_dinh + 1 || nhom.is_empty() {
        return;
    }
    let mut nguon: Vec<u32> = (0..so_dinh as u32).collect();
    nhom.iter().for_each(|g| g.iter().for_each(|&i| nguon[i as usize] = g[0]));
    let mut moi = Da { con_tro: vec![0], ..Default::default() };
    for &s in &nguon {
        let (a, b) = (da.con_tro[s as usize] as usize, da.con_tro[s as usize + 1] as usize);
        moi.xuong.extend_from_slice(&da.xuong[a..b]);
        moi.trong_so.extend_from_slice(&da.trong_so[a..b]);
        moi.con_tro.push(moi.xuong.len() as u32);
    }
    *da = moi;
}
