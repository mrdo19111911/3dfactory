//! Khoá kiểm đầu vào trên 3 bộ chuẩn (`#[ignore]`, nhanh: chỉ phân loại + đo, không mô phỏng): in bảng mọi mảnh ôm
//! xa thân (trung vị |kc|, độ dời cứng ước lượng, trung vị sau dời, nhóm). Luật chỉ bắt LỆCH CỨNG (xem
//! `kiem_dau_vao`): `vay_xanh_mu`, `bo_cong_so` không mảnh nào hỏng; `do_chien` đúng 4 mảnh lệch cứng trong tệp
//! (stocking, panties, material_6, bra_metal), 9/13 mảnh hợp lệ.
//! Chạy: `cargo test --release --offline -p xuong-vai --test kiem_dau_vao -- --ignored --nocapture`.

mod chung_that;
mod chung_vua;

use chung_that::kho::KhoThat;
use chung_that::than_bat_buoc;
use chung_vua::mac;
use xuong_vai::kiem_dau_vao::{do_lech, NGUONG_XA_THAN};
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::vua_dang::ti_le_cao;

#[test]
#[ignore = "GLB thật + thân A"]
fn kiem_dau_vao_ba_bo() {
    let t = than_bat_buoc();
    let (than, kho) = (mac(&t.nv), KhoThat::mo());
    for ten in ["vay_xanh_mu", "do_chien", "bo_cong_so"] {
        let (mut bo, cao) = kho.nap(ten).expect("nạp bộ");
        phan_loai_bo(&mut bo, &than, &t.kc, &[]);
        let lech = do_lech(&bo, &t.kc, ti_le_cao(&than, cao));
        for (l, m) in lech.iter().zip(&bo.manh).filter(|(l, _)| l.loai == xuong_vai::kieu::LoaiManh::Om) {
            let (a, b) = (xuong_vai::kiem_dau_vao::phan_vi_tuyet_doi(&m.dinh, ti_le_cao(&than, cao), &t.kc, 0.1), xuong_vai::kiem_dau_vao::phan_vi_tuyet_doi(&m.dinh, ti_le_cao(&than, cao), &t.kc, 0.25));
            println!("P {ten} | {:<40} tv {:.1} p10 {:.1} p25 {:.1} cm", l.ten, l.trung_vi * 100.0, a * 100.0, b * 100.0);
        }
        for l in lech.iter().filter(|l| l.trung_vi > NGUONG_XA_THAN) {
            println!(
                "{ten} | {:<45} {:?} trung vị {:.1} cm, dời cứng {:.1} cm → còn {:.1} cm (p90 {:.1} cm): {}",
                l.ten, l.loai, l.trung_vi * 100.0, l.doi * 100.0, l.sau_doi * 100.0, l.p90_sau_doi * 100.0, l.nhom.ten()
            );
        }
        let mut hong: Vec<&str> = lech.iter().filter(|l| l.hong()).map(|l| l.ten.as_str()).collect();
        hong.sort();
        println!("{ten}: {}/{} mảnh hỏng: {hong:?}", hong.len(), lech.len());
        if ten == "do_chien" {
            // Người kiểm phân: 4 mảnh lệch cứng do tệp. Hằng số KHÔNG chỉnh cho khớp; lệch thì báo số thật.
            let mong = ["bra_metal", "material_6", "panties", "stocking"];
            assert_eq!(hong.len(), 4, "do_chien phải hỏng đúng 4 mảnh lệch cứng: {hong:?}");
            assert!(mong.iter().all(|m| hong.iter().any(|h| h.contains(m))), "sai tập mảnh lệch cứng: {hong:?}");
            assert_eq!(lech.len() - hong.len(), 9, "9/13 mảnh hợp lệ");
        } else {
            assert!(hong.is_empty(), "{ten}: {hong:?}");
        }
    }
}
