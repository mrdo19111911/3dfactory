//! MAT-1.4 trên lưới nghỉ THẬT: `vao.nen` (5 dáng × 36 030 đỉnh, hệ Python) trong `xuong/vang/mat/vang_mat.npz`.
//!
//! Vùng mặt (chưa có nhóm trọng số đầu thật nên chọn theo luật hình học chung, hệ glTF y lên, mặt +z):
//! - trên cổ: y ≥ y_max − 0,24 m (đỉnh đầu xuống 24 cm, ngay dưới cằm);
//! - bỏ tay (tư thế chữ T ngang đầu): |x| ≤ 0,12 m;
//! - nửa trước: z ≥ tâm hộp z của các đỉnh còn lại.
//! Gồm cả mắt, răng, lưỡi, lợi (không tách được khi chưa có nhóm). Pass: ≥ 98 % đỉnh có cặp lệch < 0,5 mm.

use xuong_mat::doi_xung::{cap_guong, do_lech, thong_ke_cap};
use xuong_mat::kieu::Vec3;
use xuong_vang::nap::nap;

const NGUONG_M: f32 = 5e-4;
const TY_LE_DAT: f64 = 0.98;

/// Đổi trục Python (z lên, mặt −y) → glTF: (x, y, z) → (x, z, −y) (như `chung.doi_truc_diem`).
fn sang_gltf(p: Vec3) -> Vec3 {
    Vec3::new(p.x, p.z, -p.y)
}

/// Chỉ số đỉnh vùng mặt theo luật ở đầu file.
fn vung_mat(d: &[Vec3]) -> Vec<u32> {
    let y_max = d.iter().map(|p| p.y).fold(f32::MIN, f32::max);
    let dau: Vec<u32> =
        (0..d.len() as u32).filter(|&i| d[i as usize].y >= y_max - 0.24 && d[i as usize].x.abs() <= 0.12).collect();
    let (z0, z1) = dau.iter().fold((f32::MAX, f32::MIN), |(a, b), &i| (a.min(d[i as usize].z), b.max(d[i as usize].z)));
    let z_tam = 0.5 * (z0 + z1);
    dau.into_iter().filter(|&i| d[i as usize].z >= z_tam).collect()
}

#[test]
fn luoi_nghi_that_doi_xung() {
    let Some(v) = nap("mat", "vang_mat").expect("đọc golden mặt") else { return };
    assert_eq!(v.truc(), "py");
    let hinh = v.hinh("vao.nen").unwrap();
    assert_eq!(hinh.len(), 3);
    let (so_dang, n) = (hinh[0], hinh[1]);
    let nen: Vec<Vec3> = v.vec3("vao.nen").unwrap().into_iter().map(sang_gltf).collect();
    let mut ty_le_goc = 0.0;
    for d in 0..so_dang {
        let luoi = &nen[d * n..(d + 1) * n];
        let cap = cap_guong(luoi, NGUONG_M);
        let mat = vung_mat(luoi);
        let tk = thong_ke_cap(luoi, &cap, &mat);
        let tat_ca: Vec<u32> = (0..n as u32).collect();
        let toan = thong_ke_cap(luoi, &cap, &tat_ca);
        println!(
            "dáng {d}: vùng mặt {} đỉnh, có cặp {} ({:.4} %), lệch p95 {:.6} mm, max {:.6} mm | toàn lưới {}/{} ({:.4} %)",
            tk.so_dinh,
            tk.co_cap,
            tk.ty_le * 100.0,
            tk.p95_mm,
            tk.max_mm,
            toan.co_cap,
            toan.so_dinh,
            toan.ty_le * 100.0
        );
        println!("DO doi_xung_dang{d}_ty_le_cap={:.4} %", tk.ty_le * 100.0);
        println!("DO doi_xung_dang{d}_lech_p95_mm={:.6} mm", tk.p95_mm);
        println!("DO doi_xung_dang{d}_lech_max_mm={:.6} mm", tk.max_mm);
        // Đo lệch biến dạng: lưới nghỉ so với chính nó phải lệch 0.
        assert_eq!(do_lech(luoi, luoi, &cap), (0.0, 0.0));
        if d == 0 {
            ty_le_goc = tk.ty_le;
            assert!(tk.so_dinh > 5000, "vùng mặt quá ít đỉnh: {}", tk.so_dinh);
        }
    }
    assert!(ty_le_goc >= TY_LE_DAT, "dáng gốc: chỉ {:.4} % đỉnh mặt có cặp < 0,5 mm", ty_le_goc * 100.0);
}
