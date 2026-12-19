//! XUAT-5.5 (phần phụ của `bo_web`) — hai bước tiền xử lý: nướng + gỡ xương mặt, và dựng hoạt ảnh đã rút khoá.

use crate::go_xuong_mat::{ap_bang, go, xuong_mat_theo_lop};
use crate::kieu::{GoiXuat, LoiXuat, TuyChonWeb};
use crate::nuong_mat::nuong;
use crate::do_luoi::DoLuoi;
use crate::rut_khoa::rut_hop::hop_truc;
use crate::rut_luoi::rut_theo_luoi;
use xuong_kieu::kieu::{BieuCamXuong, NhanVat};
use xuong_xuat::kieu::HoatAnhXuat;

/// Kết quả bước nướng + gỡ.
pub struct NvWeb {
    pub nv: NhanVat,
    /// Bảng xương cũ → mới (None = không gỡ gì).
    pub bang: Option<Vec<Option<usize>>>,
    pub so_hinh_nuong: u32,
    pub so_xuong_go: u32,
}

/// `bc` có → nướng biểu cảm thành nút gạt (thêm SAU các nút gạt sẵn có) rồi gỡ xương mặt (lớp `Mat` ∪
/// `bc.xuong_mat()`); không có → chỉ sao nhân vật.
pub fn nuong_va_go(nv: &NhanVat, bc: Option<&dyn BieuCamXuong>, nguong: f32) -> Result<NvWeb, LoiXuat> {
    let Some(bc) = bc else {
        return Ok(NvWeb { nv: nv.clone(), bang: None, so_hinh_nuong: 0, so_xuong_go: 0 });
    };
    let moi = nuong(nv, bc, nguong)?;
    let so_hinh_nuong = moi.len() as u32;
    let mut nv1 = nv.clone();
    nv1.hinh.extend(moi);
    let mut mat = xuong_mat_theo_lop(&nv.khung);
    mat.extend_from_slice(bc.xuong_mat());
    mat.sort_unstable();
    mat.dedup();
    let (nv2, bang) = go(&nv1, &mat)?;
    Ok(NvWeb { nv: nv2, bang: Some(bang), so_hinh_nuong, so_xuong_go: mat.len() as u32 })
}

/// Kết quả `hoat_anh_web`.
pub struct HoatAnhWeb {
    pub ha: Vec<HoatAnhXuat>,
    /// Số khoá theo kênh trước rút / số khoá GHI RA sau gộp trục (Σ kênh × số mốc chung).
    pub khoa_truoc: u64,
    pub khoa_sau: u64,
    /// Lệch lưới lớn nhất (mm), ngưỡng kênh nhỏ nhất đã dùng (độ, mm).
    pub lech_mm: f32,
    pub nguong_goc_do: f32,
    pub nguong_mm: f32,
    pub canh_bao: Vec<String>,
}

/// Mỗi chuyển động → ap_bang (nếu có) → `hoat_anh::dung` → rút khoá theo lệch lưới → gộp trục chung.
pub fn hoat_anh_web(goi: &GoiXuat, w: &NvWeb, ten_hinh: &[String], tc: &TuyChonWeb) -> Result<HoatAnhWeb, LoiXuat> {
    let do_ = DoLuoi::moi(&w.nv);
    let mut r = HoatAnhWeb {
        ha: Vec::with_capacity(goi.chuyen_dong.len()),
        khoa_truoc: 0,
        khoa_sau: 0,
        lech_mm: 0.0,
        nguong_goc_do: tc.sai_so_goc_do,
        nguong_mm: tc.sai_so_mm,
        canh_bao: Vec::new(),
    };
    for cd in goi.chuyen_dong {
        let cd2 = match &w.bang {
            Some(b) => ap_bang(cd, b)?,
            None => cd.clone(),
        };
        let ha = xuong_xuat::hoat_anh::dung(&w.nv.khung, &cd2, ten_hinh)?;
        let kq = rut_theo_luoi(do_.as_ref(), &ha, tc)?;
        let gop = hop_truc(&ha, &kq.rut)?;
        let (f_goc, f_gop) = (ha.thoi_gian.len() as u64, gop.thoi_gian.len() as u64);
        let so_kenh = (gop.xoay.len() + gop.tinh_tien.len() + gop.hinh.is_some() as usize) as u64;
        r.khoa_truoc += f_goc * so_kenh;
        r.khoa_sau += f_gop * so_kenh;
        r.lech_mm = r.lech_mm.max(kq.lech_mm as f32);
        (r.nguong_goc_do, r.nguong_mm) = (r.nguong_goc_do.min(kq.nguong_goc_do), r.nguong_mm.min(kq.nguong_mm));
        r.canh_bao.extend(kq.canh_bao);
        r.ha.push(gop);
    }
    Ok(r)
}
