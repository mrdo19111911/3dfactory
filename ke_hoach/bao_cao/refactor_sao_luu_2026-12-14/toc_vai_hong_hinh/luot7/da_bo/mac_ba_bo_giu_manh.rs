//! Test HỒI QUY của miền Vải (không phải cổng): mặc 3 bộ chuẩn theo ĐÚNG lời gọi app (`xuong-app/src/ghep/vai_that.rs`:
//! thân A nghỉ, `cao` từ `_ket_qua.json`, `KcHop::moi(.., 1e-6)`, `mac_nghi_co_da`). Khẳng định:
//! (1) tỉ lệ đỉnh giữ lại ≥ `GIU_MIN` (đặt theo kết quả thật sau sửa `dat_manh_lech` 2026-12-15: cả 3 bộ giữ 100 %;
//!     trước sửa đồ chiến chỉ 36,1 % vì 4 mảnh áo ngực/khoá/quần lót/quần tất bị loại);
//! (2) không mảnh nào bị loại (`hong` rỗng);
//! (3) mảnh giữ lại KHÔNG mất tam giác: số tam giác ra = số tam giác vào của mảnh đó, số đỉnh không đổi;
//! (4) đỉnh trùng chỗ ở GLB nguồn của mảnh Rong/Cung không bị tách (> 0,1 mm) ở đầu ra (`han_trung`; mảnh Ôm không
//!     hàn từ lượt 7, chỉ in); da đúng số đỉnh.
//! Thời gian bước đặt lại mảnh lệch (`dat_lai_manh_lech`) in ra để theo dõi.
//! Chạy: `bash xuong/_thu/vai/cargo_2khe.sh test --offline -p xuong-vai --release --test mac_ba_bo_giu_manh -- --ignored --nocapture`.

mod chung_that;
mod chung_vua;

use chung_that::kho::KhoThat;
use chung_vua::mac;
use xuong_vai::mac_nghi::mac_nghi_co_da;

/// Mức giữ đỉnh tối thiểu (hồi quy, theo số thật sau sửa = 1,0 cho cả 3 bộ).
const GIU_MIN: f32 = 1.0;

#[test]
#[ignore = "cần model thật: thân Antonia (newcharmorph) + quan_ao/ 3 bộ chuẩn"]
fn mac_ba_bo_giu_du_manh_va_tam_giac() {
    let t = chung_that::than_bat_buoc();
    let than = mac(&t.nv);
    let kho = KhoThat::mo();
    for b in ["vay_xanh_mu", "do_chien", "bo_cong_so"] {
        let (mut bo, cao) = kho.nap(b).expect("nạp bộ");
        bo.ten = b.into();
        let vao = bo.clone();
        let t0 = std::time::Instant::now();
        let (ra, hong) = mac_nghi_co_da(bo, &than, &t.kc, cao);
        let (dv, dr) = (vao.manh.iter().map(|m| m.dinh.len()).sum::<usize>(), ra.manh.iter().map(|m| m.dinh.len()).sum::<usize>());
        let ti = dr as f32 / dv as f32;
        let mut tach_tong = 0usize;
        println!("{b}: mảnh {}/{}, đỉnh {dr}/{dv} ({:.1} %), loại {hong:?}, {:.1} s", ra.manh.len(), vao.manh.len(), ti * 100.0, t0.elapsed().as_secs_f32());
        assert!(ti >= GIU_MIN, "{b}: giữ {:.1} % đỉnh < {:.0} %", ti * 100.0, GIU_MIN * 100.0);
        assert!(hong.is_empty(), "{b}: mảnh bị loại {hong:?}");
        for m in &ra.manh {
            let g = vao.manh.iter().find(|g| g.ten == m.ten).expect("mảnh ra phải có ở vào");
            assert_eq!((m.tam.len(), m.dinh.len()), (g.tam.len(), g.dinh.len()), "{b}/{}: mất tam giác/đỉnh", m.ten);
            assert_eq!(m.tam, g.tam, "{b}/{}: tam giác bị đổi", m.ten);
            if let Some(d) = &m.da {
                assert_eq!(d.con_tro.len(), m.dinh.len() + 1, "{b}/{}: da sai số đỉnh", m.ten);
            }
            // Chỉ in (không khẳng định): cạnh giãn > 2× so với GLB thô đã co theo chiều cao.
            let s = xuong_vai::vua_dang::ti_le_cao(&than, cao);
            let tho: Vec<_> = g.dinh.iter().map(|p| *p * s).collect();
            let nh = xuong_vai::han_trung::nhom_trung(&g.dinh);
            let tach = xuong_vai::han_trung::dem_tach(&m.dinh, &nh);
            println!("   {:<40} [{:?}] cạnh giãn >2x: {}, nhóm đỉnh trùng {}, tách {tach}", m.ten, m.loai, xuong_vai::vua_dang_chon_tt::dem_gian(&m.dinh, &tho, &m.tam), nh.len());
            // Lượt 7: mảnh Ôm không hàn → chỉ khẳng định 0 tách ở mảnh Rong/Cung (đổi phạm vi assert do lượt 5 thêm,
            // không nới ngưỡng cũ); mảnh Ôm chỉ in.
            if m.loai != xuong_vai::kieu::LoaiManh::Om {
                tach_tong += tach;
            }
        }
        println!("{b}: đỉnh trùng bị tách tổng {tach_tong}");
        assert_eq!(tach_tong, 0, "{b}: đỉnh trùng chỗ ở nguồn bị tách (> 0,1 mm)");
    }
    // Đo riêng thời gian đặt lại mảnh lệch trên đồ chiến (bộ duy nhất có mảnh lệch cứng).
    let (mut bo, cao) = kho.nap("do_chien").expect("nạp");
    let san = than.dinh.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
    xuong_vai::can_cung::can_ca_bo(&mut bo, xuong_vai::vua_dang::ti_le_cao(&than, cao), san, &t.kc);
    xuong_vai::phan_loai_manh::phan_loai_bo(&mut bo, &than, &t.kc, &[]);
    let t0 = std::time::Instant::now();
    let c = xuong_vai::dat_manh_lech::dat_lai_manh_lech(&mut bo, than.dinh, &t.kc);
    println!("dat_lai_manh_lech do_chien: {} cụm, {:.0} ms", c.len(), t0.elapsed().as_secs_f64() * 1e3);
}
