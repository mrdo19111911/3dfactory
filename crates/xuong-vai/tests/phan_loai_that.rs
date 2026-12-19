//! VAI-2.2 trên hình học THẬT: nạp kho qua `nap_kho` (bộ loại cứng không bao giờ xuất hiện), phân loại từng mảnh
//! trên thân A, in bảng (GLB, tên mảnh, loại, lớp, nguồn, số đo hình học). Tỉ lệ 90 % chỉ người kiểm chấm (bảng
//! nhãn mù không nằm trong repo): test này chỉ assert các bất biến (đổi tên → nhánh hình học không đổi; ghi đè
//! tay thắng; mảnh trùng da thân không bao giờ là Rong; Giay chỉ ở vùng chân).
#![allow(dead_code)]
mod chung_vua;
use chung_vua::{glb::DocGlbTho, mac, nap_than_a_bat_buoc, thu_muc_kho};
use xuong_va_cham::kc_luoi::KcLuoi;
use xuong_vai::do_hinh::do_hinh;
use xuong_vai::kieu::{BoDo, GhiDeManh, KhoDo, LoaiManh, LopDo, NguonPhanLoai};
use xuong_vai::nap_kho::KhoThuMuc;
use xuong_vai::phan_loai_manh::{ap_ghi_de, phan_loai_trong_bo};

/// Bộ trong kho nạp không được là ĐỎ (không bỏ qua êm); bỏ qua có chủ ý: env `XUONG_CHO_THIEU_THAN_A=1`.
fn chap_nhan_khong_nap(khong_nap: &[String]) {
    if khong_nap.is_empty() {
        return;
    }
    assert!(std::env::var("XUONG_CHO_THIEU_THAN_A").is_ok_and(|v| v == "1"), "THIẾU DỮ LIỆU: bộ đồ không nạp được: {khong_nap:?} (bỏ qua có chủ ý: XUONG_CHO_THIEU_THAN_A=1)");
    println!("BỎ QUA bộ không nạp được: {khong_nap:?} (XUONG_CHO_THIEU_THAN_A=1)");
}

#[test]
#[ignore = "nặng: kho GLB thật + thân A, chạy tay --release -- --ignored --nocapture"]
fn bang_phan_loai_kho_that() {
    let Some(nv) = nap_than_a_bat_buoc() else { return };
    let (than, kc) = (mac(&nv), KcLuoi::moi(&nv.dinh, &nv.tam));
    let kho = KhoThuMuc::mo(&thu_muc_kho(), Box::new(DocGlbTho)).expect("mở kho");
    let (mut tong, mut hinh, mut loi_rong_da, mut khong_nap) = (0, 0, Vec::new(), Vec::<String>::new());
    for ten in kho.liet_ke() {
        let Ok(bo) = kho.nap(&ten) else { khong_nap.push(ten.clone()); continue };
        let glb = kho.muc.iter().find(|m| m.ten == ten).map(|m| m.file.clone()).unwrap_or_default();
        for (i, m) in bo.manh.iter().enumerate() {
            let p = phan_loai_trong_bo(&bo.manh, i, Some(&than), Some(&kc));
            let Some(d) = do_hinh(m, &than, &kc) else { continue };
            tong += 1;
            hinh += (p.nguon == NguonPhanLoai::HinhHoc) as u32;
            println!(
                "{glb} | {} | {:?}/{:?} {:?} | đỉnh {} chéo {:.2} y {:.2}..{:.2} x {:.2} kc_tv {:+.3} |kc| {:.3} da {:.2} sát {:.2} trong {:.2} p10 {:.3} sd {:.3}",
                m.ten, p.loai, p.lop, p.nguon, d.so_dinh, d.cheo, d.y_thap, d.y_cao, d.x_rong, d.kc_trung_vi, d.kc_tuyet_doi,
                d.ti_le_da, d.ti_le_sat, d.ti_le_trong_than, d.kc_p10, d.kc_lech_chuan
            );
            let hinh_hoc = p.nguon == NguonPhanLoai::HinhHoc;
            if p.loai == LoaiManh::Rong && (d.ti_le_da >= 0.5 || (hinh_hoc && d.ti_le_sat >= 0.8)) {
                loi_rong_da.push(format!("{glb}|{}", m.ten));
            }
            if hinh_hoc && p.lop == LopDo::Giay && d.y_cao > 0.35 {
                loi_rong_da.push(format!("giày quá cao: {glb}|{}", m.ten));
            }
        }
    }
    println!("TỔNG {tong} mảnh, {hinh} do nhánh hình học");
    chap_nhan_khong_nap(&khong_nap);
    assert!(loi_rong_da.is_empty(), "mảnh trùng/ôm da bị gán Rong hoặc giày sai chỗ: {loi_rong_da:?}");
}

#[test]
#[ignore = "nặng: kho GLB thật + thân A, chạy tay --release -- --ignored --nocapture"]
fn bat_bien_doi_ten_va_ghi_de_tren_kho_that() {
    let Some(nv) = nap_than_a_bat_buoc() else { return };
    let (than, kc) = (mac(&nv), KcLuoi::moi(&nv.dinh, &nv.tam));
    let kho = KhoThuMuc::mo(&thu_muc_kho(), Box::new(DocGlbTho)).expect("mở kho");
    let (mut n, mut lech, mut khong_nap) = (0, Vec::new(), Vec::<String>::new());
    for ten in kho.liet_ke() {
        let Ok(mut bo) = kho.nap(&ten) else { khong_nap.push(ten.clone()); continue };
        for m in bo.manh.iter_mut() {
            m.ten = format!("zzz{n}|qqq");
            n += 1;
        }
        // Đổi tên trung tính: kết quả phải bằng kết quả của tên khác trung tính.
        let a: Vec<_> = (0..bo.manh.len()).map(|i| phan_loai_trong_bo(&bo.manh, i, Some(&than), Some(&kc))).collect();
        let mut bo2: BoDo = bo.clone();
        bo2.manh.iter_mut().enumerate().for_each(|(i, m)| m.ten = format!("Object_{i}|material_{i}"));
        let b: Vec<_> = (0..bo2.manh.len()).map(|i| phan_loai_trong_bo(&bo2.manh, i, Some(&than), Some(&kc))).collect();
        if a != b {
            lech.push(ten.clone());
        }
        // Ghi đè thắng: ép Rong/Trong cho mảnh đầu.
        if let Some(m) = bo.manh.first() {
            let gd = [GhiDeManh { bo: bo.ten.clone(), manh: m.ten.clone(), loai: Some(LoaiManh::Cung), lop: Some(LopDo::Giay) }];
            ap_ghi_de(&mut bo, &gd);
            assert_eq!((bo.manh[0].loai, bo.manh[0].lop), (LoaiManh::Cung, LopDo::Giay));
        }
    }
    chap_nhan_khong_nap(&khong_nap);
    assert!(lech.is_empty(), "đổi tên làm đổi kết quả hình học: {lech:?}");
}
