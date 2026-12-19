//! TOC-3.1: nạp + căn tóc. Gia: xoay + dời + tỉ lệ biết trước → phục hồi lệch < 1 mm (theo mốc), căn theo
//! hộp đầu phục hồi tóc giả bị đổi đơn vị/dời. Tóc THẬT (đúng 2 tệp đã chốt, zHairezt CC-BY-4.0, chỉ đọc):
//! sau căn + đẩy, kc có dấu tới da đầu ≥ 0 ở ≥ 99,5 % đỉnh, min ≥ −2 mm; đường ống 3.2–3.5 chạy được.

mod chung_toc;
use chung_toc::*;
use std::path::PathBuf;
use std::time::Instant;
use xuong_kieu::kieu::{LoaiBe, NhomLuoi};
use xuong_toc::gia::*;
use xuong_toc::kieu::*;
use xuong_toc::can_dau::ThamSoCan;
use xuong_toc::nguon_toc::*;
use xuong_va_cham::gia::{luoi_cau_gia, XorShift};
use xuong_va_cham::kieu::KcLuoi;

fn ngau_nhien_tuong_tu(ng: &mut XorShift) -> Mat4 {
    let truc = ng.vec3(Vec3::splat(-1.0), Vec3::splat(1.0)).normalize_or(Vec3::Y);
    let q = Quat::from_axis_angle(truc, ng.khoang(-3.0, 3.0));
    let s = ng.khoang(0.3, 30.0);
    Mat4::from_scale_rotation_translation(Vec3::splat(s), q, ng.vec3(Vec3::splat(-5.0), Vec3::splat(5.0)))
}

#[test]
fn phuc_hoi_theo_moc_duoi_1mm() {
    let (g, than) = (toc_gia(), than_toc_gia());
    let mut ng = XorShift::moi(0x70C3_1);
    for lan in 0..20 {
        let m = ngau_nhien_tuong_tu(&mut ng);
        let lech = ap_ma_tran(&g.luoi, m);
        let moc_nguon: Vec<(String, Vec3)> = than.moc.iter().map(|(t, p)| (t.clone(), m.transform_point3(*p))).collect();
        let (can, _) = can_theo_moc(&lech, &moc_nguon, &than.moc);
        let sai = can.dinh.iter().zip(&g.luoi.dinh).map(|(a, b)| a.distance(*b)).fold(0.0f32, f32::max);
        assert!(sai < 1e-3, "lần {lan}: lệch {sai} m");
        assert_eq!(can.tam, g.luoi.tam);
    }
    // Ít mốc: 1–2 cặp → chỉ dời; 0 cặp → đơn vị; thẳng hàng → chỉ dời.
    let a = [Vec3::X, Vec3::Y];
    let m = bien_doi_tuong_tu(&a, &[Vec3::X + Vec3::Z, Vec3::Y + Vec3::Z]);
    assert!(m.abs_diff_eq(Mat4::from_translation(Vec3::Z), 1e-6));
    assert_eq!(bien_doi_tuong_tu(&[], &[]), Mat4::IDENTITY);
    let th = [Vec3::ZERO, Vec3::X, Vec3::X * 2.0];
    let m = bien_doi_tuong_tu(&th, &th.map(|p| p * 3.0 + Vec3::Y));
    assert!(m.abs_diff_eq(Mat4::from_translation(Vec3::new(2.0, 1.0, 0.0)), 1e-6));
}

#[test]
fn can_theo_hop_dau_phuc_hoi_toc_gia() {
    // Tóc giả DÀY (200 dải phủ bán cầu trên) — như mũ tóc thật; 30 dải thưa không đủ phủ da đầu.
    let g = toc_gia_voi(200, 5);
    let hop = (TAM_DAU - Vec3::splat(R_DAU), TAM_DAU + Vec3::splat(R_DAU));
    let mut ng = XorShift::moi(0x70C3_2);
    for lan in 0..10 {
        // Đổi đơn vị (×0,01 … ×100) + dời: không xoay (tệp glTF đều y lên, mặt +z).
        let s = [0.01f32, 0.37, 1.0, 2.5, 100.0][lan % 5] * ng.khoang(0.9, 1.1);
        let m = Mat4::from_scale_rotation_translation(Vec3::splat(s), Quat::IDENTITY, ng.vec3(Vec3::splat(-3.0), Vec3::splat(3.0)));
        let (can, _) = can_theo_hop_dau(&ap_ma_tran(&g.luoi, m), hop);
        let sai = can.dinh.iter().zip(&g.luoi.dinh).map(|(a, b)| a.distance(*b)).fold(0.0f32, f32::max);
        println!("lần {lan}: tỉ lệ {s:.3}, lệch max sau căn {:.3} mm", sai * 1e3);
        assert!(sai < 3e-3, "lần {lan}: lệch {sai} m");
    }
}

#[test]
fn tach_nhom_toc_va_nguon_da_chot() {
    let mut nv = NhanVat::default();
    nv.dinh = (0..6).map(|i| Vec3::splat(i as f32)).collect();
    nv.tam = vec![[0, 1, 2], [5, 3, 1], [3, 4, 5]];
    nv.nhom = vec![
        NhomLuoi { tam: 0..1, vat_lieu: 0, loai: LoaiBe::Da },
        NhomLuoi { tam: 1..3, vat_lieu: 7, loai: LoaiBe::Toc },
    ];
    let t = tu_nhan_vat(&nv);
    assert_eq!(t.dinh, vec![Vec3::splat(5.0), Vec3::splat(3.0), Vec3::splat(1.0), Vec3::splat(4.0)]);
    assert_eq!(t.tam, vec![[0, 1, 2], [1, 3, 0]]);
    assert_eq!(t.vat_lieu, vec![7, 7]);
    assert_eq!(tu_nhom(&nv, |_| true).tam.len(), 3);
    nv.nhom.clear();
    assert!(tu_nhan_vat(&nv).dinh.is_empty());
    assert!(nguon_da_chot(r"D:\x\models\voluminous_long_ponytail_with_bones.glb").is_some());
    assert!(nguon_da_chot("models/White_Hair_Arraged_To_One_Side_With_Bones.GLB").is_some());
    assert!(nguon_da_chot("models/voluminous_long_ponytail_with_bones (1).glb").is_none());
    assert!(nguon_da_chot("nhan_vat_A/batch4/A18.glb").is_none());
    assert!(NGUON_TOC_DA_CHOT.iter().all(|n| n.ghi_cong().contains("zHairezt") && n.ghi_cong().contains("CC-BY-4.0")));
}

fn goc_du_an() -> PathBuf {
    PathBuf::from(std::env::var("SP4_GOC").unwrap_or_else(|_| r"D:\single-person-v4".into()))
}

#[test]
fn toc_that_hai_tep_da_chot() {
    let (dc, tc) = luoi_cau_gia(R_DAU, TAM_DAU);
    let da_dau = KcLuoi::moi(&dc, &tc);
    let hop = (TAM_DAU - Vec3::splat(R_DAU), TAM_DAU + Vec3::splat(R_DAU));
    for nguon in &NGUON_TOC_DA_CHOT {
        let duong = goc_du_an().join(nguon.tep);
        if !duong.exists() {
            println!("BỎ QUA (không có tệp): {}", duong.display());
            continue;
        }
        assert!(nguon_da_chot(&duong.to_string_lossy()).is_some());
        let t0 = Instant::now();
        let nv = xuong_glb::kieu::doc_tep(&duong).expect("đọc GLB").nhan_vat;
        let t_doc = t0.elapsed().as_secs_f64();
        let t1 = Instant::now();
        let (toc, m, _, d) = can_vao_than(&tu_nhom(&nv, |_| true), hop, &da_dau, 1e-3, &ThamSoCan::default());
        let t_can = t1.elapsed().as_secs_f64();
        let kc: Vec<f32> = toc.dinh.iter().map(|&p| da_dau.kc(p).0).collect();
        let n = kc.len();
        println!("{}: {n} đỉnh, tỉ lệ {:.4}; trước đẩy ≥0 {:.2} % (min {:.1} mm); đẩy {} đỉnh, dời>10mm {:.2} %, max {:.1} mm; sau ≥0 {:.3} %, min {:.2} mm; đọc {t_doc:.3} s, căn {t_can:.3} s",
            nguon.ten, m.x_axis.length(), d.ngoai_truoc * 100.0, d.min_truoc * 1e3, d.so_day, d.doi_tren_10mm * 100.0, d.doi_max * 1e3, d.ngoai_sau * 100.0, d.min_sau * 1e3);
        assert!(d.ngoai_sau >= 0.995 && d.min_sau >= -2e-3, "{}: chưa đạt", nguon.ten);
        // Đường ống TOC-3.2–3.5 trên tóc thật, 4 đốt: cụm theo thành phần (0) và gộp về 48 cụm.
        for so_cum in [0u32, 48] {
            let t2 = Instant::now();
            let k = chay(&toc, &kc, so_cum, 4, 1);
            let t_dung = t2.elapsed().as_secs_f64();
            let mut xs = than_toc_gia().khung.xuong;
            xs.extend(k.xuong.iter().cloned());
            let khung = BoKhung::moi(xs, vec![]).expect("khung gộp");
            k.da.kiem(n, khung.so_xuong()).expect("da hợp lệ");
            let dai_0 = k.xuong.iter().filter(|x| !(x.dai > xuong_toc::dung_chuoi::DAI_MIN)).count();
            println!("  đường ống so_cum {so_cum}: {} chuỗi, {} xương, loại {} cụm suy biến, {dai_0} đốt dài 0, {t_dung:.3} s", k.chuoi.len(), k.xuong.len(), k.bo_cum);
            assert_eq!(dai_0, 0, "{}: so_cum {so_cum}: đốt dài 0", nguon.ten);
        }
        println!("  ghi công: {}", nguon.ghi_cong());
    }
}
