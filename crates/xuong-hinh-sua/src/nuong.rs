//! Nướng hình sửa cho đường xuất (GLB/VRM chỉ có LBS + morph): thêm hình vào `NhanVat.hinh` (nút gạt thưa, hệ
//! nghỉ) và ghi trọng số hình theo từng khung vào `ChuyenDong.hinh`. Kích chỉ đọc xương CHÍNH nên nướng trước hay
//! sau xương phụ cho cùng trọng số (cần `cd.so_xuong == nv.khung.so_xuong()`).

use crate::ap::trong_so_hinh;
use crate::kieu::*;
use xuong_kieu::kieu::{ma_tran_da, the_gioi, tu_the_khung, ChuyenDong, Hinh, TuThe};

/// Tên các hình (thứ tự như `ap::trong_so_hinh`): "sua_<tên xương lái>_<tên tư thế mẫu>".
pub fn ten_hinh(nv: &NhanVat, bo: &BoHinhSua) -> Vec<String> {
    let mut ra = Vec::with_capacity(bo.so_hinh());
    for n in &bo.nhom {
        let x = nv.khung.xuong.get(n.khop.xuong).map(|x| x.ten.as_str()).unwrap_or("?");
        ra.extend(n.mau.iter().filter(|m| m.co_hinh()).map(|m| format!("sua_{x}_{}", m.ten)));
    }
    ra
}

/// Bản sao `nv` có thêm các hình sửa vào cuối `hinh` (hình trùng tên được thay).
pub fn them_vao_nhan_vat(nv: &NhanVat, bo: &BoHinhSua) -> NhanVat {
    let mut ra = nv.clone();
    let ten = ten_hinh(nv, bo);
    let mau = bo.nhom.iter().flat_map(|n| n.mau.iter().filter(|m| m.co_hinh()));
    for (t, m) in ten.into_iter().zip(mau) {
        ra.hinh.retain(|h| h.ten != t);
        ra.hinh.push(Hinh { ten: t, chi_so: m.chi_so.clone(), delta: m.delta.clone() });
    }
    ra
}

/// Trọng số hình mỗi khung của `cd` → bản sao `cd` có thêm kênh `hinh` (kênh trùng tên được thay).
pub fn nuong(nv: &NhanVat, bo: &BoHinhSua, cd: &ChuyenDong) -> Result<ChuyenDong, LoiHinhSua> {
    if cd.so_xuong != nv.khung.so_xuong() || bo.so_xuong != cd.so_xuong {
        return Err(LoiHinhSua::KichThuoc(format!("cd {} xương, nv {}, bộ hình {}", cd.so_xuong, nv.khung.so_xuong(), bo.so_xuong)));
    }
    let ten = ten_hinh(nv, bo);
    let mut kenh: Vec<Vec<f32>> = vec![Vec::with_capacity(cd.so_khung); ten.len()];
    let (mut tt, mut tg, mut m) = (TuThe::default(), Vec::new(), Vec::new());
    let mut w = vec![0.0f32; ten.len()];
    for f in 0..cd.so_khung {
        tu_the_khung(nv, cd, f, &mut tt);
        the_gioi(&nv.khung, &tt, &mut tg);
        ma_tran_da(&nv.khung, &tg, &mut m);
        trong_so_hinh(bo, &m, &mut w);
        kenh.iter_mut().zip(&w).for_each(|(k, x)| k.push(*x));
    }
    let mut ra = cd.clone();
    for (t, k) in ten.into_iter().zip(kenh) {
        ra.hinh.retain(|h| h.0 != t);
        ra.hinh.push((t, k));
    }
    Ok(ra)
}
