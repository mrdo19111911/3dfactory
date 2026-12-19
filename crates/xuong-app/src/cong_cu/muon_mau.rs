//! Mượn lại vật liệu (màu, ảnh) từ nhân vật đã gửi đi cho kết quả của công cụ chỉ trả hình học (D29).
//! Hàm thuần: không đụng đĩa. Luật: xem `muon`.
use std::collections::{BTreeSet, HashMap};
use xuong_glb::kieu::KetQuaDoc;
use xuong_kieu::kieu::{Anh, MoTaVatLieu};

/// Vật liệu của `kq` đang được phần lưới dùng mà không có ảnh nào (ứng viên để mượn; còn phải qua `nen_muon` theo cặp).
/// Chỉ khi lưới có UV; theo thứ tự tăng.
pub fn thieu_anh(kq: &KetQuaDoc) -> Vec<usize> {
    if kq.nhan_vat.uv.is_none() {
        return Vec::new();
    }
    let dung: BTreeSet<usize> = kq.nhan_vat.nhom_hieu_luc().iter().map(|g| g.vat_lieu as usize).collect();
    dung.into_iter().filter(|&i| kq.vat_lieu.get(i).is_some_and(|v| khong_anh(v))).collect()
}

fn khong_anh(v: &MoTaVatLieu) -> bool {
    v.anh_mau.is_none() && v.anh_phap.is_none() && v.anh_kim_nham.is_none()
}

/// Cặp đã khớp (kết quả `r`, bên gửi `v`): mượn khi `r` không ảnh, `v` có ảnh, và màu gốc `r` còn trắng hoặc ≈ của `v`
/// (khác cả hai ⇒ công cụ cố ý đổi ⇒ giữ).
fn nen_muon(r: &MoTaVatLieu, v: &MoTaVatLieu) -> bool {
    let gan = r.mau_goc.iter().zip(&v.mau_goc).all(|(a, b)| (a - b).abs() <= 1e-3);
    khong_anh(r) && !khong_anh(v) && (r.mau_goc == [1.0; 4] || gan)
}

/// Chép ảnh `i` của `vao` sang `ra` (một lần mỗi ảnh nhờ `bang`), trả chỉ số mới.
fn chep_anh(ra: &mut Vec<Anh>, vao: &[Anh], bang: &mut HashMap<u32, u32>, i: u32) -> Option<u32> {
    if let Some(&m) = bang.get(&i) {
        return Some(m);
    }
    let a = vao.get(i as usize)?.clone();
    ra.push(a);
    let m = ra.len() as u32 - 1;
    bang.insert(i, m);
    Some(m)
}

/// Vật liệu bên gửi `v` với chỉ số ảnh đổi sang danh sách ảnh của kết quả.
fn mang_sang(ra: &mut Vec<Anh>, vao: &KetQuaDoc, bang: &mut HashMap<u32, u32>, v: &MoTaVatLieu) -> MoTaVatLieu {
    let mut m = v.clone();
    for o in [&mut m.anh_mau, &mut m.anh_phap, &mut m.anh_kim_nham] {
        *o = o.and_then(|i| chep_anh(ra, &vao.anh, bang, i));
    }
    m
}

/// Mượn vật liệu của `vao` (nhân vật đã gửi) cho các vật liệu của `ra` đang thiếu ảnh nền. Trả (số đã mượn, số thiếu).
/// - Bước 1 theo tên (so đúng từng ký tự; tên rỗng hoặc trùng ở một trong hai bên thì bỏ qua): thay nguyên vật liệu,
///   chép ảnh nó dùng (mỗi ảnh một lần).
/// - Bước 2 theo vị trí, chỉ khi cùng số phần lưới: phần thứ i của `ra` dùng vật liệu còn thiếu ⇒ mượn vật liệu của
///   phần thứ i bên gửi, nếu vật liệu đó chưa bị bước 1 mượn VÀ chỉ đúng một phần của `ra` dùng vật liệu thiếu ấy
///   (nhiều phần dùng chung một vật liệu thì không biết chia ra sao ⇒ để nguyên).
/// - Cặp không đáng mượn (`nen_muon` sai: bên gửi không ảnh, hoặc công cụ đã đổi màu gốc) ⇒ giữ, không tính là thiếu.
/// - Vật liệu đã có ảnh giữ nguyên; không mượn được thì để nguyên.
pub fn muon(ra: &mut KetQuaDoc, vao: &KetQuaDoc) -> (usize, usize) {
    let thieu = thieu_anh(ra);
    let mut bang = HashMap::new();
    let mut da_muon = BTreeSet::new();
    let (mut so_muon, mut loai) = (0, 0);
    let mut sot = Vec::new();
    for &i in &thieu {
        let ten = &ra.vat_lieu[i].ten;
        let duy_nhat = |ds: &[MoTaVatLieu]| ds.iter().filter(|v| v.ten == *ten).count() == 1;
        let j = if ten.is_empty() || !duy_nhat(&vao.vat_lieu) || !duy_nhat(&ra.vat_lieu) {
            None
        } else {
            vao.vat_lieu.iter().position(|v| v.ten == *ten)
        };
        let Some(j) = j else {
            sot.push(i);
            continue;
        };
        da_muon.insert(j);
        if !nen_muon(&ra.vat_lieu[i], &vao.vat_lieu[j]) {
            loai += 1;
            continue;
        }
        let m = mang_sang(&mut ra.anh, vao, &mut bang, &vao.vat_lieu[j]);
        so_muon += usize::from(m != ra.vat_lieu[i]);
        ra.vat_lieu[i] = m;
    }
    let (g_ra, g_vao) = (ra.nhan_vat.nhom_hieu_luc(), vao.nhan_vat.nhom_hieu_luc());
    if g_ra.len() == g_vao.len() {
        for (a, b) in g_ra.iter().zip(&g_vao) {
            let (i, j) = (a.vat_lieu as usize, b.vat_lieu as usize);
            let so_dung = g_ra.iter().filter(|g| g.vat_lieu as usize == i).count();
            if so_dung != 1 || !sot.contains(&i) || da_muon.contains(&j) {
                continue;
            }
            let Some(v) = vao.vat_lieu.get(j) else { continue };
            sot.retain(|&k| k != i);
            if !nen_muon(&ra.vat_lieu[i], v) {
                loai += 1;
                continue;
            }
            let m = mang_sang(&mut ra.anh, vao, &mut bang, v);
            so_muon += usize::from(m != ra.vat_lieu[i]);
            ra.vat_lieu[i] = m;
        }
    }
    (so_muon, thieu.len() - loai)
}

#[cfg(test)]
mod test {
    use super::*;
    use xuong_kieu::kieu::{NhanVat, NhomLuoi};

    fn anh(b: u8) -> Anh {
        Anh::Ma { byte: vec![b], mime: "image/png".into() }
    }
    fn vl(ten: &str, mau: Option<u32>, c: f32) -> MoTaVatLieu {
        MoTaVatLieu { ten: ten.into(), anh_mau: mau, mau_goc: [c, c, c, 1.0], ..Default::default() }
    }
    /// Mỗi vật liệu một phần lưới (vật liệu i ↔ phần i).
    fn kq(v: Vec<MoTaVatLieu>, a: Vec<Anh>) -> KetQuaDoc {
        let n = v.len() as u32;
        let nhan_vat = NhanVat {
            uv: Some(Vec::new()),
            nhom: (0..n).map(|i| NhomLuoi { tam: i..i + 1, vat_lieu: i, ..Default::default() }).collect(),
            ..Default::default()
        };
        KetQuaDoc { nhan_vat, hoat_anh: Vec::new(), vat_lieu: v, anh: a, canh_bao: Vec::new() }
    }

    #[test]
    fn muon_theo_ten_va_anh_dung_chung_chep_mot_lan() {
        let vao = kq(vec![vl("a", Some(1), 0.5), vl("b", Some(1), 0.6), vl("c", Some(0), 0.7)], vec![anh(10), anh(11)]);
        let mut ra = kq(vec![vl("b", None, 1.0), vl("a", None, 1.0)], vec![]);
        assert_eq!(muon(&mut ra, &vao), (2, 2));
        assert_eq!(ra.anh, vec![anh(11)]);
        assert_eq!((ra.vat_lieu[0].anh_mau, ra.vat_lieu[1].anh_mau), (Some(0), Some(0)));
        assert_eq!(ra.vat_lieu[0].mau_goc[0], 0.6);
        assert_eq!(ra.vat_lieu[1].mau_goc[0], 0.5);
    }

    #[test]
    fn co_anh_rieng_thi_giu() {
        let vao = kq(vec![vl("a", Some(0), 0.5)], vec![anh(1)]);
        let mut ra = kq(vec![vl("a", Some(0), 0.9)], vec![anh(2)]);
        let truoc = ra.clone();
        assert_eq!(muon(&mut ra, &vao), (0, 0));
        assert_eq!((ra.vat_lieu, ra.anh), (truoc.vat_lieu, truoc.anh));
    }

    #[test]
    fn ten_hong_cung_so_phan_thi_muon_theo_vi_tri() {
        let vao = kq(vec![vl("a", Some(0), 0.5), vl("toc", Some(1), 0.6)], vec![anh(1), anh(2)]);
        let mut ra = kq(vec![vl("a", None, 1.0), vl("t?c", None, 1.0)], vec![]);
        assert_eq!(muon(&mut ra, &vao), (2, 2));
        assert_eq!(ra.vat_lieu[1].ten, "toc");
        assert_eq!(ra.anh, vec![anh(1), anh(2)]);
        assert_eq!(ra.vat_lieu[1].anh_mau, Some(1));
    }

    #[test]
    fn khac_so_phan_thi_khong_muon_theo_vi_tri() {
        let vao = kq(vec![vl("a", Some(0), 0.5), vl("toc", Some(1), 0.6), vl("x", None, 0.2)], vec![anh(1), anh(2)]);
        let mut ra = kq(vec![vl("a", None, 1.0), vl("t?c", None, 1.0)], vec![]);
        assert_eq!(muon(&mut ra, &vao), (1, 2));
        assert_eq!(ra.vat_lieu[1], vl("t?c", None, 1.0));
    }

    #[test]
    fn vat_lieu_ben_gui_da_muon_theo_ten_thi_khong_muon_lai() {
        let vao = kq(vec![vl("a", Some(0), 0.5), vl("b", Some(1), 0.6)], vec![anh(1), anh(2)]);
        let mut ra = kq(vec![vl("b", None, 1.0), vl("hong", None, 1.0)], vec![]);
        assert_eq!(muon(&mut ra, &vao), (1, 2)); // vị trí 1 bên gửi là "b", đã bị bước 1 mượn
        assert_eq!(ra.vat_lieu[1], vl("hong", None, 1.0));
    }

    /// Như `kq` nhưng chỉ rõ phần lưới k dùng vật liệu `dung[k]`.
    fn kq_dung(v: Vec<MoTaVatLieu>, a: Vec<Anh>, dung: &[u32]) -> KetQuaDoc {
        let mut k = kq(v, a);
        k.nhan_vat.nhom = dung.iter().enumerate().map(|(i, &m)| NhomLuoi { tam: i as u32..i as u32 + 1, vat_lieu: m, ..Default::default() }).collect();
        k
    }

    #[test]
    fn vat_lieu_dung_chung_nhieu_phan_thi_khong_muon_theo_vi_tri() {
        let vao = kq(vec![vl("da", Some(0), 0.5), vl("ao", Some(1), 0.6)], vec![anh(1), anh(2)]);
        let mut ra = kq_dung(vec![vl("mac_dinh", None, 1.0)], vec![], &[0, 0]);
        let truoc = ra.clone();
        assert_eq!(muon(&mut ra, &vao), (0, 1));
        assert_eq!((&ra.vat_lieu, &ra.anh), (&truoc.vat_lieu, &truoc.anh));
    }

    #[test]
    fn ten_rong_hoac_trung_thi_khong_khop_theo_ten() {
        // tên rỗng cả hai bên, khác số phần ⇒ không bước 2: không mượn
        let vao = kq(vec![vl("", Some(0), 0.5), vl("x", Some(1), 0.6), vl("y", None, 0.1)], vec![anh(1), anh(2)]);
        let mut ra = kq(vec![vl("", None, 1.0), vl("x", None, 1.0)], vec![]);
        assert_eq!(muon(&mut ra, &vao), (1, 2)); // chỉ "x" khớp
        assert_eq!(ra.vat_lieu[0], vl("", None, 1.0));
        // tên trùng bên gửi
        let vao = kq(vec![vl("m", Some(0), 0.5), vl("m", Some(1), 0.6), vl("y", None, 0.1)], vec![anh(1), anh(2)]);
        let mut ra = kq(vec![vl("m", None, 1.0)], vec![]);
        assert_eq!(muon(&mut ra, &vao), (0, 1));
        // tên trùng bên ra
        let vao = kq(vec![vl("m", Some(0), 0.5), vl("y", None, 0.1)], vec![anh(1)]);
        let mut ra = kq(vec![vl("m", None, 1.0), vl("m", None, 1.0), vl("z", None, 1.0)], vec![]);
        assert_eq!(muon(&mut ra, &vao), (0, 3));
    }

    #[test]
    fn vat_lieu_da_doi_mau_goc_hoac_co_anh_phap_thi_khong_ghi_de() {
        let vao = kq(vec![vl("a", Some(0), 0.5), vl("b", Some(1), 0.6)], vec![anh(1), anh(2)]);
        let mut a = vl("a", None, 0.2); // công cụ cố ý đổi màu gốc
        let mut b = vl("b", None, 1.0);
        b.anh_phap = Some(0); // ảnh pháp tuyến riêng
        a.kim_loai = 0.3;
        let mut ra = kq(vec![a, b], vec![anh(9)]);
        let truoc = ra.clone();
        assert_eq!(muon(&mut ra, &vao), (0, 0));
        assert_eq!((ra.vat_lieu, ra.anh), (truoc.vat_lieu, truoc.anh));
    }

    #[test]
    fn d3_theo_cap_giu_mau_goc_ben_gui_ma_mat_anh_thi_muon() {
        let vao = kq(vec![vl("a", Some(0), 0.5)], vec![anh(1)]);
        let mut ra = kq(vec![vl("a", None, 0.5)], vec![]);
        assert_eq!(muon(&mut ra, &vao), (1, 1));
        assert_eq!(ra.vat_lieu[0].anh_mau, Some(0));
    }

    #[test]
    fn d3_theo_cap_cong_cu_doi_mau_goc_thi_giu_va_khong_tinh_thieu() {
        let vao = kq(vec![vl("a", Some(0), 0.5)], vec![anh(1)]);
        let mut ra = kq(vec![vl("a", None, 0.2)], vec![]);
        assert_eq!(muon(&mut ra, &vao), (0, 0));
        assert_eq!(ra.vat_lieu[0], vl("a", None, 0.2));
    }

    #[test]
    fn d3_theo_cap_ben_gui_khong_anh_thi_khong_muon_khong_tinh_thieu() {
        let vao = kq(vec![vl("a", None, 0.5)], vec![]);
        let mut ra = kq(vec![vl("a", None, 1.0)], vec![]);
        assert_eq!(muon(&mut ra, &vao), (0, 0));
        assert_eq!(ra.vat_lieu[0], vl("a", None, 1.0));
    }

    #[test]
    fn khong_co_gi_de_muon_thi_khong_doi() {
        let vao = kq(vec![vl("z", None, 0.5)], vec![]);
        let mut ra = kq(vec![vl("a", None, 1.0), vl("b", None, 1.0)], vec![anh(3)]);
        let truoc = ra.clone();
        assert_eq!(muon(&mut ra, &vao).0, 0);
        assert_eq!((ra.vat_lieu, ra.anh, ra.nhan_vat), (truoc.vat_lieu, truoc.anh, truoc.nhan_vat));
    }
}
