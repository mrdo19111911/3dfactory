//! VAI-2.2: phân loại mảnh. Hình học: dữ liệu GIẢ (thân trụ). Tên: tên mảnh THẬT của kho (chỉ đọc JSON văn
//! bản) so với bảng tay NHÁP `du_lieu/bang_tay_phan_loai_nhap.json` (chưa người duyệt; chưa có hình học GLB).

use xuong_kieu::kieu::{bam_f32, Vec3};
use xuong_va_cham::gia::{XorShift, SEED};
use xuong_vai::gia::{self, TruGiai};
use xuong_vai::kieu::{BoDo, LoaiManh, LopDo, Manh, NguonPhanLoai};
use xuong_vai::phan_loai_manh::{doc_ghi_de, phan_loai, phan_loai_bo, phan_loai_chi_tiet, phan_loai_trong_bo, ti_le_sat_than};
use xuong_vai::tu_khoa_manh::{bo_loai_tru, tach_tu, theo_ten};

fn dat_ten(mut m: Manh, ten: &str) -> Manh {
    m.ten = ten.into();
    m
}

/// Kính giả: vòng nhỏ r 6 cm trước mặt (y 1.6).
fn kinh_gia() -> Manh {
    let (mut dinh, tam) = gia::ong(0.06, 0.06, 1.59, 1.61, 16, 2);
    dinh.iter_mut().for_each(|p| *p += Vec3::new(0.0, 0.0, 0.12));
    Manh { ten: "manh_3".into(), dinh, tam, ..Default::default() }
}

#[test]
fn hinh_hoc_tren_than_gia() {
    let (t, kc) = (gia::than_tru(), TruGiai::than());
    let ao = dat_ten(gia::ao_tru(), "manh_1");
    let vay = dat_ten(gia::vay_non(), "manh_2");
    let p = |m: &Manh| phan_loai_chi_tiet(m, Some(&kc));
    assert_eq!((p(&ao).loai, p(&ao).nguon), (LoaiManh::Om, NguonPhanLoai::HinhHoc));
    assert_eq!(p(&vay).loai, LoaiManh::Rong);
    assert_eq!((p(&kinh_gia()).loai, p(&kinh_gia()).lop), (LoaiManh::Cung, LopDo::PhuKien));
    println!("sát thân: áo {:.2}, váy {:.2}", ti_le_sat_than(&ao, &kc).0, ti_le_sat_than(&vay, &kc).0);
    assert_eq!(phan_loai(&ao, &t.mac(), &kc), (LoaiManh::Om, LopDo::Ngoai));
    // Không có thân, tên không nói gì → mặc định.
    assert_eq!(phan_loai_chi_tiet(&ao, None).nguon, NguonPhanLoai::MacDinh);
}

#[test]
fn ngau_nhien_hat_giong_on_dinh_va_lap_lai() {
    let kc = TruGiai::than();
    let mut r = XorShift::moi(SEED);
    for _ in 0..20 {
        let mut ao = dat_ten(gia::ao_tru(), "x");
        let s = r.khoang(-0.004, 0.02);
        ao.dinh.iter_mut().for_each(|p| *p += Vec3::new(p.x, 0.0, p.z).normalize() * (s + r.khoang(-0.003, 0.003)));
        let a = phan_loai_chi_tiet(&ao, Some(&kc));
        assert_eq!(a, phan_loai_chi_tiet(&ao, Some(&kc)));
        assert_eq!(a.loai, LoaiManh::Om, "lệch {s}");
        assert_eq!(bam_f32(&[ti_le_sat_than(&ao, &kc).0]), bam_f32(&[ti_le_sat_than(&ao, &kc).0]));
    }
}

#[test]
fn ghi_de_thang_luat() {
    let (t, kc) = (gia::than_tru(), TruGiai::than());
    let mut bo = BoDo { ten: "bo_thu".into(), manh: vec![dat_ten(gia::ao_tru(), "manh_1"), kinh_gia()], ..Default::default() };
    let gd = doc_ghi_de(r#"[{"bo":"bo_thu","manh":"manh_1","loai":"rong"},{"bo":"khac","manh":"manh_3","loai":"om"},
                           {"bo":"bo_thu","manh":"manh_3","lop":"giay"}]"#).unwrap();
    phan_loai_bo(&mut bo, &t.mac(), &kc, &gd);
    assert_eq!((bo.manh[0].loai, bo.manh[0].lop), (LoaiManh::Rong, LopDo::Ngoai));
    assert_eq!((bo.manh[1].loai, bo.manh[1].lop), (LoaiManh::Cung, LopDo::Giay));
    assert!(doc_ghi_de(r#"[{"bo":"a","manh":"b","loai":"mem"}]"#).is_err());
    assert!(doc_ghi_de(r#"[{"manh":"b"}]"#).is_err());
    assert!(doc_ghi_de("{").is_err());
}

#[test]
fn tach_tu_va_loai_tru() {
    assert_eq!(tach_tu("QuanNen|AoNen").iter().filter(|t| *t == "ao").count(), 1);
    assert_eq!(theo_ten("Xanh_Ao_choang_vai.001|Clothes.001").0, Some(LoaiManh::Rong));
    assert_eq!(theo_ten("boots_L_1|earing1"), (Some(LoaiManh::Cung), Some(LopDo::Giay)));
    assert_eq!(theo_ten("Object_8|PC0002_02_Clothes"), (None, None));
    assert!(bo_loai_tru("Huyen.glb") && bo_loai_tru("a/huyen2_x") && !bo_loai_tru("chuyen_x"));
    assert!(bo_loai_tru("JAPANESE_SCHOOL_uniform"));
    assert!(!bo_loai_tru("D:/Downloads/sci-fi-girl.glb") && !bo_loai_tru("topless_sexy_girl_with_heels"), "đã duyệt");
}

#[test]
fn bo_nghia_lop_trong_theo_ten() {
    assert_eq!(theo_ten("Xanh_Vay_trong|Clothes"), (Some(LoaiManh::Rong), Some(LopDo::Trong)));
    assert_eq!(theo_ten("vay_lot"), (Some(LoaiManh::Rong), Some(LopDo::Trong)));
    assert_eq!(theo_ten("Xanh_Vay|Clothes"), (Some(LoaiManh::Rong), Some(LopDo::Ngoai)));
    assert_eq!(theo_ten("UnderShirt"), (Some(LoaiManh::Om), Some(LopDo::Trong)));
    assert_eq!(theo_ten("inner_skirt"), (Some(LoaiManh::Rong), Some(LopDo::Trong)));
    assert_eq!(theo_ten("boots_inner"), (Some(LoaiManh::Cung), Some(LopDo::Giay)), "đồ cứng giữ lớp nhóm");
    assert_eq!(theo_ten("strong_top").1, Some(LopDo::Ngoai), "bổ nghĩa chỉ khớp nguyên từ");
}

/// Mảnh vòng cung (góc a0..a1 quanh trục y) bán kính r, y0..y1 — dây/băng nhỏ.
fn cung(r: f32, a0: f32, a1: f32, y0: f32, y1: f32) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let n = 8u32;
    let dinh: Vec<Vec3> = (0..=n)
        .flat_map(|k| { let a = a0 + (a1 - a0) * k as f32 / n as f32; [Vec3::new(r * a.cos(), y0, r * a.sin()), Vec3::new(r * a.cos(), y1, r * a.sin())] })
        .collect();
    let tam = (0..n).flat_map(|k| [[2 * k, 2 * k + 2, 2 * k + 1], [2 * k + 1, 2 * k + 2, 2 * k + 3]]).collect();
    (dinh, tam)
}

/// Bộ giả 5 mảnh tên trung tính: áo trong (ôm r+5 mm), áo khoác ngoài phủ kín (r+25 mm), giày (cốc dưới đáy thân),
/// băng ôm nhỏ, kính. Nhánh hình học phải ra đúng loại + LỚP, và bất biến khi đổi tên.
fn bo_gia(ten: [&str; 5]) -> Vec<Manh> {
    let (d0, t0) = gia::ong(gia::R_THAN + 0.005, gia::R_THAN + 0.005, 1.05, 1.35, 32, 13);
    let (d1, t1) = gia::ong(gia::R_THAN + 0.025, gia::R_THAN + 0.025, 0.95, 1.45, 32, 21);
    let (mut d2, t2) = gia::ong(0.05, 0.05, 0.85, 0.95, 12, 5);
    d2.iter_mut().for_each(|p| p.x += 0.04);
    let (d3, t3) = cung(gia::R_THAN + 0.003, 0.0, 0.9, 1.5, 1.53);
    let k = kinh_gia();
    let mk = |t: &str, dinh, tam| Manh { ten: t.into(), dinh, tam, ..Default::default() };
    vec![mk(ten[0], d0, t0), mk(ten[1], d1, t1), mk(ten[2], d2, t2), mk(ten[3], d3, t3), mk(ten[4], k.dinh, k.tam)]
}

#[test]
fn hinh_hoc_suy_lop_va_bat_bien_doi_ten() {
    let (t, kc) = (gia::than_tru(), TruGiai::than());
    let mong = [(LoaiManh::Om, LopDo::Trong), (LoaiManh::Om, LopDo::Ngoai), (LoaiManh::Cung, LopDo::Giay),
                (LoaiManh::Om, LopDo::PhuKien), (LoaiManh::Cung, LopDo::PhuKien)];
    let ten = [["m1", "m2", "m3", "m4", "m5"], ["Object_8", "Object_2", "Mesh.001", "x", "PC0002_02"], ["5", "4", "3", "2", "1"]];
    for tn in ten {
        let mut bo = BoDo { ten: "gia".into(), manh: bo_gia(tn), ..Default::default() };
        let ct: Vec<_> = (0..5).map(|i| phan_loai_trong_bo(&bo.manh, i, Some(&t.mac()), Some(&kc))).collect();
        assert!(ct.iter().all(|p| p.nguon == NguonPhanLoai::HinhHoc), "{ct:?}");
        phan_loai_bo(&mut bo, &t.mac(), &kc, &[]);
        let ra: Vec<_> = bo.manh.iter().map(|m| (m.loai, m.lop)).collect();
        assert_eq!(ra, mong, "tên {tn:?}");
    }
    // Ghi đè vẫn thắng luật hình học.
    let mut bo = BoDo { ten: "gia".into(), manh: bo_gia(["a", "b", "c", "d", "e"]), ..Default::default() };
    let gd = doc_ghi_de(r#"[{"bo":"gia","manh":"a","loai":"rong","lop":"ngoai"},{"bo":"gia","manh":"c","lop":"phu_kien"}]"#).unwrap();
    phan_loai_bo(&mut bo, &t.mac(), &kc, &gd);
    assert_eq!((bo.manh[0].loai, bo.manh[0].lop), (LoaiManh::Rong, LopDo::Ngoai));
    assert_eq!((bo.manh[2].loai, bo.manh[2].lop), (LoaiManh::Cung, LopDo::PhuKien));
}

/// Tên mảnh thật vs bảng tay NHÁP. Mục `chua_ro` không tính. Bộ loại trừ không có trong bảng (kiểm lại).
#[test]
fn ten_that_khop_bang_tay_nhap() {
    let goc = env!("CARGO_MANIFEST_DIR");
    let s = std::fs::read_to_string(format!("{goc}/du_lieu/bang_tay_phan_loai_nhap.json")).unwrap();
    let v: serde_json::Value = serde_json::from_str(&s).unwrap();
    let (mut tong, mut loai_dung, mut ca_hai) = (0, 0, 0);
    for d in v["manh"].as_array().unwrap() {
        let (bo, ten, loai, lop) = (d[0].as_str().unwrap(), d[1].as_str().unwrap(), d[2].as_str().unwrap(), d[3].as_str().unwrap());
        assert!(!bo_loai_tru(bo), "bảng có bộ loại trừ");
        if loai == "chua_ro" {
            continue;
        }
        let m = Manh { ten: ten.into(), ..Default::default() };
        let p = phan_loai_chi_tiet(&m, None);
        tong += 1;
        let ok = p.loai == LoaiManh::tu_ten(loai).unwrap();
        loai_dung += ok as u32;
        ca_hai += (ok && p.lop == LopDo::tu_ten(lop).unwrap()) as u32;
        if !ok || p.lop != LopDo::tu_ten(lop).unwrap() {
            println!("lệch: {bo} / {ten}: luật {:?}/{:?} ({:?}), bảng {loai}/{lop}", p.loai, p.lop, p.nguon);
        }
    }
    let n = v["manh"].as_array().unwrap().len();
    println!("bảng NHÁP: {tong}/{n} mảnh có đáp án; loại khớp {loai_dung} ({:.1}%), loại+lớp khớp {ca_hai} ({:.1}%)",
             100.0 * loai_dung as f32 / tong as f32, 100.0 * ca_hai as f32 / tong as f32);
    assert!(loai_dung as f32 >= 0.9 * tong as f32);
    // Đối chiếu tên với kho thật nếu có (chỉ đọc).
    if let Ok(kq) = std::fs::read_to_string(format!("{goc}/../../../quan_ao/_ket_qua.json")) {
        let k: serde_json::Value = serde_json::from_str(&kq).unwrap();
        let mut co = std::collections::BTreeSet::new();
        for b in k["bo"].as_array().unwrap() {
            for m in b["manh"].as_array().unwrap() {
                co.insert((b["bo"].as_str().unwrap().to_string(), m.as_str().unwrap().to_string()));
            }
        }
        for d in v["manh"].as_array().unwrap() {
            let khoa = (d[0].as_str().unwrap().to_string(), d[1].as_str().unwrap().to_string());
            assert!(co.contains(&khoa), "bảng có mảnh không có trong kho: {khoa:?}");
        }
    }
}
