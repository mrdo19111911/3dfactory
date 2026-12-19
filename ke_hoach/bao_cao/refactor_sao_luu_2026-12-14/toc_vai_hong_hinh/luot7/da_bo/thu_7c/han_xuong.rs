//! THỬ lượt 7C (2026-12-16): không hàn nhóm đỉnh trùng mà các thành viên đi theo hai xương thân KHÁC NHAU và không
//! phải cha–con trực tiếp (vd thigh.L vs thigh.R, thigh vs spine). Xương của một thành viên = xương xuất hiện nhiều
//! nhất trong các đỉnh hàng xóm 1-vòng của nó, mỗi đỉnh lấy xương trội của tam giác thân gần nhất (`ThanXuong`).
//! Tổng quát theo khung xương, không ghi tên xương.

use crate::bam_mat_than::ThanBam;
use crate::kieu::{ThanMac, Vec3};
use crate::vua_dang::DUNG_SAI_HAN;
use crate::vua_dang_tu_the::ThanXuong;
use xuong_va_cham::han_dinh::han_dinh;

/// Thân chuẩn bị một lần: bám tam giác + xương trội mỗi tam giác + cha mỗi xương.
pub struct ThanXuongHan {
    tb: ThanBam,
    tx: ThanXuong,
}

impl ThanXuongHan {
    pub fn moi(than: &ThanMac) -> Self {
        let (hd, ht, ax) = han_dinh(than.dinh, than.tam, DUNG_SAI_HAN);
        let tb = ThanBam::moi(&hd, &ht);
        let tx = ThanXuong::moi(than, &tb, &ax);
        ThanXuongHan { tb, tx }
    }

    /// Bỏ khỏi `nhom` các nhóm có hai thành viên theo hai xương khác nhau, không cha–con. Trả (nhóm giữ, số bỏ).
    pub fn loc(&self, dinh: &[Vec3], tam: &[[u32; 3]], nhom: &[Vec<u32>]) -> (Vec<Vec<u32>>, usize) {
        let mut ke: Vec<Vec<u32>> = vec![Vec::new(); dinh.len()];
        for t in tam {
            for k in 0..3 {
                ke[t[k] as usize].extend([t[(k + 1) % 3], t[(k + 2) % 3]]);
            }
        }
        let xuong = |p: Vec3| self.tb.gan_nhat_loc(p, 0.6, |_| true).map(|x| self.tx.tam_xuong[x.1 as usize] as usize);
        let troi = |i: u32| {
            let mut b: Vec<usize> = ke[i as usize].iter().filter_map(|&j| xuong(dinh[j as usize])).collect();
            b.sort_unstable();
            b.chunk_by(|a, c| a == c).max_by_key(|c| c.len()).map(|c| c[0])
        };
        let lien = |a: usize, b: usize| a == b || self.tx.cha[a] == Some(b) || self.tx.cha[b] == Some(a);
        let (mut giu, mut bo) = (Vec::new(), 0);
        for g in nhom {
            let bs: Vec<usize> = g.iter().filter_map(|&i| troi(i)).collect();
            if bs.iter().any(|&a| bs.iter().any(|&b| !lien(a, b))) {
                bo += 1;
            } else {
                giu.push(g.clone());
            }
        }
        (giu, bo)
    }
}
