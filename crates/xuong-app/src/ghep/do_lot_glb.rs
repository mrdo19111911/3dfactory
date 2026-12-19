//! Đồ lót nằm trong tệp GLB do app xuất: lúc xuất, đồ lót là một primitive có vật liệu tên `vai` (`xuat_ao::kem_ao`).
//! Lúc mở, `tach` chuyển hẳn đồ lót ra khỏi thân (cả đỉnh, vật liệu: nếu không, thân vẽ chúng bằng màu da và xuất lại ghi
//! đồ lót hai lần) và `KhoLotGlb` trả chúng như đồ lót của Antonia: lưới riêng đúng màu vải, bị áo ngoài che thì bỏ phần bị
//! che (`do_lot_che::che_boi`).
use super::go_bo::go_bo;
use crate::kieu::LuoiVe;
use crate::kieu_ghep::{DsGoi, KhoVai};
use std::sync::Arc;
use xuong_bang::kieu::MonDoXem;
use xuong_glb::kieu::KetQuaDoc;
use xuong_kieu::kieu::{phap_tuyen, Da, NhanVat, NhomLuoi, Vec3};
use xuong_vai::do_may::DoMay;
use xuong_vai::kieu::BoDo;

/// Tên vật liệu app ghi cho vải trơn (đồ lót, món áo không có ảnh).
pub(super) const TEN_VAI: &str = "vai";

/// Đồ lót của tệp: đỉnh, tam giác, da (theo khung của tệp) + màu vải.
pub struct LotGlb {
    dinh: Vec<Vec3>,
    tam: Vec<[u32; 3]>,
    da: Da,
    mau: [f32; 3],
}

/// Chuyển các nhóm có vật liệu `vai` sang đồ lót riêng rồi gỡ khỏi tệp (`go_bo`: cả đỉnh, vật liệu, ảnh chỉ đồ lót dùng).
/// `None` (và `kq` không đổi) nếu thân không có da hoặc không có nhóm nào như thế.
pub fn tach(kq: &mut KetQuaDoc) -> Option<LotGlb> {
    let nv = &kq.nhan_vat;
    let vai = |g: &&NhomLuoi| kq.vat_lieu.get(g.vat_lieu as usize).is_some_and(|v| v.ten == TEN_VAI);
    let da = nv.da.as_ref()?;
    let mau = kq.vat_lieu[nv.nhom.iter().find(vai)?.vat_lieu as usize].mau_goc;
    let mut la = vec![false; nv.tam.len()];
    nv.nhom.iter().filter(vai).for_each(|g| la[g.tam.start as usize..g.tam.end as usize].fill(true));
    let (giu, tam) = gon(nv.tam.iter().zip(&la).filter(|x| *x.1).map(|x| *x.0), nv.dinh.len());
    let lot = LotGlb { dinh: giu.iter().map(|&i| nv.dinh[i as usize]).collect(), tam, da: da_con(da, &giu), mau: [mau[0], mau[1], mau[2]] };
    go_bo(kq, &la);
    Some(lot)
}

/// Đỉnh dùng (theo thứ tự xuất hiện) + tam giác đánh số lại; `n` = số đỉnh nguồn.
pub(super) fn gon(tam: impl Iterator<Item = [u32; 3]>, n: usize) -> (Vec<u32>, Vec<[u32; 3]>) {
    let (mut moi, mut giu) = (vec![u32::MAX; n], Vec::new());
    let tam = tam.map(|t| t.map(|i| {
        if moi[i as usize] == u32::MAX {
            moi[i as usize] = giu.len() as u32;
            giu.push(i);
        }
        moi[i as usize]
    }));
    let tam = tam.collect();
    (giu, tam)
}

/// Da của các đỉnh `giu`.
pub(super) fn da_con(da: &Da, giu: &[u32]) -> Da {
    let mut d = Da { con_tro: vec![0], ..Default::default() };
    for &i in giu {
        let (xs, ws) = da.hang(i as usize);
        d.xuong.extend_from_slice(xs);
        d.trong_so.extend_from_slice(ws);
        d.con_tro.push(d.xuong.len() as u32);
    }
    d
}

/// Phần chỉ phụ thuộc tập món ngoài: đỉnh giữ, tam giác, da.
struct Dang {
    khoa: String,
    giu: Vec<u32>,
    tam: Vec<[u32; 3]>,
    da: Da,
}

/// Kho vải bọc thêm đồ lót của tệp GLB: mọi thứ khác giao cho `trong`.
pub struct KhoLotGlb {
    trong: Box<dyn KhoVai>,
    lot: LotGlb,
    dang: Option<Dang>,
}

impl KhoLotGlb {
    pub fn moi(trong: Box<dyn KhoVai>, lot: LotGlb) -> Self {
        KhoLotGlb { trong, lot, dang: None }
    }

    fn dung(&self, ngoai: &[LuoiVe], khoa: &str) -> Dang {
        let l = &self.lot;
        let mut ph = Vec::new();
        phap_tuyen(&l.dinh, &l.tam, &mut ph);
        let che = super::do_lot_che::che_boi(&l.dinh, &ph, ngoai);
        let (giu, tam) = gon(l.tam.iter().copied().filter(|t| t.iter().all(|&i| !che[i as usize])), l.dinh.len());
        Dang { khoa: khoa.into(), da: da_con(&l.da, &giu), giu, tam }
    }
}

impl KhoVai for KhoLotGlb {
    fn danh_muc(&self) -> Vec<MonDoXem> {
        self.trong.danh_muc()
    }
    fn goi(&self) -> Option<DsGoi<String>> {
        self.trong.goi()
    }
    fn mac(&mut self, id: &str, nv: &NhanVat, dinh_than: &[Vec3], mo_phong: bool) -> Result<LuoiVe, String> {
        self.trong.mac(id, nv, dinh_than, mo_phong)
    }
    fn da(&self, id: &str) -> Option<Da> {
        self.trong.da(id)
    }
    fn bo_da_mac(&self, id: &str) -> Option<Arc<BoDo>> {
        self.trong.bo_da_mac(id)
    }
    fn may(&self, id: &str) -> Option<&DoMay> {
        self.trong.may(id)
    }
    fn than_antonia(&mut self, nv: &NhanVat) -> Option<Arc<NhanVat>> {
        self.trong.than_antonia(nv)
    }
    fn mau_do_lot(&self) -> Option<[f32; 3]> {
        Some(self.lot.mau)
    }
    fn do_lot(&mut self, _nv: &NhanVat, _than: &[Vec3], ngoai: &[LuoiVe], khoa: &str) -> Result<Option<(LuoiVe, Da)>, String> {
        if self.dang.as_ref().is_none_or(|d| d.khoa != khoa) {
            self.dang = Some(self.dung(ngoai, khoa));
        }
        let Some(d) = self.dang.as_ref().filter(|d| !d.tam.is_empty()) else { return Ok(None) };
        let mut l = LuoiVe { vi_tri: d.giu.iter().map(|&i| self.lot.dinh[i as usize]).collect(), tam: d.tam.clone(), ..Default::default() };
        phap_tuyen(&l.vi_tri, &l.tam, &mut l.phap);
        Ok(Some((l, d.da.clone())))
    }
}

#[cfg(test)]
mod thu {
    use super::*;
    use xuong_kieu::kieu::MoTaVatLieu;

    fn vl(ten: &str) -> MoTaVatLieu {
        MoTaVatLieu { ten: ten.into(), mau_goc: [0.1, 0.2, 0.3, 1.0], anh_mau: Some(0), ..Default::default() }
    }

    /// Nhóm `vai` thành đồ lót riêng và bị gỡ khỏi tệp cùng đỉnh, vật liệu của nó; nhóm khác giữ, đánh số lại.
    #[test]
    fn tach_go_nhom_vai() {
        let t = |a| [a, a + 1, a + 2];
        let nv = NhanVat {
            dinh: (0..9).map(|i| Vec3::splat(i as f32)).collect(),
            tam: vec![t(0), t(1), t(6), t(4), t(2)],
            da: Some(Da { con_tro: (0..10).collect(), xuong: (0..9).collect(), trong_so: vec![1.0; 9] }),
            nhom: vec![
                NhomLuoi { tam: 0..2, vat_lieu: 0, ..Default::default() },
                NhomLuoi { tam: 2..3, vat_lieu: 1, ..Default::default() },
                NhomLuoi { tam: 3..5, vat_lieu: 0, ..Default::default() },
            ],
            ..Default::default()
        };
        let mut kq = KetQuaDoc { nhan_vat: nv, vat_lieu: vec![vl("da"), vl("mat")], ..Default::default() };
        let cu = kq.nhan_vat.clone();
        assert!(tach(&mut kq).is_none() && kq.nhan_vat == cu);
        kq.vat_lieu[1] = vl("vai");
        kq.anh = vec![xuong_kieu::kieu::Anh::Ma { byte: vec![1], mime: "image/png".into() }];
        let l = tach(&mut kq).expect("có đồ lót");
        assert_eq!((l.tam, l.dinh, l.da.xuong, l.mau), (vec![[0, 1, 2]], vec![Vec3::splat(6.0), Vec3::splat(7.0), Vec3::splat(8.0)], vec![6, 7, 8], [0.1, 0.2, 0.3]));
        let nv = &kq.nhan_vat;
        assert_eq!((nv.dinh.len(), nv.tam.clone(), kq.vat_lieu.len(), kq.anh.len()), (7, vec![t(0), t(1), t(4), t(2)], 1, 1));
        assert_eq!(nv.nhom.iter().map(|g| (g.tam.clone(), g.vat_lieu)).collect::<Vec<_>>(), vec![(0..2, 0), (2..4, 0)]);
    }
}
