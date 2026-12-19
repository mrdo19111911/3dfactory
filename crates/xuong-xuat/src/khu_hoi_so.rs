//! Khứ hồi trọn vòng: xuất bằng `BoXuatGlb` → đọc lại (`doc_lai`) → so xương, da, nút gạt, hoạt ảnh và lưới mọi
//! khung với đầu vào. Đầu vào được "cắt K" y như bộ xuất (da) và bỏ nút gạt khi `CachGhiHinh::Bo`, nên số lệch chỉ
//! đo sai số ghi/đọc, không đo phần cắt cố ý.

use super::{doc_lai, lech_lon_nhat, DocLai};
use crate::bo_glb::BoXuatGlb;
use crate::kieu::{BoXuat, CachGhiHinh, GoiXuat, KetQuaXuat, LoiXuat, TuyChonXuat};
use std::borrow::Cow;
use xuong_kieu::kieu::{lay_mau_nghi, lbs_vao, nghi_cuc_bo, tu_the_khung, BoNhoLbs, Da, Hinh, NhanVat, TuThe};

/// Số lệch của một vòng khứ hồi. Mét cho độ dài; trọng số không đơn vị.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SoLech {
    /// Số điểm lệch cấu trúc: số xương/tên/cha, số nút gạt/tên, số hoạt ảnh/khung. 0 = khớp hoàn toàn.
    pub cau_truc: u32,
    /// Lệch lớn nhất vị trí gốc xương lúc nghỉ.
    pub nghi_m: f32,
    /// Lệch lớn nhất một trọng số da (sau cắt K).
    pub da_w: f32,
    /// Lệch lớn nhất một delta nút gạt.
    pub hinh_m: f32,
    /// Lệch lớn nhất lưới nghỉ.
    pub luoi_nghi_m: f32,
    /// Lệch lớn nhất lưới ở mọi khung của mọi hoạt ảnh.
    pub luoi_khung_m: f32,
    /// Số khung đã so.
    pub so_khung: u32,
    /// Thời gian ghi GLB (ms).
    pub mili_giay_ghi: f64,
}

/// Lệch lớn nhất giữa hai Da CSR (mỗi đỉnh so theo xương, ô thiếu = 0).
fn lech_da(a: &Da, b: &Da) -> f32 {
    if a.so_dinh() != b.so_dinh() {
        return f32::INFINITY;
    }
    let mut lon = 0f32;
    for i in 0..a.so_dinh() {
        let ((xa, wa), (xb, wb)) = (a.hang(i), b.hang(i));
        for (x, w) in xa.iter().zip(wa) {
            let o = xb.iter().position(|y| y == x).map_or(0.0, |j| wb[j]);
            lon = lon.max((w - o).abs());
        }
        for (x, w) in xb.iter().zip(wb) {
            if !xa.contains(x) {
                lon = lon.max(w.abs());
            }
        }
    }
    lon
}

/// Lệch delta của hai nút gạt thưa (chỉ số tăng dần; ô vắng = 0).
fn lech_hinh(a: &Hinh, b: &Hinh) -> f32 {
    let (mut i, mut j, mut lon) = (0, 0, 0f32);
    while i < a.chi_so.len() || j < b.chi_so.len() {
        let (ca, cb) = (a.chi_so.get(i).copied().unwrap_or(u32::MAX), b.chi_so.get(j).copied().unwrap_or(u32::MAX));
        let d = if ca == cb {
            i += 1;
            j += 1;
            (a.delta[i - 1] - b.delta[j - 1]).abs().max_element()
        } else if ca < cb {
            i += 1;
            a.delta[i - 1].abs().max_element()
        } else {
            j += 1;
            b.delta[j - 1].abs().max_element()
        };
        lon = lon.max(d);
    }
    lon
}

/// Xương: số lượng, tên, cha, vị trí nghỉ.
fn so_xuong(nv: &NhanVat, dl: &NhanVat, r: &mut SoLech) {
    let (a, b) = (&nv.khung.xuong, &dl.khung.xuong);
    if a.len() != b.len() {
        r.cau_truc += 1;
        return;
    }
    for (x, y) in a.iter().zip(b) {
        r.cau_truc += u32::from(x.ten != y.ten || x.cha != y.cha);
        r.nghi_m = r.nghi_m.max(x.nghi.w_axis.truncate().distance(y.nghi.w_axis.truncate()));
    }
}

/// Nút gạt (khi có ghi): tên + delta.
fn so_hinh(nv: &NhanVat, dl: &NhanVat, cach: CachGhiHinh, r: &mut SoLech) {
    let can: &[Hinh] = if cach == CachGhiHinh::Bo { &[] } else { &nv.hinh };
    if can.len() != dl.hinh.len() {
        r.cau_truc += 1;
        return;
    }
    for h in can {
        match dl.hinh.iter().find(|g| g.ten == h.ten) {
            Some(g) => r.hinh_m = r.hinh_m.max(lech_hinh(h, g)),
            None => r.cau_truc += 1,
        }
    }
}

/// Lưới mọi khung: đầu vào (tư thế từ `ChuyenDong`) so lưới dựng từ hoạt ảnh đã đọc lại.
fn so_khung(goi: &GoiXuat, tham_chieu: &NhanVat, dl: &DocLai, r: &mut SoLech) {
    let nghi = nghi_cuc_bo(&dl.nhan_vat.khung);
    let (mut tt_a, mut tt_b) = (TuThe::default(), TuThe::default());
    let (mut bo_a, mut bo_b) = (BoNhoLbs::default(), BoNhoLbs::default());
    let (mut la, mut lb) = (Vec::new(), Vec::new());
    for (i, cd) in goi.chuyen_dong.iter().enumerate() {
        let Some(ha) = dl.hoat_anh.get(i).filter(|h| h.so_khung == cd.so_khung && h.fps > 0.0) else {
            r.cau_truc += 1;
            continue;
        };
        for f in 0..cd.so_khung {
            tu_the_khung(tham_chieu, cd, f, &mut tt_a);
            lbs_vao(tham_chieu, &tt_a, &mut bo_a, &mut la);
            lay_mau_nghi(&nghi, dl.nhan_vat.hinh.len(), ha, f as f32 / ha.fps, &mut tt_b);
            lbs_vao(&dl.nhan_vat, &tt_b, &mut bo_b, &mut lb);
            r.luoi_khung_m = r.luoi_khung_m.max(lech_lon_nhat(&la, &lb));
            r.so_khung += 1;
        }
    }
    r.cau_truc += u32::from(goi.chuyen_dong.len() != dl.hoat_anh.len());
}

/// So một kết quả xuất đã có với đầu vào (dùng khi người gọi đã tự xuất, vd để đo thời gian).
pub fn so_sanh(goi: &GoiXuat, tc: &TuyChonXuat, kq: &KetQuaXuat) -> Result<SoLech, LoiXuat> {
    let dl = doc_lai(&kq.byte)?;
    let nv = goi.nhan_vat;
    let mut r = SoLech { mili_giay_ghi: kq.thong_ke.mili_giay, ..Default::default() };
    so_xuong(nv, &dl.nhan_vat, &mut r);
    so_hinh(nv, &dl.nhan_vat, tc.hinh, &mut r);
    r.luoi_nghi_m = lech_lon_nhat(&nv.dinh, &dl.nhan_vat.dinh);
    // Tham chiếu: cùng da đã cắt K, cùng việc bỏ nút gạt như bộ xuất.
    let cat = kq.thong_ke.trong_so_cat_lon_nhat > 0.0 && tc.so_xuong_moi_dinh > 0;
    let mut tham_chieu: Cow<NhanVat> = Cow::Borrowed(nv);
    if cat {
        tham_chieu.to_mut().da = nv.da.as_ref().map(|d| d.cat_k(tc.so_xuong_moi_dinh as usize).0);
    }
    if tc.hinh == CachGhiHinh::Bo && !nv.hinh.is_empty() {
        tham_chieu.to_mut().hinh.clear();
    }
    if let (Some(a), Some(b)) = (&tham_chieu.da, &dl.nhan_vat.da) {
        r.da_w = lech_da(a, b);
    }
    so_khung(goi, &tham_chieu, &dl, &mut r);
    Ok(r)
}

/// Khứ hồi: xuất bằng `BoXuatGlb`, đọc lại, so với đầu vào. Trả (số lệch, kết quả xuất).
pub fn khu_hoi(goi: &GoiXuat, tc: &TuyChonXuat) -> Result<(SoLech, KetQuaXuat), LoiXuat> {
    let kq = BoXuatGlb.xuat(goi, tc)?;
    let r = so_sanh(goi, tc, &kq)?;
    Ok((r, kq))
}
