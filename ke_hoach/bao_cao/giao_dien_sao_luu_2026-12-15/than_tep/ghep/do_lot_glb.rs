//! Đồ lót nằm trong tệp GLB do app xuất: lúc xuất, đồ lót là một primitive có vật liệu tên `vai` (`xuat_ao::kem_ao`).
//! Lúc mở, `tach` bỏ các tam giác đó khỏi thân (nếu không, thân vẽ chúng bằng màu da) và `KhoLotGlb` trả chúng như đồ lót
//! của Antonia: lưới riêng đúng màu vải theo dáng thân, bị áo ngoài che thì bỏ phần bị che (`do_lot_che::che_boi`).
use crate::kieu::LuoiVe;
use crate::kieu_ghep::KhoVai;
use std::sync::Arc;
use xuong_bang::kieu::MonDoXem;
use xuong_kieu::kieu::{phap_tuyen, Da, MoTaVatLieu, NhanVat, NhomLuoi, Vec3};
use xuong_vai::do_may::DoMay;
use xuong_vai::kieu::BoDo;

/// Tên vật liệu app ghi cho vải trơn (đồ lót, món áo không có ảnh).
const TEN_VAI: &str = "vai";

/// Tam giác đồ lót (chỉ số đỉnh của thân) + màu vải trong tệp.
pub struct LotGlb {
    tam: Vec<[u32; 3]>,
    mau: [f32; 3],
}

/// Gỡ các nhóm có vật liệu `vai` khỏi `nv.tam` (đỉnh giữ nguyên, các nhóm còn lại đánh số lại). `None` (và `nv` không
/// đổi) nếu thân không có da hoặc không có nhóm nào như thế.
pub fn tach(nv: &mut NhanVat, vl: &[MoTaVatLieu]) -> Option<LotGlb> {
    let vai = |g: &NhomLuoi| vl.get(g.vat_lieu as usize).filter(|v| v.ten == TEN_VAI);
    nv.da.as_ref()?;
    let mau = nv.nhom.iter().find_map(vai)?.mau_goc;
    let mut la = vec![false; nv.tam.len()];
    for g in nv.nhom.iter().filter(|g| vai(g).is_some()) {
        la[g.tam.start as usize..g.tam.end as usize].fill(true);
    }
    // truoc[i] = số tam giác đồ lót đứng trước tam giác i
    let truoc: Vec<u32> = std::iter::once(0).chain(la.iter().scan(0, |s, &x| { *s += u32::from(x); Some(*s) })).collect();
    let tam = nv.tam.iter().zip(&la).filter(|(_, &x)| x).map(|(t, _)| *t).collect();
    let mut i = 0;
    nv.tam.retain(|_| { i += 1; !la[i - 1] });
    nv.nhom.retain(|g| vai(g).is_none());
    for g in &mut nv.nhom {
        g.tam = g.tam.start - truoc[g.tam.start as usize]..g.tam.end - truoc[g.tam.end as usize];
    }
    Some(LotGlb { tam, mau: [mau[0], mau[1], mau[2]] })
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

    fn dung(&self, nv: &NhanVat, than: &[Vec3], ngoai: &[LuoiVe], khoa: &str) -> Option<Dang> {
        let da = nv.da.as_ref()?;
        let (g1, t1) = gon(self.lot.tam.iter().copied(), than.len());
        let vt: Vec<Vec3> = g1.iter().map(|&i| than[i as usize]).collect();
        let mut ph = Vec::new();
        phap_tuyen(&vt, &t1, &mut ph);
        let che = super::do_lot_che::che_boi(&vt, &ph, ngoai);
        let (g2, tam) = gon(t1.into_iter().filter(|t| t.iter().all(|&i| !che[i as usize])), g1.len());
        let giu: Vec<u32> = g2.iter().map(|&i| g1[i as usize]).collect();
        Some(Dang { khoa: khoa.into(), da: da_con(da, &giu), giu, tam })
    }
}

impl KhoVai for KhoLotGlb {
    fn danh_muc(&self) -> Vec<MonDoXem> {
        self.trong.danh_muc()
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
    fn do_lot(&mut self, nv: &NhanVat, than: &[Vec3], ngoai: &[LuoiVe], khoa: &str) -> Result<Option<(LuoiVe, Da)>, String> {
        if than.len() != nv.dinh.len() {
            return Ok(None);
        }
        if self.dang.as_ref().is_none_or(|d| d.khoa != khoa) {
            self.dang = self.dung(nv, than, ngoai, khoa);
        }
        let Some(d) = self.dang.as_ref().filter(|d| !d.tam.is_empty()) else { return Ok(None) };
        let mut l = LuoiVe { vi_tri: d.giu.iter().map(|&i| than[i as usize]).collect(), tam: d.tam.clone(), ..Default::default() };
        phap_tuyen(&l.vi_tri, &l.tam, &mut l.phap);
        Ok(Some((l, d.da.clone())))
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    fn vl(ten: &str) -> MoTaVatLieu {
        MoTaVatLieu { ten: ten.into(), mau_goc: [0.1, 0.2, 0.3, 1.0], ..Default::default() }
    }

    /// Nhóm `vai` bị gỡ khỏi thân, nhóm khác giữ và đánh số lại; không có nhóm `vai` thì thân không đổi.
    #[test]
    fn tach_go_nhom_vai() {
        let t = |a| [a, a + 1, a + 2];
        let mut nv = NhanVat {
            dinh: vec![Vec3::ZERO; 12],
            tam: vec![t(0), t(1), t(2), t(3), t(4)],
            da: Some(Da { con_tro: vec![0; 13], ..Default::default() }),
            nhom: vec![
                NhomLuoi { tam: 0..2, vat_lieu: 0, ..Default::default() },
                NhomLuoi { tam: 2..4, vat_lieu: 1, ..Default::default() },
                NhomLuoi { tam: 4..5, vat_lieu: 0, ..Default::default() },
            ],
            ..Default::default()
        };
        let cu = nv.clone();
        assert!(tach(&mut nv, &[vl("da"), vl("mat")]).is_none() && nv == cu);
        let l = tach(&mut nv, &[vl("da"), vl("vai")]).expect("có đồ lót");
        assert_eq!((l.tam, l.mau), (vec![t(2), t(3)], [0.1, 0.2, 0.3]));
        assert_eq!(nv.tam, vec![t(0), t(1), t(4)]);
        assert_eq!(nv.nhom.iter().map(|g| g.tam.clone()).collect::<Vec<_>>(), vec![0..2, 2..3]);
    }
}
