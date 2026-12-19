//! XUAT-5.2 — nướng xương mặt thành nút gạt.
//! Pass (07 mục 5): nút gạt w=1 vs lưới đủ xương ở tư thế đó ≤ 0,1 mm; tổ hợp 2 biểu cảm ≤ 1 mm;
//! bỏ đỉnh |Δ| < 1e-5 m. Test bằng `gia` (3 biểu cảm): `tests/nuong_mat.rs`.

use crate::kieu::LoiXuat;
use xuong_kieu::kieu::{lbs_vao, BieuCamXuong, BoNhoLbs, Hinh, NhanVat, Vec3};

/// Mỗi biểu cảm `i` của `bc` → một `Hinh` THƯA tên `bc.ten(i)`:
/// Δ = lưới gắn da ở tư thế (nghỉ + `bc.tu_the(i)`) − lưới gắn da ở tư thế nghỉ, bỏ đỉnh |Δ| < `nguong` (mét).
/// Cả hai lưới tính bằng LBS tham chiếu của lõi (`lbs_vao`), mọi nút gạt đang có = 0.
/// Thứ tự kết quả = thứ tự biểu cảm; biểu cảm không làm lệch đỉnh nào vẫn trả `Hinh` rỗng (giữ tên).
/// Lỗi `DauVaoSai`: nhân vật không có da; `bc.xuong_mat()` trỏ ngoài khung; `nguong` không hữu hạn hoặc < 0;
/// tên biểu cảm TRÙNG tên một nút gạt đã có trong `nv.hinh` hoặc trùng nhau giữa các biểu cảm;
/// `bc.tu_the` đổi số xương của tư thế hoặc sửa xương không thuộc `bc.xuong_mat()`.
pub fn nuong(nv: &NhanVat, bc: &dyn BieuCamXuong, nguong: f32) -> Result<Vec<Hinh>, LoiXuat> {
    kiem_dau_vao(nv, bc, nguong)?;
    let nghi = nv.tu_the_nghi();
    let mut tam = BoNhoLbs::default();
    let mut goc = Vec::new();
    lbs_vao(nv, &nghi, &mut tam, &mut goc);
    let mat = bc.xuong_mat();
    let mut ra = Vec::with_capacity(bc.so());
    let mut luoi = Vec::new();
    for i in 0..bc.so() {
        let mut tt = nghi.clone();
        bc.tu_the(i, &mut tt);
        if tt.cuc_bo.len() != nghi.cuc_bo.len() {
            return Err(LoiXuat::DauVaoSai(format!("biểu cảm '{}' đổi số xương của tư thế", bc.ten(i))));
        }
        let la = (0..tt.cuc_bo.len()).find(|&b| tt.cuc_bo[b] != nghi.cuc_bo[b] && !mat.contains(&b));
        if let Some(b) = la {
            return Err(LoiXuat::DauVaoSai(format!("biểu cảm '{}' sửa xương {b} ngoài xương mặt", bc.ten(i))));
        }
        lbs_vao(nv, &tt, &mut tam, &mut luoi);
        ra.push(hinh_thua(bc.ten(i), &goc, &luoi, nguong));
    }
    Ok(ra)
}

/// Kiểm da, xương mặt, ngưỡng và tên biểu cảm (không trùng nút gạt đã có, không trùng nhau).
fn kiem_dau_vao(nv: &NhanVat, bc: &dyn BieuCamXuong, nguong: f32) -> Result<(), LoiXuat> {
    if nv.da.is_none() {
        return Err(LoiXuat::DauVaoSai("nhân vật không có da, không nướng được biểu cảm xương".into()));
    }
    if !nguong.is_finite() || nguong < 0.0 {
        return Err(LoiXuat::DauVaoSai(format!("ngưỡng |Δ| = {nguong}, cần hữu hạn và ≥ 0")));
    }
    let n = nv.khung.so_xuong();
    if let Some(b) = bc.xuong_mat().iter().find(|&&b| b >= n) {
        return Err(LoiXuat::DauVaoSai(format!("xương mặt {b} ngoài khung ({n} xương)")));
    }
    for i in 0..bc.so() {
        let ten = bc.ten(i);
        if nv.vi_tri_hinh(ten).is_some() {
            return Err(LoiXuat::DauVaoSai(format!("biểu cảm '{ten}' trùng tên nút gạt đã có")));
        }
        if (0..i).any(|j| bc.ten(j) == ten) {
            return Err(LoiXuat::DauVaoSai(format!("hai biểu cảm cùng tên '{ten}'")));
        }
    }
    Ok(())
}

/// Nút gạt thưa từ hai lưới cùng số đỉnh: giữ đỉnh có |Δ| ≥ `nguong` (chỉ số tăng dần).
fn hinh_thua(ten: &str, goc: &[Vec3], moi: &[Vec3], nguong: f32) -> Hinh {
    let mut h = Hinh { ten: ten.to_string(), ..Default::default() };
    for (i, (a, b)) in goc.iter().zip(moi).enumerate() {
        let d = *b - *a;
        if d.length() >= nguong && d != Vec3::ZERO {
            h.chi_so.push(i as u32);
            h.delta.push(d);
        }
    }
    h
}

#[cfg(test)]
mod thu {
    use super::*;
    use crate::gia::{nhan_vat_gia, BieuCamGia, TEN_BIEU_CAM};

    #[test]
    fn ten_va_thu_tu_theo_bieu_cam() {
        let nv = nhan_vat_gia();
        let bc = BieuCamGia::moi(&nv);
        let h = nuong(&nv, &bc, 1e-5).unwrap();
        let ten: Vec<&str> = h.iter().map(|x| x.ten.as_str()).collect();
        assert_eq!(ten, TEN_BIEU_CAM);
        assert!(h.iter().all(|x| !x.chi_so.is_empty()));
    }
}
