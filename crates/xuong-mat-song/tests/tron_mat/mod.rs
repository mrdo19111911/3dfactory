//! Dựng MẶT PHIM toàn phần cho test MAT-7.1 (Antonia, dáng gốc): 8 vùng (`xuong-mat-vung`, mức phim) + nguồn L3
//! (Smile/Frown L/R: xương MAT-4.3, trọng số 4.4, khớp 6.1, hình sửa 6.2 — `nguon_l3`) + hình sửa phối hợp 6.3 sinh
//! trên chính mặt 9 nguồn bằng cách của `phoi_that` (combo có mouthClose giữ các cặp chính combo đã khép).
//! TRÙNG LẶP TẠM: đồng bộ theo `xuong-mat-khop/tests/tron_mat/mod.rs` (đường L3 `NenGo`, 2026-12-12); thêm `tam_da` +
//! `moi` (mốc môi để đo khe) mà bản khop không có, nên chưa dùng `#[path]`.

use crate::{do_mat, dung::CaThat, nap_phoi};
use xuong_kieu::kieu::{KhopDinh, Vec3};
use xuong_mat::bien_do::combo_20_chi_tiet;
use xuong_mat::kieu::{HinhSua, Muc, NutArkit, RaVung, VaoVung, VungMat, XuongMat, KHONG_CHA};
use xuong_mat_hinh::{khung_dinh::khung_dinh, kieu::Ke};
use xuong_mat_khop::gia_luoi::lbs_gia;
use xuong_mat_khop::phoi_do::BoDoPhoi;
use xuong_mat_khop::phoi_kieu::{ThamSoPhoiHop, VaoPhoiHop};
use xuong_mat_khop::sua::TY_LE_BO;
use xuong_mat_khop::{cap_tu_dang, ra_nguon_l3, sinh_phoi_hop, sinh_phoi_hop_giu, sua_tu_khop, MatGhep, NenGo, VungL3, NUT_NGUON_L3};
use xuong_mat_vung::{ham::VungHam, luoi::VungLuoi, ma::VungMa, may::VungMay, mi::VungMi, moi::VungMoi, mui::VungMui, nhan_cau::VungNhanCau};
use xuong_mat_vung::moi::dung_moi;
use xuong_mat_vung::moi_kieu::{HinhMoi, ThamSoMoi};

/// 9 nguồn: 8 vùng + nguồn L3 (cuối).
pub fn vung9() -> [&'static dyn VungMat; 9] {
    [&VungMay, &VungMi, &VungNhanCau, &VungMui, &VungMa, &VungMoi, &VungHam, &VungLuoi, &VungL3]
}

pub struct MatPhim {
    pub ca: CaThat,
    pub nen: Vec<Vec3>,
    pub ra: Vec<RaVung>,
    pub phoi: Vec<HinhSua>,
    /// Lệch lưới nghỉ giữa hai bộ nạp (m) — phải ≈ 0.
    pub lech_nen: f32,
    /// Lệch (m) giữa đường L3 ở mọi núm = 0 (LBS gốc + lớp nền gỡ cài) và lưới đã gỡ — phải ≤ 1e-6.
    pub lech_nghi_l3: f32,
    /// Dáng đường L3 ở w = 1 của 4 núm nguồn (gốc + khớp + sửa 6.2 + lớp nền gỡ cài).
    pub duong: Vec<(NutArkit, Vec<Vec3>)>,
    /// Tam giác da (không mắt/răng/lưỡi).
    pub tam_da: Vec<[u32; 3]>,
    /// Mốc môi của vùng môi (khoé, giữa gờ, khung miệng).
    pub moi: HinhMoi,
}

fn lech(a: &[Vec3], b: &[Vec3]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x.distance(*y)).fold(0.0, f32::max)
}

/// Mặt nạ "lót khuất" + cặp cắt như `phoi_that::chuan_bi` (đỉnh da lún sẵn trong nhãn cầu, trong 1,6 × bán kính).
fn khuat(du: &nap_phoi::DuLieuPhoi, tam: &[[u32; 3]], la_da: &[bool]) -> Vec<bool> {
    let nen = &du.du.nv.dinh;
    let cau = |t: &[[u32; 3]]| {
        let mut v: Vec<u32> = t.iter().flatten().copied().collect();
        v.sort_unstable();
        v.dedup();
        let c = v.iter().map(|&i| nen[i as usize]).sum::<Vec3>() / v.len() as f32;
        (c, v.iter().map(|&i| nen[i as usize].distance(c)).fold(0.0, f32::max))
    };
    let md = [do_mat::MatDo::moi(nen, &du.cau[0]), do_mat::MatDo::moi(nen, &du.cau[1])];
    let cc = [cau(&du.cau[0]), cau(&du.cau[1])];
    let lun: Vec<bool> = (0..nen.len()).map(|i| la_da[i] && (0..2).any(|b| nen[i].distance(cc[b].0) < 1.6 * cc[b].1 && md[b].kc(nen[i]) < 0.0)).collect();
    tam.iter().map(|t| t.iter().all(|&i| lun[i as usize])).collect()
}

/// Hình sửa phối hợp combo 20 trên mặt `m` (cách của `phoi_that`).
fn sinh_phoi(m: &MatGhep, du: &nap_phoi::DuLieuPhoi) -> Vec<HinhSua> {
    let (nen, n) = (m.nen, m.nen.len());
    let tam = du.du.nv.tam[..du.so_da].to_vec();
    let mut la_da = vec![false; n];
    tam.iter().flatten().for_each(|&i| la_da[i as usize] = true);
    let kh = khuat(du, &tam, &la_da);
    let bd = BoDoPhoi::moi(&VaoPhoiHop { nen, tam: &tam, bo_tam: &kh, dong: &la_da });
    let ke = Ke::tu_tam(&tam, n);
    let ts = ThamSoPhoiHop::default();
    combo_20_chi_tiet().iter().filter_map(|c| {
        if c.nut.iter().any(|x| x.0 == NutArkit::MouthClose) {
            let mo: Vec<(NutArkit, f32)> = c.nut.iter().copied().filter(|x| x.0 != NutArkit::MouthClose).collect();
            let (a, b) = (m.dang(&mo, &[]), m.dang(&c.nut, &[]));
            let cap = cap_tu_dang(&a, &b, &la_da, &khung_dinh(&a, &tam, &ke)).expect("cặp khép của combo");
            sinh_phoi_hop_giu(m, &bd, &la_da, &c.nut, &cap, &ts)
        } else {
            sinh_phoi_hop(m, &bd, &la_da, &c.nut, &[], &ts)
        }
    }).collect()
}

pub fn dung_mat() -> Option<MatPhim> {
    let du = nap_phoi::nap()?;
    let ca = CaThat::dung()?;
    let nen = du.du.nv.dinh.clone();
    // Lưới nghỉ của `nap_moi` đã GỠ CÀI môi (2026-12-11); bộ nạp `nap_mat` (golden, crate xuong-mat-xuong) giữ lưới
    // gốc → so sau khi cộng cùng delta gỡ cài.
    let go = &du.du.go.delta;
    let lech_nen = nen.iter().zip(&ca.du.dang[0]).enumerate().map(|(i, (a, b))| a.distance(*b + go.get(i).copied().unwrap_or(Vec3::ZERO))).fold(0.0f32, f32::max);
    assert_eq!(nen.len(), ca.du.dang[0].len(), "hai bộ nạp khác số đỉnh");
    let vao = VaoVung { luoi: &du.du.nv, nen_goc: &nen, l3: &[], nhom: &du.du.nhom, khop: &du.du.khop, muc: Muc::Phim };
    let mut ra: Vec<RaVung> = vung9()[..8].iter().map(|v| v.dung(&vao).unwrap_or_else(|e| panic!("dựng {:?}: {e:?}", v.ten()))).collect();
    // Nguồn L3 (đường `NenGo`): khớp 6.1 (xương răng khoá) + hình sửa 6.2 trên lưới GỐC (so golden), delta gỡ cài
    // là lớp nền cố định cộng SAU. Hình sửa cho bộ trộn (lưới nghỉ đã gỡ, đầu xương trên lưới đã gỡ như BoTron) =
    // dáng đường L3 − LBS trên lưới đã gỡ, để BoTron ở w = 1 ra đúng dáng đường L3.
    let goc = &ca.du.dang[0];
    let ng = NenGo::moi(goc, go).expect("lớp nền gỡ cài");
    let (khung_goc, khung0) = (khung_dinh(goc, &ca.du.tam_da, &ca.ke_da), khung_dinh(&nen, &ca.du.tam_da, &ca.ke_da));
    let (dau_goc, la_da) = (ca.dau(0), ca.la_da());
    let mut dau_go = vec![Vec3::ZERO; ca.so_than];
    dau_go.extend(ca.bo.xuong.iter().map(|x| x.dau.vi_tri(&nen)));
    let lech_nghi_l3 = lech(&ng.dang(&ca.da, &dau_goc, &[], &[], &khung_goc).expect("đường L3 nghỉ"), &nen);
    let (mut khop, mut sua, mut duong) = (Vec::new(), Vec::new(), Vec::new());
    for nut in NUT_NGUON_L3 {
        let k = ca.nut.iter().position(|&x| x == nut).expect("núm có L3");
        let x = &ca.khop[k].xuong;
        let s_goc = sua_tu_khop(nut, goc, &ca.dich[k], &lbs_gia(goc, &ca.da, &dau_goc, x), &khung_goc, &la_da, TY_LE_BO).expect("hình sửa 6.2");
        let dang = ng.dang(&ca.da, &dau_goc, x, &[s_goc], &khung_goc).expect("đường L3");
        let dich_go = ng.dich_tren_go(nut.ten(), &dang).expect("đích trên lưới đã gỡ");
        sua.push(sua_tu_khop(nut, &nen, &dich_go, &lbs_gia(&nen, &ca.da, &dau_go, x), &khung0, &la_da, TY_LE_BO).expect("hình sửa trộn"));
        khop.push((nut, x.as_slice()));
        duong.push((nut, dang));
    }
    let mut xuong: Vec<XuongMat> = (0..ca.so_than)
        .map(|i| XuongMat { ten: format!("than.{i}"), cha: KHONG_CHA, dau: KhopDinh::co_dinh(Vec3::ZERO), duoi: KhopDinh::co_dinh(Vec3::Y) })
        .collect();
    xuong.extend(ca.bo.xuong.iter().cloned());
    ra.push(ra_nguon_l3(xuong, ca.da.clone(), &khop, &sua, &khung0).expect("nguồn L3"));
    let vung = vung9();
    let phoi = sinh_phoi(&MatGhep { vung: &vung, ra: &ra, nen: &nen }, &du);
    let (_, moi) = dung_moi(&vao, &ThamSoMoi::default()).expect("mốc môi");
    let tam_da = du.du.nv.tam[..du.so_da].to_vec();
    Some(MatPhim { ca, nen, ra, phoi, lech_nen, lech_nghi_l3, duong, tam_da, moi })
}
