//! GD-7.6 — Ghép tầng động tác. `Dong` (đọc Xuong): clip (`KhoClip`: THẬT = 7 động tác DONG qua
//! `BoSinhDongTac`, `dong_clip.rs`; giả = `gia_ghep::KhoClipGia`) → `xuong_kieu::sang_hoat_anh` + `lay_mau_nghi`
//! tại `DuAn::giay` (đúng hàm lấy mẫu của lõi, không tự nội suy) → cộng xoay tay → ma trận da + đoạn xương.
//! Không clip → tư thế nghỉ. Nút xuất: `xuat.rs`.
//!
//! Xoay tay (`DuAn::xoay_tay`): quaternion HỆ THẾ GIỚI xoay xương quanh ĐẦU của nó, kéo theo các xương con (cùng
//! nghĩa với gizmo GD-7.2): cục bộ mới r' = P⁻¹·q·P·r với P = hướng thế giới (đã chỉnh) của xương cha.
use crate::kieu::{Doan, DuAn, KetQuaTang, LoiApp, MayTang, Quat, TangId};
use crate::kieu_ghep::{DuLieuTang, KhoClip};
use std::collections::BTreeMap;
use std::sync::Arc;
use xuong_kieu::kieu::{lay_mau_nghi, ma_tran_da, nghi_cuc_bo, sang_hoat_anh, the_gioi, BoKhung, ChuyenDong, HoatAnh, Mat4, NhanVat, TuThe};

/// Màu đoạn xương khi có tư thế.
const MAU: [f32; 3] = crate::gia_xuong::MAU_XUONG;

/// Bộ nhớ đệm clip: (tên clip, nhân vật đã dùng, chuyển động, hoạt ảnh lấy mẫu).
type DemClip = (String, Arc<NhanVat>, Arc<ChuyenDong>, HoatAnh);

/// Tầng `TangId::Dong`.
pub struct TangDong {
    pub kho: Box<dyn KhoClip>,
    dem: Option<DemClip>,
}

impl TangDong {
    pub fn moi(kho: Box<dyn KhoClip>) -> Self {
        TangDong { kho, dem: None }
    }

    /// Chuyển động + hoạt ảnh của clip `ten` trên `nv` (dùng lại khi cùng clip, cùng nhân vật).
    fn clip(&mut self, ten: &str, nv: &Arc<NhanVat>) -> Result<(Arc<ChuyenDong>, &HoatAnh), String> {
        let trung = self.dem.as_ref().is_some_and(|d| d.0 == ten && Arc::ptr_eq(&d.1, nv));
        if !trung {
            let cd = self.kho.chuyen_dong(ten, nv)?;
            cd.kiem(&nv.khung).map_err(|e| format!("clip \"{ten}\" không khớp khung: {e}"))?;
            let ha = sang_hoat_anh(nv, &cd);
            self.dem = Some((ten.to_owned(), nv.clone(), cd, ha));
        }
        let d = self.dem.as_ref().expect("vừa ghi");
        Ok((d.2.clone(), &d.3))
    }
}

/// Tư thế của dự án trên `nv` từ hoạt ảnh `ha` (None = nghỉ), trước xoay tay. Lấy mẫu = `lay_mau_nghi` của lõi.
pub fn lay_mau_tu_the(nv: &NhanVat, ha: Option<&HoatAnh>, giay: f32) -> TuThe {
    match ha {
        Some(ha) => {
            let mut tt = TuThe::default();
            lay_mau_nghi(&nghi_cuc_bo(&nv.khung), nv.hinh.len(), ha, giay, &mut tt);
            tt
        }
        None => nv.tu_the_nghi(),
    }
}

/// Chuẩn hoá an toàn (chia cho thành phần lớn nhất trước, tránh tràn với 1e30). None = không chuẩn hoá được.
fn chuan_hoa(q: &Quat) -> Option<Quat> {
    let m = q.to_array().iter().fold(0.0f32, |a, c| a.max(c.abs()));
    if !m.is_finite() || m == 0.0 {
        return None;
    }
    Some(Quat::from_xyzw(q.x / m, q.y / m, q.z / m, q.w / m).normalize()).filter(|r| r.is_finite())
}

/// Cộng xoay tay (thế giới, quanh đầu xương) vào `tt`. Quaternion không chuẩn hoá được → bỏ qua; tên lạ → bỏ qua.
pub fn ap_xoay_tay(k: &BoKhung, tt: &mut TuThe, xoay: &BTreeMap<String, Quat>) {
    if xoay.is_empty() || tt.cuc_bo.len() != k.so_xuong() {
        return;
    }
    let mut w: Vec<Mat4> = Vec::with_capacity(k.so_xuong());
    for (b, x) in k.xuong.iter().enumerate() {
        let cha = x.cha.filter(|&p| p < b).map(|p| w[p]);
        if let Some(q) = xoay.get(&x.ten).and_then(chuan_hoa) {
            let p = cha.map_or(Quat::IDENTITY, |m| m.to_scale_rotation_translation().1.normalize());
            tt.cuc_bo[b].r = (p.inverse() * q * p * tt.cuc_bo[b].r).normalize();
        }
        let l = tt.cuc_bo[b].ma_tran();
        w.push(cha.map_or(l, |m| m * l));
    }
}

/// Đoạn xương ở tư thế có ma trận da `m`: (M·đầu nghỉ, M·đuôi nghỉ).
pub fn doan_tu_the(k: &BoKhung, m: &[Mat4]) -> Vec<Doan> {
    (0..k.so_xuong().min(m.len())).map(|b| (m[b].transform_point3(k.dau(b)), m[b].transform_point3(k.duoi(b)), MAU)).collect()
}

impl MayTang for TangDong {
    fn tang(&self) -> TangId {
        TangId::Dong
    }

    fn tinh(&mut self, du_an: &DuAn, vao: &[&KetQuaTang]) -> Result<KetQuaTang, LoiApp> {
        let loi = |s: String| LoiApp::Tang { tang: TangId::Dong, noi_dung: s };
        let nv = vao.first().and_then(|k| k.du_lieu.nhan_vat.clone()).ok_or_else(|| loi("chưa có khung (tầng Xuong)".into()))?;
        let (cd, mut tt) = match &du_an.clip {
            Some(c) => {
                let (cd, ha) = self.clip(c, &nv).map_err(loi)?;
                (Some(cd), lay_mau_tu_the(&nv, Some(ha), du_an.giay))
            }
            None => (None, lay_mau_tu_the(&nv, None, 0.0)),
        };
        ap_xoay_tay(&nv.khung, &mut tt, &du_an.xoay_tay);
        let (mut tg, mut mtd) = (Vec::new(), Vec::new());
        the_gioi(&nv.khung, &tt, &mut tg);
        ma_tran_da(&nv.khung, &tg, &mut mtd);
        let doan = doan_tu_the(&nv.khung, &mtd);
        let ten_doan = nv.khung.xuong.iter().map(|x| x.ten.clone()).collect();
        let du_lieu = DuLieuTang {
            tu_the: Some(Arc::new(tt)),
            ma_tran_da: Some(Arc::new(mtd)),
            chuyen_dong: cd,
            nhan_vat: Some(nv),
            ..Default::default()
        };
        Ok(KetQuaTang { tang: Some(TangId::Dong), doan, ten_doan, du_lieu, ..Default::default() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quaternion_rat_lon_khong_ra_nan() {
        assert!(chuan_hoa(&Quat::from_xyzw(1e30, 1e30, 0.0, 0.0)).is_some_and(|q| (q.length() - 1.0).abs() < 1e-4));
        assert!(chuan_hoa(&Quat::from_xyzw(0.0, 0.0, 0.0, 0.0)).is_none());
        assert!(chuan_hoa(&Quat::from_xyzw(f32::MAX, f32::MAX, f32::MAX, f32::MAX)).is_some());
    }
}
