//! Vật liệu + ảnh của tệp GLB đã mở, đi theo nhân vật để lần xuất lại không mất màu và ảnh (da, mắt, mi, mày, tóc… nằm
//! sẵn trong thân). `ghi_chu` của nhân vật chỉ giữ SỐ của mục trong `KHO`: nhân vật bị chép mỗi lần tính lại, ảnh thì không.
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use xuong_kieu::kieu::{Anh, MoTaVatLieu, NhanVat};

const VL: &str = "vat_lieu_tep";

type Muc = Arc<(Vec<MoTaVatLieu>, Vec<Anh>)>;

/// (số đã cấp, số → vật liệu + ảnh của một tệp đang mở).
static KHO: Mutex<(u64, BTreeMap<String, Muc>)> = Mutex::new((0, BTreeMap::new()));

fn kho() -> MutexGuard<'static, (u64, BTreeMap<String, Muc>)> {
    KHO.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Gửi `vl` + `anh` theo `nv`. Danh sách vật liệu rỗng → không làm gì (xuất như cũ).
pub fn gui(nv: &mut NhanVat, vl: &[MoTaVatLieu], anh: &[Anh]) {
    if vl.is_empty() {
        return;
    }
    let mut k = kho();
    k.0 += 1;
    let so = k.0.to_string();
    k.1.insert(so.clone(), Arc::new((vl.to_vec(), anh.to_vec())));
    nv.ghi_chu.insert(VL.into(), so);
}

/// Vật liệu + ảnh của tệp đã `gui`; None = thân không đến từ GLB.
pub fn lay(nv: &NhanVat) -> Option<(Vec<MoTaVatLieu>, Vec<Anh>)> {
    let m = kho().1.get(nv.ghi_chu.get(VL)?).cloned()?;
    Some((*m).clone())
}

/// Giữ mục của một tệp trong `KHO`; bỏ đi (mở tệp khác) thì ảnh được nhả.
#[derive(Debug, PartialEq)]
pub struct Giu(String);

/// Mục mà `gui` đã gửi theo `nv`.
pub fn giu(nv: &NhanVat) -> Option<Giu> {
    nv.ghi_chu.get(VL).cloned().map(Giu)
}

impl Drop for Giu {
    fn drop(&mut self) {
        kho().1.remove(&self.0);
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use xuong_kieu::kieu::CheDoAlpha;

    #[test]
    fn gui_roi_lay_giu_nguyen() {
        let v = MoTaVatLieu {
            ten: "vai".into(),
            mau_goc: [0.8, 0.78, 0.75, 1.0],
            anh_mau: Some(1),
            kim_loai: 0.25,
            nham: 0.5,
            alpha: CheDoAlpha::Cat(0.4),
            hai_mat: true,
            tan_xa: [0.1, 0.2, 0.3],
            ban_kinh_tan_xa: 0.01,
            ..Default::default()
        };
        let anh = vec![Anh::Ma { byte: vec![0, 255, 7], mime: "image/png".into() }, Anh::Ma { byte: vec![1], mime: "image/jpeg".into() }];
        let mut nv = NhanVat::default();
        gui(&mut nv, &[v.clone(), MoTaVatLieu::default()], &anh);
        assert_eq!(lay(&nv), Some((vec![v, MoTaVatLieu::default()], anh)));
        assert_eq!(lay(&NhanVat::default()), None, "thân không từ GLB");
    }
    #[test]
    fn mo_tep_khac_thi_nha_anh() {
        let mut nv = NhanVat::default();
        gui(&mut nv, &[MoTaVatLieu::default()], &[]);
        let g = giu(&nv);
        assert!(lay(&nv).is_some());
        drop(g);
        assert_eq!(lay(&nv), None);
    }
}
