//! MAT-3.2 trên dữ liệu thật Antonia: 93 nhóm mặt (`vang/nguon/mat_nhom`), lưới `vang/loi/antonia_fk`,
//! vật liệu thật `vang/mat/vat_lieu_mat` (để biết khối lưỡi). Số kỳ vọng chỉ nằm ở đây (không ở src/).

mod chung;

use std::collections::BTreeSet;
use xuong_kieu::kieu::LoaiBe;
use xuong_mat_tach::kieu::CauHinhLoc;
use xuong_mat_tach::loc::loc_nhom;

#[test]
fn loc_93_nhom_that() {
    let Some(d) = chung::nap() else { return };
    let Some((_, _, loai)) = chung::nap_vat_lieu(&d) else { return };
    let ch = CauHinhLoc::default();
    let t0 = std::time::Instant::now();
    let (ra, bc) = loc_nhom(&d.nv.dinh, &d.nv.tam, &d.nhom, &ch).unwrap();
    let ms = t0.elapsed().as_secs_f64() * 1e3;
    assert_eq!(bc.len(), 93);
    println!("| nhóm | đỉnh | tp lưới | chính lưới | chính sau gộp | bỏ đỉnh | cạnh tb mm |");
    for b in bc.iter().filter(|b| b.so_thanh_phan > 1) {
        println!("| {} | {} | {} | {:.4} | {:.4} | {} | {:.2} |", b.ten, b.so_dinh, b.so_thanh_phan, b.ty_le_chinh_luoi, b.ty_le_chinh, b.so_dinh_bo, b.canh_tb * 1e3);
    }
    let tong_bo: usize = bc.iter().map(|b| b.so_dinh_bo).sum();
    println!("DO loc_tong_dinh_bo={tong_bo} dinh");
    println!("DO loc_ms={ms:.1} ms");
    println!("tổng bỏ {tong_bo} đỉnh / {} nhóm có bỏ; {ms:.1} ms", bc.iter().filter(|b| b.so_dinh_bo > 0).count());

    // (1) DEF-tongue: đỉnh bỏ đều nằm NGOÀI khối lưỡi (vật liệu Luoi), khối giữ chứa mọi đỉnh lưỡi của nhóm.
    let khoi_luoi: BTreeSet<u32> = (0..loai.len()).filter(|&t| loai[t] == LoaiBe::Luoi).flat_map(|t| d.nv.tam[t]).collect();
    let khoi_loi: BTreeSet<u32> = (0..loai.len()).filter(|&t| loai[t] == LoaiBe::Loi).flat_map(|t| d.nv.tam[t]).collect();
    let g = bc.iter().position(|b| b.ten == "DEF-tongue").unwrap();
    let lw = &bc[g];
    assert_eq!(lw.so_dinh_bo, 52, "DEF-tongue: 50 đỉnh lợi trên + 2 đỉnh da");
    assert!(lw.dinh_bo.iter().all(|i| !khoi_luoi.contains(i)), "không bỏ đỉnh nào của khối lưỡi");
    let tren_loi = lw.dinh_bo.iter().filter(|i| khoi_loi.contains(i)).count();
    let y_luoi = khoi_luoi.iter().map(|&i| d.nv.dinh[i as usize].y).sum::<f32>() / khoi_luoi.len() as f32;
    let y_bo = lw.dinh_bo.iter().map(|&i| d.nv.dinh[i as usize].y).sum::<f32>() / lw.so_dinh_bo as f32;
    println!("DEF-tongue: bỏ {} ({} trên lợi), y tb bỏ {:.4} vs lưỡi {:.4}; trọng số bỏ {:.4}", lw.so_dinh_bo, tren_loi, y_bo, y_luoi, 1.0 - lw.ty_le_chinh);
    assert_eq!(tren_loi, 50);
    assert!(y_bo > y_luoi + 0.005, "đỉnh bỏ nằm cao hơn lưỡi (lợi trên)");
    let (gd, _) = ra.nhom("DEF-tongue").unwrap();
    let giu_luoi = d.nhom.nhom("DEF-tongue").unwrap().0.iter().filter(|i| khoi_luoi.contains(i)).count();
    assert_eq!(gd.iter().filter(|i| khoi_luoi.contains(i)).count(), giu_luoi);

    // (2) Mọi nhóm: khối chính sau lọc ≥ 95 % (lọc lại không bỏ thêm); không nhóm nào khác mất > 1 % trọng số.
    let (_, bc2) = loc_nhom(&d.nv.dinh, &d.nv.tam, &ra, &ch).unwrap();
    for (a, b) in bc.iter().zip(&bc2) {
        assert!(b.ty_le_chinh >= 0.95 && b.so_dinh_bo == 0, "{}: sau lọc {:.4}, bỏ thêm {}", b.ten, b.ty_le_chinh, b.so_dinh_bo);
        if a.ten != "DEF-tongue" {
            assert!(a.ty_le_chinh >= 0.99, "{} mất {:.4} trọng số", a.ten, 1.0 - a.ty_le_chinh);
        }
    }
    assert_eq!(tong_bo, 87);

    // (3) Đối xứng: nhóm .L và .R bỏ cùng số đỉnh, vị trí gương (x → −x) trùng ≤ 0,1 mm.
    for a in bc.iter().filter(|b| b.ten.contains(".L")) {
        let b = bc.iter().find(|b| b.ten == a.ten.replace(".L", ".R")).unwrap();
        assert_eq!(a.so_dinh_bo, b.so_dinh_bo, "{} / {}", a.ten, b.ten);
        for &i in &a.dinh_bo {
            let p = d.nv.dinh[i as usize] * glam::Vec3::new(-1.0, 1.0, 1.0);
            let gan = b.dinh_bo.iter().map(|&j| d.nv.dinh[j as usize].distance(p)).fold(f32::MAX, f32::min);
            assert!(gan < 1e-4, "{}: đỉnh {i} không có gương", a.ten);
        }
    }
    let duoi_95: Vec<String> = bc.iter().filter(|b| b.ty_le_chinh_luoi < 0.95).map(|b| format!("{} {:.3}", b.ten, b.ty_le_chinh_luoi)).collect();
    println!("nhóm có khối chính THEO CẠNH LƯỚI < 95 % (gộp được nhờ khoảng hở/hàn): {}", duoi_95.len());
    println!("{}", duoi_95.join(" · "));
}
