//! Chia các khối mắt (thành phần liên thông nhỏ đã nhận là mắt) thành cầu/mống mắt trái/phải.
//! Bên: theo trọng số nhóm `eye.L`/`eye.R`; nếu hai bên lệch số khối thì thử lại theo dấu x (glTF +x = trái nhân
//! vật); vẫn lệch → LỖI (không im lặng dồn mắt về một bên). Mỗi bên: khối nhiều đỉnh nhất = cầu, còn lại = mống.
//! Giác mạc/lòng trắng (cùng khối cầu) và đồng tử/mống (cùng khối mống) KHÔNG tách thêm: tiêu chí MAT-3.1 chỉ đòi
//! 4 mảnh mắt; ô vật liệu riêng của chúng vẫn tra được qua nhóm lưới của tam giác.

use crate::kieu::{LoiMat, Vec3};

/// Một khối mắt: tổng trọng số eye.L, eye.R trên khối, các đỉnh.
pub struct KhoiMat {
    pub w_l: f32,
    pub w_r: f32,
    pub dinh: Vec<u32>,
}

/// Trả (ô mảnh, đỉnh) cho từng khối; `cau_l`, `mong_l` = ô bên trái (bên phải = +1).
pub fn gan_mat(dinh: &[Vec3], khoi: Vec<KhoiMat>, cau_l: u8, mong_l: u8) -> Result<Vec<(u8, Vec<u32>)>, LoiMat> {
    let x_tb = |k: &KhoiMat| k.dinh.iter().map(|&i| dinh[i as usize].x).sum::<f32>() / k.dinh.len().max(1) as f32;
    let theo_w: Vec<u8> = khoi.iter().map(|k| if k.w_l != k.w_r { u8::from(k.w_r > k.w_l) } else { u8::from(x_tb(k) <= 0.0) }).collect();
    let theo_x: Vec<u8> = khoi.iter().map(|k| u8::from(x_tb(k) <= 0.0)).collect();
    let can_bang = |b: &[u8]| b.iter().filter(|&&s| s == 0).count() * 2 == b.len();
    let ben = if can_bang(&theo_w) {
        theo_w
    } else if can_bang(&theo_x) {
        theo_x
    } else {
        let trai = theo_x.iter().filter(|&&s| s == 0).count();
        return Err(LoiMat::Khac(format!("mắt: số khối bên trái {trai} ≠ bên phải {}", khoi.len() - trai)));
    };
    let mut ds: Vec<(u8, Vec<u32>)> = ben.into_iter().zip(khoi.into_iter().map(|k| k.dinh)).collect();
    ds.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.len().cmp(&a.1.len())).then(a.1.cmp(&b.1)));
    let mut ra = Vec::with_capacity(ds.len());
    for k in 0..ds.len() {
        let dau_ben = k == 0 || ds[k - 1].0 != ds[k].0;
        ra.push((if dau_ben { cau_l } else { mong_l } + ds[k].0, std::mem::take(&mut ds[k].1)));
    }
    Ok(ra)
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn lech_ben_thi_loi_hoac_dung_x() {
        let d = [Vec3::X, Vec3::NEG_X, Vec3::X * 2.0, Vec3::NEG_X * 2.0];
        // Trọng số dồn hết về L (tên nhóm hỏng) → lùi về dấu x: 2 trái, 2 phải.
        let k = |i: u32| KhoiMat { w_l: 1.0, w_r: 0.0, dinh: vec![i] };
        let r = gan_mat(&d, vec![k(0), k(1), k(2), k(3)], 1, 3).unwrap();
        assert_eq!(r.iter().filter(|x| x.0 == 1 || x.0 == 3).count(), 2);
        // Hai khối cùng một bên → lỗi.
        assert!(gan_mat(&d, vec![k(0), k(2)], 1, 3).is_err());
    }
}
