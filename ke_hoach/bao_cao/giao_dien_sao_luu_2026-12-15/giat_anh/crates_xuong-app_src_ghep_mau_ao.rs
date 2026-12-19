//! Màu và ảnh vải có sẵn trong tệp áo (`BoDo::{vat_lieu, anh}`) → màu từng phần của lưới áo.
//! - `MauAo`: dựng MỘT lần mỗi món (ảnh giải mã song song), tầng Vai nhớ theo id và gửi ở `DuLieuTang::mau_ao` (cùng
//!   chỉ số `luoi`). Không phụ thuộc dáng nên kéo thanh vẫn dùng đúng `Arc` cũ.
//! - Lưới món đồ ở `KetQuaTang::luoi` vẫn là MỘT lưới gộp theo thứ tự mảnh (áo đung đưa, xuất dựa vào đó); chỉ khi lên
//!   cảnh mới tách theo phần (`tach_tang`).
//! - `AnhVai`: ảnh đang nằm trên bộ vẽ; cùng `Arc` thì không tải lại, món thôi mặc thì bỏ ảnh.
use crate::kieu::{KetQuaTang, LuoiVe};
use std::collections::BTreeSet;
use std::ops::Range;
use std::sync::Arc;
use xuong_anh::mip::thu_nho;
use xuong_anh::png::ra_rgba8;
use xuong_kieu::kieu::{Anh, AnhRgba8};
use xuong_vai::kieu::BoDo;
use xuong_ve::kieu::{BoVe, IdAnh, VlVai};

/// Cạnh dài nhất của ảnh đưa lên bộ vẽ (px).
const CANH_ANH: u32 = 2048;

/// Một mảnh của lưới gộp: đoạn đỉnh, đoạn tam giác và màu của nó.
#[derive(Clone, Debug, PartialEq)]
pub struct PhanAo {
    pub dinh: Range<usize>,
    pub tam: Range<usize>,
    /// Màu tuyến tính, nhân với ảnh màu nếu có.
    pub mau_goc: [f32; 3],
    /// Chỉ số trong `MauAo::anh`.
    pub anh_mau: Option<usize>,
    pub anh_phap: Option<usize>,
}

/// Màu của một món đồ theo mảnh + ảnh đã giải mã.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MauAo {
    pub phan: Vec<PhanAo>,
    pub anh: Vec<AnhRgba8>,
}

/// Ảnh có phải ảnh pháp tuyến không: hướng trung bình phải gần (0, 0, 1). Tệp áo có khi trỏ nhầm ảnh màu hay ảnh
/// kim loại vào chỗ ảnh pháp tuyến; dùng chúng thì mặt vải gồ ghề sai.
fn la_anh_phap(a: &AnhRgba8) -> bool {
    let n = (a.dl.len() / 4).max(1) as f32;
    let tong = a.dl.chunks_exact(4).fold([0u64; 3], |s, p| [s[0] + p[0] as u64, s[1] + p[1] as u64, s[2] + p[2] as u64]);
    let [x, y, z] = tong.map(|s| s as f32 / n / 127.5 - 1.0);
    x.abs() < 0.2 && y.abs() < 0.2 && z > 0.5
}

/// Giải mã ảnh `a` (`phap` = ảnh pháp tuyến, đọc tuyến tính). Không giải được / không phải ảnh pháp tuyến → `None`.
fn giai(a: &Anh, phap: bool) -> Option<AnhRgba8> {
    let mut r = ra_rgba8(a).map_err(|e| eprintln!("ảnh vải: {e:?}")).ok()?;
    r.srgb = !phap;
    if phap && !la_anh_phap(&r) {
        return None;
    }
    Some(if r.rong.max(r.cao) > CANH_ANH { thu_nho(&r, CANH_ANH) } else { r })
}

impl MauAo {
    /// Đọc màu của bộ `bo`; phần thứ k = mảnh thứ k của bộ (đúng thứ tự lưới gộp).
    pub fn tu_bo(bo: &BoDo) -> MauAo {
        let vl = |k: usize| bo.manh[k].vat_lieu.and_then(|i| bo.vat_lieu.get(i as usize));
        let ds = || (0..bo.manh.len()).filter_map(vl);
        let can: BTreeSet<(u32, bool)> = ds().filter_map(|v| Some((v.anh_mau?, false))).chain(ds().filter_map(|v| Some((v.anh_phap?, true)))).collect();
        let giai: Vec<Option<AnhRgba8>> = std::thread::scope(|s| {
            let tho: Vec<_> = can.iter().map(|&(i, phap)| s.spawn(move || giai(bo.anh.get(i as usize)?, phap))).collect();
            tho.into_iter().map(|t| t.join().ok().flatten()).collect()
        });
        let mut ra = MauAo::default();
        let mut cho = std::collections::BTreeMap::new();
        for (khoa, a) in can.into_iter().zip(giai) {
            if let Some(a) = a {
                cho.insert(khoa, ra.anh.len());
                ra.anh.push(a);
            }
        }
        let (mut d, mut t) = (0, 0);
        for (k, m) in bo.manh.iter().enumerate() {
            let v = vl(k);
            let anh = |i: Option<u32>, phap: bool| cho.get(&(i?, phap)).copied();
            ra.phan.push(PhanAo {
                dinh: d..d + m.dinh.len(),
                tam: t..t + m.tam.len(),
                mau_goc: v.map_or(VlVai::default().mau_goc, |v| [v.mau_goc[0], v.mau_goc[1], v.mau_goc[2]]),
                anh_mau: anh(v.and_then(|v| v.anh_mau), false),
                anh_phap: anh(v.and_then(|v| v.anh_phap), true),
            });
            (d, t) = (d + m.dinh.len(), t + m.tam.len());
        }
        ra
    }

    /// `l` có đúng là lưới gộp của món này không (đủ đỉnh, đủ tam giác).
    fn khop(&self, l: &LuoiVe) -> bool {
        self.phan.last().is_some_and(|p| p.dinh.end == l.vi_tri.len() && p.tam.end == l.tam.len())
    }
}

/// Lưới riêng của phần `p` cắt từ lưới gộp `l`.
fn cat(l: &LuoiVe, p: &PhanAo) -> LuoiVe {
    let dau = p.dinh.start as u32;
    LuoiVe {
        vi_tri: l.vi_tri[p.dinh.clone()].to_vec(),
        phap: l.phap[p.dinh.clone()].to_vec(),
        uv: l.uv.as_ref().map(|u| u[p.dinh.clone()].to_vec()),
        tam: l.tam[p.tam.clone()].iter().map(|t| t.map(|i| i - dau)).collect(),
        dong: l.dong,
    }
}

/// Ảnh vải đang nằm trên bộ vẽ, theo món.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct AnhVai(Vec<(Arc<MauAo>, Vec<IdAnh>)>);

impl AnhVai {
    /// Giữ đúng ảnh của các món `moi`: món đã tải thì dùng lại, món mới thì tải, món thôi mặc thì bỏ ảnh.
    fn dat(&mut self, moi: &[Option<Arc<MauAo>>], bv: &mut dyn BoVe) {
        let mut cu = std::mem::take(&mut self.0);
        for m in moi.iter().flatten() {
            let co = cu.iter().position(|(c, _)| Arc::ptr_eq(c, m));
            self.0.push(co.map_or_else(|| (m.clone(), m.anh.iter().map(|a| bv.tai_anh(a)).collect()), |i| cu.swap_remove(i)));
        }
        cu.iter().flat_map(|(_, id)| id).for_each(|&id| bv.bo_anh(id));
    }
}

/// Kết quả tầng Vai → lưới lên cảnh (mỗi phần một lưới) + vật liệu của từng lưới. Đồ lót (lưới đầu, nếu có) và món
/// không có màu thì giữ nguyên một lưới.
pub(crate) fn tach_tang(k: &KetQuaTang, anh: &mut AnhVai, bv: &mut dyn BoVe) -> (Vec<LuoiVe>, Vec<VlVai>) {
    anh.dat(&k.du_lieu.mau_ao, bv);
    let (mut luoi, mut vl) = (Vec::new(), Vec::new());
    for (i, l) in k.luoi.iter().enumerate() {
        let mau = k.du_lieu.mau_ao.get(i).and_then(|m| m.as_ref()).filter(|m| m.khop(l));
        let Some(m) = mau else {
            let lot = k.du_lieu.do_lot.filter(|_| i == 0);
            vl.push(lot.map_or_else(VlVai::default, |mau_goc| VlVai { mau_goc, ..VlVai::default() }));
            luoi.push(l.clone());
            continue;
        };
        let id = &anh.0.iter().find(|(c, _)| Arc::ptr_eq(c, m)).expect("ảnh vừa đặt").1;
        for p in &m.phan {
            luoi.push(cat(l, p));
            vl.push(VlVai { mau: p.anh_mau.map(|a| id[a]), mau_goc: p.mau_goc, phap: p.anh_phap.map(|a| id[a]), ..VlVai::default() });
        }
    }
    (luoi, vl)
}
