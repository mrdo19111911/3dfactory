//! Vẽ chế độ "Lệch pháp tuyến" bằng vật liệu sẵn có: mỗi lưới đang hiện chia thành các lưới con theo bậc màu
//! (`VatLieu::Don`). Bật → `canh()` đưa `vat` này thay vật thường; tắt → trả lại y như cũ, bỏ hết lưới con.
use crate::canh_luoi::LuoiDaTai;
use crate::lech_phap_tuyen::{bac, mau, BangKe, Tinh, SO_BAC};
use xuong_ve::kieu::{BoVe, IdLuoi, VatLieu, VatVe, Vec3};

/// Lưới con của một lưới nguồn.
#[derive(Clone, Debug, Default, PartialEq)]
struct Mem {
    nguon: IdLuoi,
    hien: bool,
    vi_tri: Vec<Vec3>,
    ke: BangKe,
    con: Vec<VatVe>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LptCanh {
    pub bat: bool,
    /// Vật vẽ khi bật (gộp mọi lưới con).
    pub vat: Vec<VatVe>,
    mem: Vec<Option<Mem>>,
    tinh: Tinh,
}

impl LptCanh {
    /// Gọi mỗi khung với lưới đang hiện (cùng thứ tự `vat` thường). Chỉ tính lại lưới có đỉnh, id hoặc `hien` đổi.
    pub(crate) fn cap_nhat<'a>(&mut self, nguon: impl Iterator<Item = (&'a LuoiDaTai, &'a VatVe)>, bv: &mut dyn BoVe) {
        let nguon: Vec<_> = if self.bat { nguon.collect() } else { Vec::new() };
        let mut doi = self.mem.len() > nguon.len();
        for m in self.mem.drain(nguon.len().min(self.mem.len())..).flatten() {
            m.con.iter().for_each(|v| bv.bo(v.luoi));
        }
        self.mem.resize_with(nguon.len(), || None);
        for (k, (l, v)) in nguon.iter().enumerate() {
            let m = &self.mem[k];
            if m.as_ref().is_some_and(|m| m.nguon == l.id && m.hien == v.hien && m.vi_tri == l.luoi.vi_tri) {
                continue;
            }
            let ke = self.mem[k].take().map(|m| {
                m.con.iter().for_each(|v| bv.bo(v.luoi));
                m.ke
            });
            self.mem[k] = Some(self.dung(ke, l, v, bv));
            doi = true;
        }
        if doi {
            self.vat = self.mem.iter().flatten().flat_map(|m| m.con.iter().cloned()).collect();
        }
    }

    fn dung(&mut self, ke_cu: Option<BangKe>, l: &LuoiDaTai, v: &VatVe, bv: &mut dyn BoVe) -> Mem {
        let lv = &l.luoi;
        let mut ke = ke_cu.unwrap_or_default();
        if v.hien {
            if !ke.dung_cho(&lv.tam) {
                ke = BangKe::dung(&lv.vi_tri, &lv.tam);
            }
            self.tinh.chay(&lv.vi_tri, &lv.tam, &ke);
        }
        let mut theo_bac: Vec<Vec<usize>> = vec![Vec::new(); SO_BAC + 1];
        if v.hien {
            self.tinh.e.iter().enumerate().for_each(|(t, &e)| theo_bac[bac(e)].push(t));
        }
        let mut dich = vec![u32::MAX; lv.vi_tri.len()];
        let mut con = Vec::new();
        for (b, ds) in theo_bac.iter().enumerate().filter(|(_, d)| !d.is_empty()) {
            let (mut vi_tri, mut phap, mut tam, mut dung) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
            for &t in ds {
                let mut m = [0u32; 3];
                for (o, &i) in m.iter_mut().zip(&lv.tam[t]) {
                    let i = i as usize;
                    if dich[i] == u32::MAX {
                        dich[i] = vi_tri.len() as u32;
                        vi_tri.push(lv.vi_tri[i]);
                        phap.push(lv.phap.get(i).copied().unwrap_or(Vec3::Z));
                        dung.push(i);
                    }
                    *o = dich[i];
                }
                tam.push(m);
            }
            dung.iter().for_each(|&i| dich[i] = u32::MAX);
            let luoi = xuong_ve::kieu::LuoiVe { vi_tri, phap, uv: None, tam, dong: false };
            con.push(VatVe { luoi: bv.tai_luoi(&luoi), vat_lieu: VatLieu::Don(mau(b)), hien: true, ma_chon: v.ma_chon });
        }
        Mem { nguon: l.id, hien: v.hien, vi_tri: lv.vi_tri.clone(), ke, con }
    }
}
