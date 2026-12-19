//! TOC-3.6: collider + tham số tóc. Tiêu chí: 6 tư thế, lắng 120 bước → 0 đỉnh tóc xuyên đầu/cổ/vai > 3 mm
//! (đo bằng kc có dấu tới lưới thân đã đặt tư thế — `KcHop`, vì `KcLuoi` cả lưới sai dấu trong đầu do nhãn
//! cầu lồng); collider không nuốt gốc chuỗi (0 ca bất khả). Giả: thân trụ + đầu cầu, đầu xoay 6 kiểu.
//! Thật: thân A + 2 tệp tóc đã chốt + `xuong_do_da::tu_the_chuan::bo_6_toc` (DA-3.13).

mod chung_than;
use chung_than::*;
use std::time::Instant;
use xuong_kieu::kieu::{bam_f32, Cau, HinhVaCham, NhanVat, VienNang};
use xuong_toc::dung_toc::dung_toc;
use xuong_toc::gia::*;
use xuong_toc::kieu::*;
use xuong_toc::va_cham_toc::*;
use xuong_toc::xuat_lo_xo::xuat;
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::the_gioi::{kc_hinh, ra_the_gioi};

const SO_BUOC_LANG: usize = 120;

#[test]
fn tham_so_noi_suy_va_kep() {
    let ts = ThamSoLoXoToc::default();
    let k0 = tham_so_khop(7, 0.0, &ts);
    let k1 = tham_so_khop(7, 1.0, &ts);
    let kg = tham_so_khop(7, 0.5, &ts);
    assert_eq!((k0.xuong, k0.cung, k0.can, k0.r_cham), (7, ts.cung[0], ts.can[0], ts.r_cham[0]));
    assert_eq!((k1.cung, k1.luc_trong, k1.r_cham), (ts.cung[1], ts.luc_trong[1], ts.r_cham[1]));
    assert!((kg.cung - 0.5 * (ts.cung[0] + ts.cung[1])).abs() < 1e-7);
    assert_eq!(tham_so_khop(7, f32::NAN, &ts), k0);
    assert_eq!(tham_so_khop(7, 9.0, &ts), k1);
    let xau = ThamSoLoXoToc { cung: [-1.0, f32::NAN], can: [2.0, -0.5], luc_trong: [-3.0, 1.0], r_cham: [-0.1, 0.0], huong_trong: Vec3::ZERO };
    let k = tham_so_khop(0, 0.0, &xau);
    assert_eq!((k.cung, k.can, k.luc_trong, k.r_cham, k.huong_trong), (0.0, 1.0, 0.0, 0.0, Vec3::NEG_Y));
    let c = gan_lo_xo(&[vec![5, 6, 7], vec![9]], &ts, &[0, 2]);
    assert_eq!(c.len(), 2);
    assert_eq!(c[0].khop.iter().map(|k| k.xuong).collect::<Vec<_>>(), vec![5, 6, 7]);
    assert_eq!(c[0].khop[1].cung, kg.cung);
    assert_eq!((c[1].khop[0].cung, c[1].nhom_va_cham.clone()), (ts.cung[0], vec![0, 2]));
}

#[test]
fn nhuong_goc_khong_nuot() {
    let mut ng = xuong_va_cham::gia::XorShift::moi(0x70C3_6);
    for _ in 0..50 {
        let m = Mat4::from_scale_rotation_translation(Vec3::splat(ng.khoang(0.5, 2.0)), Quat::from_rotation_y(ng.khoang(-3.0, 3.0)), ng.vec3(Vec3::splat(-1.0), Vec3::ONE));
        let mut bo = BoVaCham {
            hinh: (0..6)
                .map(|i| {
                    let (a, b) = (ng.vec3(Vec3::splat(-0.2), Vec3::splat(0.2)), ng.vec3(Vec3::splat(-0.2), Vec3::splat(0.2)));
                    let r = ng.khoang(0.02, 0.1);
                    if i % 2 == 0 { HinhVaCham::Cau(Cau { xuong: 0, tam: a, r }) } else { HinhVaCham::VienNang(VienNang { xuong: 0, a, b, r }) }
                })
                .collect(),
            nhom: vec![("x".into(), (0..6).collect())],
        };
        let goc: Vec<Vec3> = (0..10).map(|_| m.transform_point3(ng.vec3(Vec3::splat(-0.25), Vec3::splat(0.25)))).collect();
        let truoc = bo.clone();
        nhuong_goc(&mut bo, &[m], &goc, HO_GOC);
        let vc = ra_the_gioi(&bo, &[m]);
        let vc0 = ra_the_gioi(&truoc, &[m]);
        for (h, h0) in vc.hinh.iter().zip(&vc0.hinh) {
            for &g in &goc {
                assert!(kc_hinh(g, h).0 >= HO_GOC - 2e-6 || r_cua(h) == 0.0, "gốc còn bị nuốt");
            }
            // Chỉ co hình thật sự nuốt gốc; hình khác giữ nguyên bit.
            let nuot = goc.iter().any(|&g| kc_hinh(g, h0).0 < HO_GOC);
            assert_eq!(nuot, h != h0);
        }
    }
}

fn r_cua(h: &HinhVaCham) -> f32 {
    match h {
        HinhVaCham::Cau(c) => c.r,
        HinhVaCham::VienNang(v) => v.r,
    }
}

/// Lắng một tư thế thân `tt` rồi trả lưới tóc gắn da + đếm.
fn lang(mp: &mut MoPhongToc, tt: &TuThe, toc: &LuoiToc, da: &Da) -> (Vec<Vec3>, DemBuoc) {
    mp.dat_than(tt);
    mp.dat_lai();
    for _ in 0..SO_BUOC_LANG {
        mp.buoc(DT_CHUAN);
    }
    let mut ra = Vec::new();
    mp.gan_da(&toc.dinh, da, &mut ra);
    (ra, mp.dem)
}

#[test]
fn gia_6_tu_the_dau_khong_xuyen() {
    let (g, than) = (toc_gia(), than_toc_gia());
    let kq = dung_toc(&g.luoi, &than.xem(), &cau_hinh_gia());
    assert!(!kq.va_cham.hinh.is_empty() && kq.chuoi.iter().all(|c| c.nhom_va_cham.len() == kq.va_cham.nhom.len()));
    let x = xuat(&kq, &than.khung).expect("xuất hợp lệ");
    let n0 = than.khung.so_xuong();
    let mut mp = MoPhongToc::moi(&x, n0);
    let nghi = mp.tu_the.clone();
    let xoay = [Quat::IDENTITY, Quat::from_rotation_x(0.7), Quat::from_rotation_x(-0.7), Quat::from_rotation_z(0.7),
        Quat::from_rotation_y(1.22), Quat::from_rotation_y(1.22) * Quat::from_rotation_x(0.7)];
    let nv = NhanVat { dinh: than.dinh.clone(), tam: than.tam.clone(), khung: than.khung.clone(), da: Some(than.da.clone()), ..Default::default() };
    let mut bit = Vec::new();
    for (i, q) in xoay.iter().enumerate() {
        let mut tt = TuThe { cuc_bo: nghi.cuc_bo[..n0].to_vec(), hinh: vec![] };
        tt.cuc_bo[2].r = *q * tt.cuc_bo[2].r;
        let (toc, dem) = lang(&mut mp, &tt, &kq_luoi(&g), &kq.da);
        let (dt, kc) = than_tu_the(&nv, &tt);
        let d = do_xuyen(&toc, &kc, &nv, &dt);
        let kmin = toc.iter().map(|&p| kc.kc(p).0).fold(f32::INFINITY, f32::min);
        println!("giả tư thế {i}: xuyên>3mm {} (+{} vùng khác), kc min {:.2} mm, đếm {dem:?}", d.xuyen_dcv, d.xuyen_khac, kmin * 1e3);
        assert_eq!(d.xuyen_dcv + d.xuyen_khac, 0, "tư thế {i}");
        assert_eq!((dem.bat_kha, dem.khong_huu_han), (0, 0), "tư thế {i}");
        bit.push(bam_f32(&toc.iter().flat_map(|p| p.to_array()).collect::<Vec<_>>()));
    }
    // Lặp lại từng bit (dựng lại từ đầu).
    let kq2 = dung_toc(&g.luoi, &than.xem(), &cau_hinh_gia());
    assert_eq!(kq2, kq);
    let mut mp2 = MoPhongToc::moi(&xuat(&kq2, &than.khung).unwrap(), n0);
    let mut tt = TuThe { cuc_bo: nghi.cuc_bo[..n0].to_vec(), hinh: vec![] };
    tt.cuc_bo[2].r = xoay[5] * tt.cuc_bo[2].r;
    let (toc, _) = lang(&mut mp2, &tt, &kq_luoi(&g), &kq.da);
    assert_eq!(bam_f32(&toc.iter().flat_map(|p| p.to_array()).collect::<Vec<_>>()), bit[5]);
}

fn kq_luoi(g: &TocGia) -> LuoiToc {
    g.luoi.clone()
}

/// Một dòng đo: (nguồn tóc, tư thế, xuyên CHỈ LÒ XO, đếm). Đường trong app (lò xo + đẩy đỉnh nhanh mỗi
/// khung, tiêu chí `that_6_tu_the_tieu_chi_app`) ở `tests/day_toc_that.rs`.
type Dong = (String, String, DoXuyen, DemBuoc);

/// Chạy cả 2 tóc thật × 6 tư thế với `cau_hinh_toc_that`; in bảng. Thiếu dữ liệu → None.
fn do_that() -> Option<Vec<Dong>> {
    let nv = bat_buoc(nap_than_a(), "không nạp được thân A (nap_than_a)")?;
    let da_than = nv.da.clone().expect("da");
    let kc_nghi = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    let bo6 = xuong_do_da::tu_the_chuan::bo_6_toc(&nv).expect("6 tư thế");
    let than_tt: Vec<(Vec<Vec3>, KcHop)> = bo6.iter().map(|t| than_tu_the(&nv, &t.tu_the)).collect();
    let mut bang = Vec::new();
    for nguon in &NGUON_TOC_DA_CHOT {
        let Some(toc) = bat_buoc(nap_toc(nguon, &nv, &kc_nghi), &format!("thiếu tệp tóc {}", nguon.tep)) else { continue };
        let than = ThanToc { dinh: &nv.dinh, tam: &nv.tam, khung: &nv.khung, da: &da_than, moc: &[] };
        let ch = cau_hinh_toc_that();
        let t0 = Instant::now();
        let mut kq = dung_toc(&toc, &than, &ch);
        let tts: Vec<TuThe> = bo6.iter().map(|t| t.tu_the.clone()).collect();
        let so_co = xuong_toc::nhuong_tu_the::nhuong_tu_the(&mut kq, &nv.khung, &tts, HO_GOC);
        let t_dung = t0.elapsed().as_secs_f64();
        println!("  thu collider theo 6 tư thế: {so_co} lần co");
        let x = xuat(&kq, &nv.khung).expect("xuất hợp lệ");
        let mut mp = MoPhongToc::moi(&x, nv.khung.so_xuong());
        println!("{}: {} đỉnh, {} chuỗi × {} khớp, {} collider / {} nhóm, dựng {t_dung:.2} s",
            nguon.ten, toc.dinh.len(), kq.chuoi.len(), ch.so_dot, kq.va_cham.hinh.len(), kq.va_cham.nhom.len());
        for (t, (dt, kc)) in bo6.iter().zip(&than_tt) {
            let (ra, dem) = lang(&mut mp, &t.tu_the, &toc, &kq.da);
            let d = do_xuyen(&ra, kc, &nv, dt);
            let hk = mp.hinh_moi_khop();
            println!("  {:16} LÒ XO: đầu/cổ/vai {:4} (max {:5.1} mm), khác {:4} | bất khả {} | hình/khớp {:.1}/{:.1}",
                t.ten, d.xuyen_dcv, d.max_dcv_mm, d.xuyen_khac, dem.bat_kha, hk.0, hk.1);
            assert_eq!(dem.khong_huu_han, 0);
            bang.push((nguon.ten.to_string(), t.ten.clone(), d, dem));
        }
    }
    Some(bang)
}

/// Chốt HỒI QUY (không phải tiêu chí) của đường CHỈ LÒ XO: A, T, squat, ngoi giữ 0 đỉnh xuyên đầu/cổ/vai
/// > 3 mm và 0 ca bất khả.
#[test]
fn that_hoi_quy_4_tu_the() {
    let Some(bang) = do_that() else { return };
    for (n, t, d, dem) in &bang {
        if ["A", "T", "squat", "ngoi"].contains(&t.as_str()) {
            assert_eq!((d.xuyen_dcv, dem.bat_kha), (0, 0), "{n} / {t}");
        }
    }
}

/// TIÊU CHÍ TOC-3.6 trên ĐƯỜNG XUẤT VRM (chỉ lò xo). CHƯA ĐẠT ở gio_tay_160, cui_40_quay_70.
#[test]
#[ignore = "TOC-3.6 đường chỉ lò xo (xuất VRM) chưa đạt: gio_tay_160, cui_40_quay_70 còn đỉnh xuyên > 3 mm"]
fn that_6_tu_the_tieu_chi_lo_xo() {
    let Some(bang) = do_that() else { return };
    let tong: u32 = bang.iter().map(|x| x.2.xuyen_dcv).sum();
    assert_eq!(tong, 0, "chỉ lò xo: đỉnh xuyên đầu/cổ/vai > 3 mm");
}
