//! Nối hình sửa tiếp xúc hai môi (`go_cai_sua`) vào vùng môi: dáng môi = các hình sửa đã dựng trộn đúng như `tron`
//! (`kich_hoat`), trường hàm = vùng hàm thật (`truong_ham_cac`) ở các mốc `MOC_HAM` của jawLeft/Right/Forward.

use crate::go_cai_sua::{sua_tiep_xuc, SuaTiep, MOC_HAM};
use crate::kieu::{NutArkit, VaoVung, Vec3};
use crate::moi_dong_moc::truong_ham_cac;
use crate::moi_kieu::HinhMoi;
use xuong_mat::kieu::HinhSua;
use xuong_mat::tron::kich_hoat;

/// Núm hàm cần hình tiếp xúc.
const NUT_HAM: [NutArkit; 3] = [NutArkit::JawLeft, NutArkit::JawRight, NutArkit::JawForward];

/// Delta vùng môi ở trọng số `ws` từ các hình `sua`.
pub fn dang_sua(sua: &[HinhSua], n: usize, ws: &[(NutArkit, f32)]) -> Vec<Vec3> {
    let mut w = [0.0f32; 52];
    ws.iter().for_each(|(k, v)| w[k.chi_so()] = *v);
    let mut d = vec![Vec3::ZERO; n];
    for s in sua {
        let k = kich_hoat(s, &w);
        if k > 0.0 {
            s.hinh.chi_so.iter().zip(&s.hinh.delta_khung).filter(|(&i, _)| (i as usize) < n).for_each(|(&i, v)| d[i as usize] += Vec3::from(*v) * k);
        }
    }
    d
}

/// Hình sửa tiếp xúc (tổ hợp môi chấm + núm hàm ngang/trước; thiếu vùng hàm thật thì chỉ tổ hợp).
pub fn sua_tiep(h: &HinhMoi, vao: &VaoVung, dinh: &[Vec3], tam: &[[u32; 3]], sua: &[HinhSua]) -> Vec<SuaTiep> {
    let ds: Vec<(NutArkit, f32)> = NUT_HAM.iter().flat_map(|&n| MOC_HAM.iter().map(move |&m| (n, m))).collect();
    let ham: Vec<(NutArkit, Vec<Vec<Vec3>>)> = truong_ham_cac(vao, dinh, &ds)
        .map(|v| NUT_HAM.iter().zip(v.chunks(MOC_HAM.len())).map(|(&n, c)| (n, c.to_vec())).collect())
        .unwrap_or_default();
    let dang = |ws: &[(NutArkit, f32)]| dang_sua(sua, dinh.len(), ws);
    sua_tiep_xuc(h, dinh, tam, &ham, &dang)
}
