//! XEM-8.4: chỉ ghi lên GPU đoạn đỉnh thật sự đổi. Đếm byte qua `KhoLuoi::byte_khung`. Không GPU → "BỎ QUA".

use std::time::Instant;

use xuong_ve::kho_luoi::KhoLuoi;
use xuong_ve::kieu::{BoVe, LuoiVe, Vec3};
use xuong_ve::ngoai_man::gpu_chung;

const N: usize = 30_000;

fn luoi(dong: bool) -> LuoiVe {
    let vi_tri: Vec<Vec3> = (0..N).map(|i| Vec3::new(i as f32, (i % 7) as f32, 0.5)).collect();
    LuoiVe { phap: vec![Vec3::Y; N], vi_tri, uv: None, tam: vec![[0, 1, 2]], dong }
}

#[test]
fn chi_ghi_doan_doi() {
    let Ok(gpu) = gpu_chung().map_err(|e| println!("BỎ QUA: không có GPU ({e})")) else { return };
    let mut kho = KhoLuoi::moi(&gpu.may, &gpu.hang);
    let l = luoi(true);
    let id = kho.tai_luoi(&l);
    kho.het_khung();
    let bo_dem = (N * 24) as f64;

    // gửi cả lưới, không đổi gì → 0 byte
    kho.ghi_dinh(id, 0, &l.vi_tri, &l.phap);
    assert_eq!(kho.byte_khung().0, 0, "không đổi thì không ghi");
    kho.het_khung();

    // "kéo núm mặt": 10 % đỉnh liền nhau (vùng đầu) đổi, ứng dụng vẫn gửi cả lưới
    let (mut v, mut p) = (l.vi_tri.clone(), l.phap.clone());
    for i in 20_000..23_000 {
        v[i].y += 0.01;
        p[i] = Vec3::Z;
    }
    let t = Instant::now();
    kho.ghi_dinh(id, 0, &v, &p);
    let us = t.elapsed().as_secs_f64() * 1e6;
    let ti_le = kho.byte_khung().0 as f64 / bo_dem;
    println!("[ghi_doan] đổi 10 % đỉnh: ghi {:.2} % bộ đệm ({} byte), ghi_dinh {us:.0} µs", ti_le * 100.0, kho.byte_khung().0);
    assert!(ti_le <= 0.15, "ghi {:.1} % > 15 %", ti_le * 100.0);
    kho.het_khung();

    // đổi rải rác trong vùng đầu (mỗi 10 đỉnh một) → gộp, vẫn ≤ 15 %
    for i in (20_000..23_000).step_by(10) {
        v[i].x -= 0.01;
    }
    kho.ghi_dinh(id, 0, &v, &p);
    let ti_le = kho.byte_khung().0 as f64 / bo_dem;
    println!("[ghi_doan] đổi rải rác trong vùng đầu: ghi {:.2} % bộ đệm", ti_le * 100.0);
    assert!(ti_le <= 0.15);
    kho.het_khung();

    // gửi lại y hệt → 0; gửi một đoạn con có đổi → chỉ phần đổi
    kho.ghi_dinh(id, 0, &v, &p);
    assert_eq!(kho.byte_khung().0, 0);
    v[100].x = 9.0;
    kho.ghi_dinh(id, 50, &v[50..200], &p[50..200]);
    assert_eq!(kho.byte_khung().0, 24, "một đỉnh đổi = 24 byte");
    assert_eq!(xuong_ve::thiet_bi::so_loi_gpu(), 0);
}

#[test]
fn luoi_tinh_ghi_nguyen_doan() {
    let Ok(gpu) = gpu_chung().map_err(|e| println!("BỎ QUA: không có GPU ({e})")) else { return };
    let mut kho = KhoLuoi::moi(&gpu.may, &gpu.hang);
    let l = luoi(false);
    let id = kho.tai_luoi(&l);
    kho.het_khung();
    kho.ghi_dinh(id, 0, &l.vi_tri[..10], &l.phap[..10]);
    assert_eq!(kho.byte_khung().0, 240, "lưới không `dong`: không giữ bản CPU, ghi đúng đoạn được gửi");
}
