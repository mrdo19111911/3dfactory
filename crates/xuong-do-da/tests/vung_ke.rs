//! Đợt 14 (miền DA): vùng đo lồi/lõm LOẠI đỉnh chuỗi anh em kề cho 2 ô gốc nhẫn (`src/cong/vung_ke.rs`, thuộc tính ô
//! `nen_o::O_VUNG_KE`). Nền N v6 của 2 ô đã cập nhật (`ke_hoach/bao_cao/da_nen_v6d.md`).
//! - `phan_bo_trong_so_ke`: phân bố trọng số kề của đỉnh vùng đo (căn cứ ngưỡng 0,5) + lồi trước/sau; đỉnh lồi nhất cũ là út.
//! - `pha_thu_phong`: phồng thật 3/5 mm theo pháp tuyến ở da gốc nhẫn (nhiều vị trí) vẫn BỊ BẮT (lồi > 2 mm) + tỉ lệ thước cũ/mới;
//!   phồng da út thì ô út bắt.
//! - `o_khac_trung_bit` (nặng): 65 ô khác + 2 ô gốc nhẫn (mọi chỉ số trừ lồi/lõm) trùng từng bit thước cũ, 17 tư thế.
//! - `p_n_truoc_sau` (nặng): P /67, N /67 + toàn cục trước → sau, mặc định và + `GOC_GON`.
//! Chạy: `cargo test -p xuong-do-da --release --test vung_ke -- --include-ignored --nocapture --test-threads=1`.

mod chung_cong;
#[path = "vung_ke_chung/ca.rs"]
mod ca;

use ca::{bit, nam_tay, nv_cong, phap_tuyen, Ca};

use chung_cong::{antonia, ch_cong, lbs, vrm_cua_ten};
use xuong_do_da::cong::vung_ke::{loc_voi, mat_na_ke, trong_so_ke, voi_thuoc_ke_cu};
use xuong_do_da::cong::{cat::cat_nhan_vat, chay_cong_k, chuan_bi_vung, chuan_bi_vung_o, do_mot_o_voi, gan_tu_the};
use xuong_do_da::kieu::{CapCong, ChiSo, KetQuaCong, VungKhop};
use xuong_do_da::nen_o::{la_vung_ke, nen_o_voi, nguong_ke, nguong_o_voi, BoNen, BANG, O_VUNG_KE};
use xuong_do_da::nguong::{kiem, nguong_n};
use xuong_do_da::tu_the_chuan::bo_17;
use xuong_kieu::kieu::*;

/// Lồi/lõm nền v6 CŨ (trước đợt 14 / 14b) của 2 ô gốc nhẫn: `vang/da/nen_o_k6_v6d.rs.txt`.
const NEN_CU: [(&str, f32, f32); 2] = [("leftRingProximal", 3.225662, -4.0736465), ("rightRingProximal", 3.2255983, -4.073652)];

fn do_cu_moi(c: &Ca, vr: &str, v: &VungKhop, q: &[Vec3]) -> (ChiSo, ChiSo) {
    let vd = chuan_bi_vung(&c.nv, v);
    let mut vn = vd.clone();
    if let Some(t) = nguong_ke("nam_tay", vr) {
        loc_voi(&c.nv, &mut vn, t);
    }
    (do_mot_o_voi(&c.nv, &vd, &c.m, &c.tg, q, false), do_mot_o_voi(&c.nv, &vn, &c.m, &c.tg, q, false))
}

#[test]
#[cfg_attr(debug_assertions, ignore = "chạy bằng --release")]
fn phan_bo_trong_so_ke() {
    let c = nam_tay();
    let da = c.nv.da.as_ref().unwrap();
    for (vr, v) in c.o.iter().filter(|(vr, _)| vr.ends_with("RingProximal")) {
        let vd = chuan_bi_vung(&c.nv, v);
        let m = mat_na_ke(&c.nv.khung, v.xuong);
        let (c1, bk) = (c.tg[v.xuong].w_axis.truncate(), vd.ban_kinh_mom);
        let bin = [0.0, 1e-9, 0.2, 0.4, 0.5, 0.7, 0.9, 1.01];
        let mut dem = [(0usize, f32::NEG_INFINITY); 7];
        let (mut dinh_cu, mut dinh_moi) = ((f32::NEG_INFINITY, 0.0f64, 0usize), f32::NEG_INFINITY);
        for &i in &vd.dinh_mom {
            let r0 = c.nv.dinh[i as usize].distance(vd.tam_nghi);
            if r0 >= bk { continue; }
            let (w, d) = (trong_so_ke(da, i as usize, &m), (c.p[i as usize].distance(c1) - r0) * 1e3);
            let b = (0..7).find(|&b| w >= bin[b] && w < bin[b + 1]).unwrap();
            dem[b] = (dem[b].0 + 1, dem[b].1.max(d));
            if d > dinh_cu.0 { dinh_cu = (d, w, i as usize); }
            if w < 0.5 { dinh_moi = dinh_moi.max(d); }
        }
        println!("{vr}: R_mỏm {:.1} mm, {} đỉnh; lồi cũ {:.3} tại đỉnh {} (trọng số kề {:.2}) → lồi mới {dinh_moi:.3}", bk * 1e3, vd.dinh_mom.len(), dinh_cu.0, dinh_cu.2, dinh_cu.1);
        for b in 0..7 {
            println!("  trọng số kề [{:.2}, {:.2}): {} đỉnh, lồi max {:.3} mm", bin[b], bin[b + 1].min(1.0), dem[b].0, dem[b].1);
        }
        assert!(dinh_cu.1 >= 0.9, "đỉnh lồi nhất cũ phải thuộc chuỗi kề (út)");
        // độ nhạy ngưỡng: lồi còn lại nếu bỏ đỉnh có trọng số kề ≥ ngưỡng (0,5 = xương chủ; đỉnh trộn kề < 0,5 giữ)
        let nhay: Vec<String> = [0.3, 0.4, 0.5, 0.6, 0.7, 0.9].iter().map(|&t| {
            let l = vd.dinh_mom.iter().filter(|&&i| c.nv.dinh[i as usize].distance(vd.tam_nghi) < bk && trong_so_ke(da, i as usize, &m) < t)
                .map(|&i| (c.p[i as usize].distance(c1) - c.nv.dinh[i as usize].distance(vd.tam_nghi)) * 1e3).fold(f32::NEG_INFINITY, f32::max);
            format!("{t}: {l:.3}")
        }).collect();
        println!("  lồi còn lại theo ngưỡng — {}", nhay.join(" · "));
        let (a, b) = do_cu_moi(&c, vr, v, &c.p);
        println!("  lồi/lõm cũ {:.3}/{:.3} → mới {:.3}/{:.3}", a.loi_mm, a.lom_mm, b.loi_mm, b.lom_mm);
        assert!(a.loi_mm > 3.0 && b.loi_mm < 2.0 && a.lom_mm.to_bits() == b.lom_mm.to_bits() || b.lom_mm > a.lom_mm);
    }
}

#[test]
#[cfg_attr(debug_assertions, ignore = "chạy bằng --release")]
fn pha_thu_phong() {
    let c = nam_tay();
    let (mut cu_tr, mut moi_tr, mut cu_thay, mut moi_thay, mut tong, mut dd) = (0, 0, 0, 0, 0, 0);
    for (vr, v) in c.o.iter().filter(|(vr, _)| vr.ends_with("RingProximal") || vr.ends_with("LittleProximal")) {
        let ring = vr.ends_with("RingProximal");
        let vd = chuan_bi_vung(&c.nv, v);
        let da = c.nv.da.as_ref().unwrap();
        let c1 = c.tg[v.xuong].w_axis.truncate();
        let ng = nguong_o_voi(BoNen::V6, "nam_tay", vr, CapCong::P);
        let (g_cu, g_moi) = do_cu_moi(&c, vr, v, &c.p);
        let nrm = phap_tuyen(&c.nv, &c.p, c1);
        // đỉnh vùng đo có xương chủ (≥ 0,5) là chính đốt của ô, ở hai bên dải: chọn đều ~12 vị trí
        let ds: Vec<u32> = vd.dinh_mom.iter().copied().filter(|&i| (c.nv.dinh[i as usize].distance(vd.tam_nghi)) < vd.ban_kinh_mom && da.hang(i as usize).0.iter().zip(da.hang(i as usize).1).any(|(&x, &w)| x as usize == v.xuong && w >= 0.5)).collect();
        let buoc = (ds.len() / 12).max(1);
        println!("{vr}: gốc lồi cũ {:.3} / mới {:.3}; {} đỉnh trội đốt, thử {}", g_cu.loi_mm, g_moi.loi_mm, ds.len(), ds.len().div_ceil(buoc));
        assert!(!ds.is_empty());
        for mm in [3.0f32, 5.0] {
            let (mut tr_cu, mut tr_moi, mut th_cu, mut th_moi, mut n, mut do_duoc) = (0, 0, 0, 0, 0, 0);
            for &i in ds.iter().step_by(buoc) {
                let mut q = c.p.clone();
                q[i as usize] += nrm[i as usize] * mm * 1e-3;
                let (a, b) = do_cu_moi(&c, vr, v, &q);
                n += 1;
                let (ta, tb) = (kiem(&a, &ng).iter().any(|x| x == "loi"), kiem(&b, &ng).iter().any(|x| x == "loi"));
                (tr_cu, tr_moi) = (tr_cu + ta as i32, tr_moi + tb as i32);
                // "thấy": cái phồng làm lồi đo tăng (thước cũ che nếu lồi út lớn hơn)
                (th_cu, th_moi) = (th_cu + (a.loi_mm > g_cu.loi_mm + 0.01) as i32, th_moi + (b.loi_mm > g_moi.loi_mm + 0.01) as i32);
                // đo được = chính đỉnh phồng đã vượt ngưỡng theo khoảng tới tâm (phồng tiếp tuyến với bán kính thì thước tâm không thấy)
                let d_sau = (q[i as usize].distance(c1) - c.nv.dinh[i as usize].distance(vd.tam_nghi)) * 1e3;
                if d_sau > 2.01 { do_duoc += 1; }
                if ring && d_sau > 2.01 { assert!(tb, "phồng {mm} mm ở da gốc nhẫn (đỉnh {i}, d {d_sau:.2}) phải BỊ BẮT (lồi {:.3}) thước mới", b.loi_mm); }
                if !ring && d_sau > 2.01 { assert!(ta && tb, "phồng {mm} mm ở da út (đỉnh {i}) phải bị bắt ở ô út (lồi {:.3})", a.loi_mm); }
                if ring { assert_eq!(tb, d_sau > 2.01 || g_moi.loi_mm > 2.0, "thước mới bắt đúng khi và chỉ khi lồi vượt ngưỡng"); }
            }
            println!("  phồng {mm} mm × {n} vị trí: bị BẮT (lồi > ngưỡng P) cũ {tr_cu}/{n} mới {tr_moi}/{n}; lồi đo TĂNG (thấy) cũ {th_cu}/{n} mới {th_moi}/{n}; đỉnh phồng vượt 2 mm theo khoảng tới tâm: {do_duoc}/{n}");
            if ring { (cu_tr, moi_tr, cu_thay, moi_thay, tong, dd) = (cu_tr + tr_cu, moi_tr + tr_moi, cu_thay + th_cu, moi_thay + th_moi, tong + n, dd + do_duoc); }
        }
    }
    println!("DO pha_thu gốc nhẫn: bắt (trượt lồi) cũ {cu_tr}/{tong} mới {moi_tr}/{tong}; thấy cũ {cu_thay}/{tong} mới {moi_thay}/{tong}; đo được {dd}/{tong}");
    assert_eq!(moi_tr, dd, "thước mới bắt mọi phồng mà khoảng tới tâm vượt 2 mm");
}

fn p_cu_moi(nv: &NhanVat, cap: CapCong) -> (KetQuaCong, KetQuaCong) {
    let phu = xuong_phu::chuoi::mac_dinh();
    let moi = chay_cong_k(nv, &lbs, &phu, cap, &ch_cong());
    (voi_thuoc_ke_cu(|| chay_cong_k(nv, &lbs, &phu, cap, &ch_cong())), moi)
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1"]
fn o_khac_trung_bit() {
    let (cu, moi) = p_cu_moi(&xuong_phu::cau_hinh::them_mac_dinh(&antonia()).unwrap(), CapCong::P);
    let (mut khac, mut ring) = (0, 0);
    for (a, b) in cu.o.iter().zip(&moi.o) {
        assert_eq!((&a.tu_the, &a.vung), (&b.tu_the, &b.vung));
        let vr = vrm_cua_ten(&antonia().khung, &a.vung);
        let (ba, bb) = (bit(&a.chi_so), bit(&b.chi_so));
        if la_vung_ke(&a.tu_the, &vr) {
            ring += 1;
            let (x, y) = (&a.chi_so, &b.chi_so);
            println!("GOC_NHAN {} {vr}: lồi {:?} → {:?}, lõm {:?} → {:?}", a.tu_the, x.loi_mm, y.loi_mm, x.lom_mm, y.lom_mm);
            assert_eq!(ba[..4], bb[..4]);
            assert_eq!(ba[6..], bb[6..], "chỉ lồi/lõm được đổi");
        } else {
            khac += 1;
            assert_eq!(ba, bb, "{} {vr}", a.tu_the);
        }
    }
    println!("DO trung_bit_o_khac={khac} o_gốc_nhẫn_chỉ_đổi_lồi_lõm={ring}");
    assert_eq!((khac, ring), (65, 2));
    // đường "đo lại một ô" (chuan_bi_vung_o + do_mot_o_voi) cho CÙNG số với cổng ở 2 ô gốc nhẫn; chuan_bi_vung trần = thước cũ
    let c = nam_tay();
    for (vr, v) in c.o.iter().filter(|(vr, _)| la_vung_ke("nam_tay", vr)) {
        let g = moi.o.iter().find(|o| o.tu_the == "nam_tay" && vrm_cua_ten(&c.nv.khung, &o.vung) == *vr).unwrap();
        let ten = &c.nv.khung.xuong[v.xuong].ten;
        assert_eq!(&g.vung, ten);
        let dl = do_mot_o_voi(&c.nv, &chuan_bi_vung_o(&c.nv, v, "nam_tay"), &c.m, &c.tg, &c.p, false);
        assert_eq!(bit(&dl), bit(&g.chi_so), "{vr}: đường đo lại ≠ cổng");
        let tran = do_mot_o_voi(&c.nv, &chuan_bi_vung(&c.nv, v), &c.m, &c.tg, &c.p, false);
        assert!(tran.loi_mm > 3.0, "chuan_bi_vung trần giữ thước cũ");
    }
    assert_eq!(cu.chung.lech_trai_phai_mm.to_bits(), moi.chung.lech_trai_phai_mm.to_bits());
    assert_eq!(O_VUNG_KE.len(), 2);
}

/// Số ô đạt N của `kq` ở nền CŨ (2 ô gốc nhẫn dùng lồi/lõm nền trước đợt 14) hoặc nền hiện tại.
fn dat_n(kq: &KetQuaCong, nen_cu: bool) -> Vec<bool> {
    kq.o.iter().map(|o| {
        let vr = vrm_cua_ten(&antonia().khung, &o.vung);
        let mut nen = nen_o_voi(BoNen::V6, &o.tu_the, &vr).unwrap();
        if let (true, Some(&(_, l, m))) = (nen_cu, NEN_CU.iter().find(|x| x.0 == vr && o.tu_the == "nam_tay")) { (nen.loi, nen.lom) = (Some(l), Some(m)); }
        kiem(&o.chi_so, &nguong_n(&nen)).is_empty()
    }).collect()
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1"]
fn p_n_truoc_sau() {
    assert_eq!(BANG.len(), 67);
    let nvm = xuong_phu::cau_hinh::them_mac_dinh(&antonia()).unwrap();
    let gon = xuong_phu::ngon::them_vao(&nvm, &xuong_phu::ngon::CauHinhNgon::GOC_GON).unwrap();
    use xuong_phu::{ngon::{CauHinhNgon, CauHinhNgon2}, ngon_cai::{them_vao, CauHinhNgonCai}};
    let cai = them_vao(&nvm, &CauHinhNgonCai { co_so: CauHinhNgon2 { ngon: CauHinhNgon::GOC_GON, ..Default::default() }, ..CauHinhNgonCai::DE_XUAT_CAI }).unwrap();
    for (ten, nv) in [("mặc định", &nvm), ("+ GOC_GON", &gon), ("+ GOC_GON + DE_XUAT_CAI", &cai)] {
        let (pc, pm) = p_cu_moi(nv, CapCong::P);
        let (nc, nm) = p_cu_moi(nv, CapCong::N);
        let (dc, dm) = (dat_n(&nc, true), dat_n(&nm, false));
        let so = |k: &KetQuaCong| k.o.iter().filter(|o| o.truot.is_empty()).count();
        println!("DO {ten}: P {} → {} /67 (toàn cục {:?} → {:?}); N {} → {} /67 (toàn cục {:?} → {:?}; N cổng nền mới ở thước cũ {})", so(&pc), so(&pm),
                 pc.chung.truot, pm.chung.truot, dc.iter().filter(|&&x| x).count(), dm.iter().filter(|&&x| x).count(), nc.chung.truot, nm.chung.truot, so(&nc));
        for (a, b) in pc.o.iter().zip(&pm.o).filter(|(a, b)| a.truot != b.truot) { println!("  P đổi {} {}: {:?} → {:?}", a.tu_the, a.vung, a.truot, b.truot); }
        let mat = |x: &[bool], y: &[bool]| x.iter().zip(y).filter(|(a, b)| **a && !**b).count();
        let (mp, mn) = (pc.o.iter().zip(&pm.o).filter(|(a, b)| a.truot.is_empty() && !b.truot.is_empty()).count(), mat(&dc, &dm));
        for (i, (a, b)) in dc.iter().zip(&dm).enumerate().filter(|(_, (a, b))| **a && !**b) {
            let o = &nm.o[i];
            let nen = nen_o_voi(BoNen::V6, &o.tu_the, &vrm_cua_ten(&antonia().khung, &o.vung)).unwrap();
            println!("  N đạt({a}) → trượt({b}) {} {}: {:?} lồi {:?} (nền {:?}) lõm {:?} (nền {:?})", o.tu_the, o.vung, kiem(&o.chi_so, &nguong_n(&nen)), o.chi_so.loi_mm, nen.loi, o.chi_so.lom_mm, nen.lom);
        }
        // cấu hình ứng viên DE_XUAT_CAI: chỉ in (nền mới siết 3,23 → 1,50 nên ô gốc nhẫn lộ lồi thật 1,9 mm); P vẫn 0
        assert_eq!(mp, 0, "{ten}: P không ô nào đạt → trượt");
        if !ten.contains("CAI") { assert_eq!(mn, 0, "{ten}: N không ô nào đạt → trượt"); }
        assert_eq!(pc.chung.truot, pm.chung.truot, "P: toàn cục không đổi");
        assert_eq!(nc.chung.truot, nm.chung.truot, "N: toàn cục không đổi");
    }
}
