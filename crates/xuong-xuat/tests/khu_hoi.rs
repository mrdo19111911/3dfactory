//! XUAT-2.10: khứ hồi. (1) Đọc lại GLB Python golden (`xuong/vang/xuat/<ca>.glb`) bằng `xuong-glb` + `lbs`, so lưới golden
//! `ra.luoi(_cat).ha<i>` ≤ 0,01 mm mọi khung (11 ca); (2) `khu_hoi::khu_hoi` (xuất Rust → đọc lại → so với đầu vào) cho
//! số lệch xương/da/nút gạt/lưới; (3) lỗi.

mod xuat_b_chung;

use xuong_kieu::kieu::Vec3;
use xuong_xuat::kieu::{CachGhiHinh, GoiXuat, LoiXuat};
use xuong_xuat::khu_hoi::{doc_lai, khu_hoi, lech_lon_nhat, luoi_khung, DocLai};
use xuat_b_chung::{byte_glb, chuyen_dong_tu_vang, luoi_vang, nhan_vat_tu_vang, tuy_chon, vang, CA};

#[test]
fn doc_glb_python_khop_luoi_golden_moi_ca() {
    let mut da_chay = 0;
    for ca in CA {
        let v = vang(ca);
        let dl = doc_lai(&byte_glb(ca)).unwrap_or_else(|e| panic!("{ca}: {e}"));
        let so_cd = v.i64("vao.cd.so").unwrap()[0] as usize;
        assert_eq!(dl.hoat_anh.len(), so_cd, "{ca}: số animation");
        let n = dl.nhan_vat.dinh.len();
        let mut lon = 0f32;
        let mut so_khung = 0;
        for i in 0..so_cd {
            let (f, g) = luoi_vang(&v, i);
            assert_eq!(g.len(), f * n, "{ca}: cỡ lưới golden");
            for k in 0..f {
                lon = lon.max(lech_lon_nhat(&luoi_khung(&dl, i, k).unwrap(), &g[k * n..(k + 1) * n]));
                so_khung += 1;
            }
        }
        println!("DO khu_hoi_python_{ca}_mm={:.5} ({so_khung} khung)", lon * 1000.0);
        assert!(lon <= 1e-5, "{ca}: lệch {} mm > 0,01 mm", lon * 1000.0);
        da_chay += 1;
    }
    assert_eq!(da_chay, CA.len());
}

#[test]
fn khu_hoi_rust_so_voi_dau_vao_moi_ca() {
    let mut da_chay = 0;
    for ca in CA {
        let v = vang(ca);
        let nv = nhan_vat_tu_vang(&v);
        let cd = chuyen_dong_tu_vang(&v);
        let goi = GoiXuat { ten: "nhan_vat", nhan_vat: &nv, chuyen_dong: &cd, vat_lieu: &[], anh: &[], vrm: None, bieu_cam: None };
        for cach in [CachGhiHinh::Thua, CachGhiHinh::Dac] {
            let (r, kq) = khu_hoi(&goi, &tuy_chon(&v, cach)).unwrap_or_else(|e| panic!("{ca}: {e}"));
            println!(
                "DO khu_hoi_rust_{ca}.{cach:?}: cau_truc={} nghi={:.2e} da_w={:.2e} hinh={:.2e} luoi_nghi={:.2e} luoi_khung_mm={:.5} khung={} ({} byte)",
                r.cau_truc, r.nghi_m, r.da_w, r.hinh_m, r.luoi_nghi_m, r.luoi_khung_m * 1000.0, r.so_khung, kq.byte.len()
            );
            assert_eq!(r.cau_truc, 0, "{ca}/{cach:?}: lệch cấu trúc");
            assert!(r.nghi_m <= 1e-5, "{ca}: vị trí xương nghỉ lệch {}", r.nghi_m);
            assert!(r.da_w <= 1e-6, "{ca}: trọng số da lệch {}", r.da_w);
            assert!(r.hinh_m <= 1e-7, "{ca}: nút gạt lệch {}", r.hinh_m);
            assert_eq!(r.luoi_nghi_m, 0.0, "{ca}: lưới nghỉ phải trùng bit");
            assert!(r.luoi_khung_m <= 5e-5, "{ca}: lưới khung lệch {} mm", r.luoi_khung_m * 1000.0);
            assert_eq!(r.so_khung as usize, cd.iter().map(|c| c.so_khung).sum::<usize>());
            da_chay += 1;
        }
    }
    assert_eq!(da_chay, 2 * CA.len());
}

#[test]
fn bo_nut_gat_va_loi() {
    let v = vang("ng_g1_k4_s4");
    let nv = nhan_vat_tu_vang(&v);
    let cd = chuyen_dong_tu_vang(&v);
    let goi = GoiXuat { ten: "x", nhan_vat: &nv, chuyen_dong: &cd, vat_lieu: &[], anh: &[], vrm: None, bieu_cam: None };
    // Bo: đầu vào so không có nút gạt → vẫn khớp.
    let (r, _) = khu_hoi(&goi, &tuy_chon(&v, CachGhiHinh::Bo)).unwrap();
    assert_eq!((r.cau_truc, r.hinh_m), (0, 0.0));
    assert!(r.luoi_khung_m <= 5e-5);
    // Lỗi: GLB hỏng, chỉ số ngoài.
    assert!(matches!(doc_lai(b"glTF"), Err(LoiXuat::Glb(_))));
    assert!(matches!(doc_lai(&[]), Err(LoiXuat::Glb(_))));
    let dl = doc_lai(&byte_glb("gia")).unwrap();
    assert!(matches!(luoi_khung(&dl, 5, 0), Err(LoiXuat::DauVaoSai(_))));
    assert!(matches!(luoi_khung(&dl, 0, 999), Err(LoiXuat::DauVaoSai(_))));
    assert!(matches!(luoi_khung(&DocLai::default(), 0, 0), Err(LoiXuat::DauVaoSai(_))));
    assert_eq!(lech_lon_nhat(&[Vec3::ZERO], &[]), f32::INFINITY);
    assert_eq!(lech_lon_nhat(&[Vec3::ZERO], &[Vec3::X]), 1.0);
}
