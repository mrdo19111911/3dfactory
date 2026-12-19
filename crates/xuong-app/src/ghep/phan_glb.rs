//! Các phần nằm sẵn trong thân mở từ GLB (tóc, mắt, răng, mi, mày, áo…): nhận ra theo TÊN vật liệu (bộ đọc GLB không biết
//! loại), dựng MỘT lần lúc mở tệp.
//! - `luoi`: tầng GanDa trả mỗi phần một lưới, cảnh tô bằng màu và ảnh của tệp (`phan_glb_ve.rs`).
//! - `co_the`: thân không tóc, mi, mày — dùng để mặc đồ (tóc nằm trong thân bị coi là khối đặc, đẩy rách áo).
//! Nhân vật không đổi nên xuất lại vẫn như cũ. Không nhận ra phần nào → một lưới thân, mặc đồ trên cả lưới như trước.
use crate::ghep::do_lot_glb::{da_con, gon};
use crate::ghep::mat_mi::BoPhan;
use crate::ghep::mau_ao::MauAo;
use crate::ghep::vat_lieu_tep::{giu, Giu};
use crate::kieu::LuoiVe;
use std::collections::BTreeMap;
use std::sync::Arc;
use xuong_anh::png::ra_rgba8;
use xuong_kieu::kieu::{phap_tuyen, Anh, Da, Mat4, MoTaVatLieu, NhanVat, Vec2, Vec3};
use xuong_toc::toc_the_kieu::{anh_tu_tep, phap_khoi, tu_srgb};
use xuong_vai::do_may::tam_da;
use xuong_vai::kieu::{BoDo, Manh};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loai {
    /// Bộ phận do app ghi (`xuat_mat::vat_lieu`).
    Be(BoPhan),
    Toc,
    /// Sợi màu riêng, không theo màu tóc: lông mu; mi, mày dạng thẻ ảnh của tệp lạ.
    Soi,
    /// Áo quần xuất kèm.
    Vai,
}

/// Loại của vật liệu tên `ten`; None = da hoặc không nhận ra. `app` = tệp do app xuất có chia bộ phận: tên lạ là áo
/// (áo xuất kèm giữ tên vật liệu của tệp áo).
fn loai_cua(ten: &str, app: bool) -> Option<Loai> {
    use BoPhan::{Loi, LongMay, LongMi, Luoi, Mat, Mong, Rang};
    let be = [("mat", Mat), ("rang", Rang), ("loi", Loi), ("luoi", Luoi), ("mong", Mong), ("long_mi", LongMi), ("long_may", LongMay)];
    let t = ten.to_lowercase();
    match be.iter().find(|b| app && b.0 == t) {
        Some(b) => Some(Loai::Be(b.1)),
        None if t == "da" => None,
        None if t == "long_mu" || t.contains("lash") || t.contains("brow") => Some(Loai::Soi),
        None if t.contains("hair") || t.split(|c: char| !c.is_alphanumeric()).any(|x| x == "toc") => Some(Loai::Toc),
        None => app.then_some(Loai::Vai),
    }
}

/// Một phần của thân (chỉ số đỉnh của `NhanVat` mở từ tệp).
#[derive(Debug, PartialEq)]
pub struct Phan {
    pub loai: Loai,
    giu: Vec<u32>,
    tam: Vec<[u32; 3]>,
    uv: Option<Vec<Vec2>>,
    /// Sợi: pháp tuyến ở tư thế nghỉ, xoay theo xương (thẻ mảnh tính lại từ tam giác thì sáng tối lẫn lộn).
    phap: Option<Vec<Vec3>>,
    pub nham: f32,
    /// Màu tuyến tính hai đầu dải (bộ phận) hoặc màu sợi; None = da của tệp không chia bộ phận.
    pub mau: Option<[[f32; 3]; 2]>,
}

/// Các phần của một tệp. `phan` rỗng = không nhận ra phần nào.
#[derive(Debug, PartialEq)]
pub struct PhanTep {
    /// Phần 0 = da và mọi thứ không nhận ra.
    pub phan: Vec<Phan>,
    /// Ảnh của tệp, cùng thứ tự `phan` (giải mã dần ở luồng nền như ảnh vải).
    pub mau: Arc<MauAo>,
    /// None = không có tóc, mi, mày.
    pub co_the: Option<Arc<NhanVat>>,
    _giu: Option<Giu>,
}

impl Phan {
    fn moi(nv: &NhanVat, loai: Loai, app: bool, tam: &[[u32; 3]], v: Option<&MoTaVatLieu>, anh: &[Anh]) -> Phan {
        let (giu, tam) = gon(tam.iter().copied(), nv.dinh.len());
        let anh = v.and_then(|v| ra_rgba8(anh.get(v.anh_mau? as usize)?).ok());
        let goc: [f32; 3] = std::array::from_fn(|c| v.map_or(1.0, |v| v.mau_goc[c]));
        let mau = match (&anh, loai) {
            (None, _) | (_, Loai::Vai) => [goc; 2],
            (Some(a), Loai::Be(_)) => [0, a.rong as usize - 1].map(|x| std::array::from_fn(|c| tu_srgb(a.dl[x * 4 + c]) * goc[c])),
            (Some(a), _) => {
                let tb = anh_tu_tep(a.clone()).trung_binh;
                [std::array::from_fn(|c| tb[c] * goc[c]); 2]
            }
        };
        // app nén uv.x của bộ phận vào giữa ảnh dải màu (`xuat_mat::chia`): giãn lại cho đúng uv lúc vẽ trong app
        let uv_moi = |t: Vec2| match loai {
            Loai::Be(BoPhan::LongMi | BoPhan::LongMay) => Vec2::new(0.0, (t.x - 0.25) * 2.0),
            Loai::Be(b) if app && b != BoPhan::Mat => Vec2::new((t.x - 0.25) * 2.0, t.y),
            _ => t,
        };
        let soi = matches!(loai, Loai::Toc | Loai::Soi | Loai::Be(BoPhan::LongMi | BoPhan::LongMay));
        let phap = soi.then(|| {
            let dinh: Vec<Vec3> = giu.iter().map(|&i| nv.dinh[i as usize]).collect();
            let mut ph = Vec::new();
            match &nv.phap {
                Some(p) => ph.extend(giu.iter().map(|&i| p[i as usize])),
                None => phap_tuyen(&dinh, &tam, &mut ph),
            }
            // tên trơn "toc" = kiểu app tự sinh (không có ghi công): thẻ đã quay đúng hướng, trong app cũng không tô theo khối
            if loai == Loai::Toc && !(app && v.is_some_and(|v| v.ten == "toc")) {
                phap_khoi(&dinh, &mut ph);
            }
            ph
        });
        let uv = nv.uv.as_ref().map(|u| giu.iter().map(|&i| uv_moi(u[i as usize])).collect());
        Phan { loai, giu, tam, uv, phap, nham: v.map_or(0.5, |v| v.nham), mau: v.map(|_| mau) }
    }
}

impl PhanTep {
    /// `nv` đã `vat_lieu_tep::gui` và `do_lot_glb::tach`; `vl`, `anh` của tệp.
    pub fn moi(nv: &NhanVat, vl: &[MoTaVatLieu], anh: Vec<Anh>) -> PhanTep {
        let app = vl.iter().any(|v| v.ten == "mat");
        // 0 = da và phần không nhận ra; i + 1 = vật liệu i
        let mut nhom: BTreeMap<usize, (Loai, Vec<[u32; 3]>)> = BTreeMap::from([(0, (Loai::Be(BoPhan::Da), Vec::new()))]);
        for g in nv.nhom_hieu_luc() {
            let i = g.vat_lieu as usize;
            let (k, loai) = vl.get(i).and_then(|v| loai_cua(&v.ten, app)).map_or((0, Loai::Be(BoPhan::Da)), |l| (i + 1, l));
            nhom.entry(k).or_insert((loai, Vec::new())).1.extend_from_slice(&nv.tam[g.tam.start as usize..g.tam.end as usize]);
        }
        let toc = |l: Loai| matches!(l, Loai::Toc | Loai::Soi | Loai::Be(BoPhan::LongMi | BoPhan::LongMay));
        let co_the = nhom.values().any(|g| toc(g.0)).then(|| {
            let (giu, tam) = gon(nhom.values().filter(|g| !toc(g.0)).flat_map(|g| g.1.iter().copied()), nv.dinh.len());
            let dinh = giu.iter().map(|&i| nv.dinh[i as usize]).collect();
            Arc::new(NhanVat { ten: nv.ten.clone(), dinh, tam, khung: nv.khung.clone(), da: nv.da.as_ref().map(|d| da_con(d, &giu)), ..Default::default() })
        });
        if nhom.len() == 1 {
            nhom.clear();
        }
        let da = vl.iter().position(|v| app && v.ten == "da");
        let vl_cua = |k: usize| k.checked_sub(1).or(da);
        let phan: Vec<Phan> = nhom.iter().map(|(&k, (l, t))| Phan::moi(nv, *l, app, t, vl_cua(k).map(|i| &vl[i]), &anh)).collect();
        // ảnh dải màu đã đọc thành hai màu, không cần lên bộ vẽ
        let can = |k: usize, l: Loai| vl_cua(k).filter(|_| !matches!(l, Loai::Be(b) if b != BoPhan::Mat)).map(|i| i as u32);
        let manh = nhom.iter().map(|(&k, g)| Manh { vat_lieu: can(k, g.0), ..Default::default() }).collect();
        let mau = MauAo::tu_bo(&Arc::new(BoDo { manh, vat_lieu: vl.to_vec(), anh: Arc::new(anh), ..Default::default() }));
        PhanTep { phan, mau: Arc::new(mau), co_the, _giu: giu(nv) }
    }

    /// Tam giác còn vẽ của phần da và móng (chỉ số phần, tam giác). `da_an` theo đỉnh của tệp (đồ may sẵn che đỉnh nào theo
    /// chỉ số Antonia, trùng chỉ số tệp); `None` → đủ. Đỉnh ngoài `da_an` không bị che.
    pub fn tam_con(&self, da_an: Option<&[bool]>) -> Vec<(usize, Vec<[u32; 3]>)> {
        let da_hay_mong = |l| matches!(l, Loai::Be(BoPhan::Da | BoPhan::Mong));
        let mut ra = Vec::new();
        for (i, p) in self.phan.iter().enumerate().filter(|p| da_hay_mong(p.1.loai)) {
            ra.push((i, match da_an {
                None => p.tam.clone(),
                Some(an) => tam_da(&p.tam, &p.giu.iter().map(|&g| an.get(g as usize) == Some(&true)).collect::<Vec<_>>()),
            }));
        }
        ra
    }

    /// Lưới vẽ của từng phần; `dinh`, `phap` = cả thân đã gắn da, `mtd` = ma trận da.
    pub fn luoi(&self, dinh: &[Vec3], phap: &[Vec3], da: Option<&Da>, mtd: &[Mat4]) -> Vec<LuoiVe> {
        let xoay = |da: &Da, i: u32, n: Vec3| {
            let (xs, ws) = da.hang(i as usize);
            xs.iter().zip(ws).fold(Vec3::ZERO, |s, (&x, &w)| s + mtd[x as usize].transform_vector3(n) * w).normalize_or(n)
        };
        self.phan
            .iter()
            .map(|p| LuoiVe {
                vi_tri: p.giu.iter().map(|&i| dinh[i as usize]).collect(),
                phap: match (&p.phap, da) {
                    (Some(nghi), Some(da)) => p.giu.iter().zip(nghi).map(|(&i, &n)| xoay(da, i, n)).collect(),
                    _ => p.giu.iter().map(|&i| phap[i as usize]).collect(),
                },
                uv: p.uv.clone(),
                tam: p.tam.clone(),
                dong: true,
            })
            .collect()
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    /// Che theo chỉ số đỉnh của TỆP (qua `giu`): tam giác có cả ba đỉnh bị che thì bỏ; đỉnh ngoài `da_an` không bị che.
    #[test]
    fn che_da_theo_chi_so_tep() {
        let phan = |loai, giu: Vec<u32>| Phan { loai, giu, tam: vec![[0, 1, 2], [1, 2, 3]], uv: None, phap: None, nham: 0.5, mau: None };
        let p = PhanTep {
            phan: vec![phan(Loai::Be(BoPhan::Da), vec![10, 11, 12, 13]), phan(Loai::Toc, vec![10, 11, 12, 13]), phan(Loai::Be(BoPhan::Mong), vec![0, 1, 2, 3])],
            mau: Arc::new(MauAo::tu_bo(&Arc::new(BoDo::default()))),
            co_the: None,
            _giu: None,
        };
        let mut an = vec![false; 13];
        an[10..13].fill(true); // đỉnh 10, 11, 12 bị che; 13 ngoài khoảng
        assert_eq!(p.tam_con(Some(&an)), vec![(0, vec![[1, 2, 3]]), (2, vec![[0, 1, 2], [1, 2, 3]])]);
        assert_eq!(p.tam_con(None), vec![(0, vec![[0, 1, 2], [1, 2, 3]]), (2, vec![[0, 1, 2], [1, 2, 3]])]);
    }

    #[test]
    fn nhan_loai_theo_ten() {
        for (ten, app, loai) in [
            ("mat", true, Some(Loai::Be(BoPhan::Mat))),
            ("long_may", true, Some(Loai::Be(BoPhan::LongMay))),
            ("toc — tên tác giả (CC-BY)", true, Some(Loai::Toc)),
            ("MI_Skirt_NPC002", true, Some(Loai::Vai)),
            ("da", true, None),
            ("N00_000_Hair_00_HAIR", false, Some(Loai::Toc)),
            ("Eyelashes", false, Some(Loai::Soi)),
            ("stocking", false, None),
            ("mat", false, None),
            ("Body_SKIN", false, None),
        ] {
            assert_eq!(loai_cua(ten, app), loai, "{ten}");
        }
    }
}
