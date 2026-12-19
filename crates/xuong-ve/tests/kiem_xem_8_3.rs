//! XEM-8.3 gắn da GPU — KIỂM ĐỘC LẬP đợt 7 (không phải tác giả). Chạy:
//! `cargo test -p xuong-ve --offline --features gpu --test kiem_xem_8_3 -- --test-threads=1` (thêm `--release` để chấm tốc độ).
//! Phép thử: (1) khớp `xuong_kieu::lbs` bằng NHÂN VẬT GIẢ THẬT của xuong-kieu qua `lbs_vao` + `tu_the_khung` (không phải ma trận
//! ngẫu nhiên); (2) đầu vào xấu: CSR hỏng, 0 đỉnh, trọng số NaN, xương vượt chỉ số (kể cả u32::MAX), quá giới hạn bộ đệm;
//! (3) vẽ thẳng: bóng đổ + sàn + ảnh trùng gắn da CPU, `ghi_dinh`/`bo` lên lưới GPU không làm hỏng; (4) tốc độ.
//! Lỗi wgpu đếm bằng HIỆU `so_loi_gpu()` (một ca xấu làm tăng bộ đếm toàn cục, không được làm đỏ ca khác).
#![cfg(feature = "gpu")]

use glam::{Mat4, Quat};
use std::panic::{catch_unwind, AssertUnwindSafe};
use xuong_kieu::da::Da;
use xuong_kieu::dong_hoc::tu_the_khung;
use xuong_kieu::gia::{chuyen_dong_gia, nhan_vat_gia};
use xuong_kieu::lbs::{lbs_dinh, lbs_vao, phap_tuyen, BoNhoLbs};
use xuong_ve::gpu_da::GanDaGpu;
use xuong_ve::kho_luoi::byte_ghi_khung_cuoi;
use xuong_ve::kieu::*;
use xuong_ve::ngoai_man::{gpu_chung, NgoaiMan};
use xuong_ve::thiet_bi::so_loi_gpu;

fn co_gpu() -> bool {
    gpu_chung().map_err(|e| println!("BỎ QUA: không có GPU ({e})")).is_ok()
}

fn lech_max(a: &[Vec3], b: &[Vec3]) -> f32 {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).map(|(x, y)| (*x - *y).abs().max_element()).fold(0.0, f32::max)
}

/// (1) Nhân vật giả thật (4 xương, da trộn, nút gạt "phinh"), 12 khung chuyển động, lệch ≤ 1e-5 m so `lbs_vao`.
#[test]
fn khop_lbs_nhan_vat_gia_that_qua_chuyen_dong() {
    if !co_gpu() {
        return;
    }
    let g = gpu_chung().unwrap();
    let nv = nhan_vat_gia(96, 2500); // 240 000 đỉnh
    let cd = chuyen_dong_gia(&nv, 12);
    let da = nv.da.clone().unwrap();
    let (mut tam, mut tt, mut ra) = (BoNhoLbs::default(), nv.tu_the_nghi(), Vec::new());
    let mut worst = 0.0f32;
    let mut gan: Option<GanDaGpu> = None;
    for f in 0..12 {
        tu_the_khung(&nv, &cd, f, &mut tt);
        lbs_vao(&nv, &tt, &mut tam, &mut ra);
        // lưới nghỉ đã cộng nút gạt đổi theo khung → GanDaGpu phải dựng lại (API không có cập nhật lưới nghỉ)
        let mut ph = Vec::new();
        phap_tuyen(&tam.dinh, &nv.tam, &mut ph);
        let t0 = std::time::Instant::now();
        let b = GanDaGpu::moi(&g.may, &g.hang, &tam.dinh, &ph, &da).unwrap();
        if f == 0 {
            println!("[kiem_8_3] dựng GanDaGpu::moi cho {} đỉnh: {:.1} ms (gồm dịch shader + tạo ống)", nv.dinh.len(), t0.elapsed().as_secs_f64() * 1e3);
        }
        b.gan(&tam.ma_tran_da).unwrap();
        let (vt, _) = b.doc_ket_qua().unwrap();
        worst = worst.max(lech_max(&vt, &ra));
        gan = Some(b);
    }
    println!("[kiem_8_3] nhân vật giả {} đỉnh × 12 khung: lệch vị trí lớn nhất {worst:.3e} m (ngưỡng 1e-5)", nv.dinh.len());
    assert!(worst <= 1e-5, "lệch {worst:e} > 1e-5");
    drop(gan);
}

fn da_don(hang: &[Vec<(u32, f32)>]) -> Da {
    let mut da = Da { con_tro: vec![0], xuong: vec![], trong_so: vec![] };
    for h in hang {
        for &(x, w) in h {
            da.xuong.push(x);
            da.trong_so.push(w);
        }
        da.con_tro.push(da.xuong.len() as u32);
    }
    da
}

fn tren(n: usize) -> (Vec<Vec3>, Vec<Vec3>) {
    ((0..n).map(|i| Vec3::new(i as f32 * 0.01, 1.0, 0.5)).collect(), vec![Vec3::Y; n])
}

fn mt(k: usize) -> Vec<Mat4> {
    (0..k).map(|i| Mat4::from_rotation_translation(Quat::from_rotation_z(0.3 * i as f32), Vec3::new(0.1 * i as f32, 0.2, -0.1))).collect()
}

/// (2a) CSR hỏng → Err rõ (không panic), kể cả các dạng khó.
#[test]
fn csr_hong_tra_loi_khong_panic() {
    if !co_gpu() {
        return;
    }
    let g = gpu_chung().unwrap();
    let (d, p) = tren(3);
    let tot = da_don(&[vec![(0, 1.0)], vec![(1, 0.5), (0, 0.5)], vec![]]);
    assert!(GanDaGpu::moi(&g.may, &g.hang, &d, &p, &tot).is_ok());
    let mut ca: Vec<(&str, Da)> = Vec::new();
    ca.push(("con_tro giảm", Da { con_tro: vec![0, 2, 1, 3], ..tot.clone() }));
    ca.push(("con_tro cuối ≠ độ dài", Da { con_tro: vec![0, 1, 3, 4], ..tot.clone() }));
    ca.push(("thiếu trọng số", Da { trong_so: vec![1.0, 0.5], ..tot.clone() }));
    ca.push(("dư con trỏ", Da { con_tro: vec![0, 1, 3, 3, 3], ..tot.clone() }));
    ca.push(("rỗng hoàn toàn", Da { con_tro: vec![], xuong: vec![], trong_so: vec![] }));
    ca.push(("con_tro đầu = 3 (không bắt đầu ở 0) + lệch", Da { con_tro: vec![3, 3, 3, 3], ..tot.clone() }));
    let truoc = so_loi_gpu();
    for (ten, da) in ca {
        let r = catch_unwind(AssertUnwindSafe(|| GanDaGpu::moi(&g.may, &g.hang, &d, &p, &da)));
        match r {
            Err(_) => panic!("{ten}: PANIC"),
            Ok(Err(e)) => println!("[kiem_8_3] CSR '{ten}': Err('{e}')"),
            Ok(Ok(_)) => println!("[kiem_8_3] CSR '{ten}': Ok (được chấp nhận)"),
        }
    }
    assert_eq!(so_loi_gpu(), truoc, "CSR hỏng gây lỗi GPU");
    // 0 đỉnh nhưng da có phần tử → Err; 0 đỉnh sạch → Ok và gan/đọc được
    assert!(GanDaGpu::moi(&g.may, &g.hang, &[], &[], &da_don(&[])).is_ok());
    let hong0 = Da { con_tro: vec![0], xuong: vec![0], trong_so: vec![1.0] };
    assert!(GanDaGpu::moi(&g.may, &g.hang, &[], &[], &hong0).is_err(), "0 đỉnh mà da còn phần tử");
}

/// (2b) Trọng số NaN/∞/âm/0 và hàng không chuẩn hoá: khớp công thức CPU ở mọi đỉnh sạch; đỉnh xấu không lan sang đỉnh khác.
#[test]
fn trong_so_xau_khong_lan_sang_dinh_khac() {
    if !co_gpu() {
        return;
    }
    let g = gpu_chung().unwrap();
    let hang = vec![
        vec![(0, 1.0)],
        vec![(0, f32::NAN), (1, 0.5)],
        vec![(1, f32::INFINITY)],
        vec![(0, -1.0), (1, 2.0)], // âm, tổng ≠ 1
        vec![(1, 0.0)],
        vec![(0, 0.25), (1, 0.25)], // tổng 0,5
        vec![],
        vec![(1, 1.0)],
    ];
    let da = da_don(&hang);
    let (d, p) = tren(hang.len());
    let m = mt(2);
    let truoc = so_loi_gpu();
    let b = GanDaGpu::moi(&g.may, &g.hang, &d, &p, &da).unwrap();
    b.gan(&m).unwrap();
    let (vt, ph) = b.doc_ket_qua().unwrap();
    let mut cpu = Vec::new();
    lbs_dinh(&d, &da, &m, &mut cpu);
    for i in 0..hang.len() {
        let sach = cpu[i].is_finite();
        println!("[kiem_8_3] đỉnh {i}: CPU {:?} GPU {:?} pháp {:?}", cpu[i], vt[i], ph[i]);
        if sach {
            assert!((vt[i] - cpu[i]).abs().max_element() <= 1e-5, "đỉnh {i} lệch CPU");
        }
        // pháp tuyến luôn hữu hạn hoặc ít nhất không lan: đỉnh sạch (0, 5, 6, 7) phải hữu hạn
    }
    for i in [0usize, 3, 4, 5, 6, 7] {
        assert!(vt[i].is_finite() && ph[i].is_finite(), "đỉnh sạch {i} bị nhiễm: {:?} {:?}", vt[i], ph[i]);
    }
    assert_eq!(so_loi_gpu(), truoc);
}

/// (2c) Xương vượt chỉ số.
#[test]
fn xuong_vuot_chi_so() {
    if !co_gpu() {
        return;
    }
    let g = gpu_chung().unwrap();
    let (d, p) = tren(2);
    // vừa phải: da tham chiếu xương 5 nhưng chỉ đưa 2 ma trận → Err rõ, không đọc ngoài biên
    let da = da_don(&[vec![(5, 1.0)], vec![(0, 1.0)]]);
    let b = GanDaGpu::moi(&g.may, &g.hang, &d, &p, &da).unwrap();
    assert_eq!(b.so_xuong, 6);
    assert!(b.gan(&mt(2)).is_err(), "thiếu ma trận phải Err");
    assert!(b.gan(&mt(6)).is_ok());
    // cực đoan: chỉ số xương khổng lồ (bộ đệm ma trận 64·(idx+1) byte) — không được panic/treo
    let truoc = so_loi_gpu();
    let mut xau = Vec::new();
    for idx in [1u32 << 24, u32::MAX] {
        let da = da_don(&[vec![(idx, 1.0)], vec![(0, 1.0)]]);
        let (loi0, r) = (so_loi_gpu(), catch_unwind(AssertUnwindSafe(|| GanDaGpu::moi(&g.may, &g.hang, &d, &p, &da))));
        match r {
            Err(_) => xau.push(format!("xương {idx}: moi PANIC")),
            Ok(Err(e)) => println!("[kiem_8_3] xương {idx}: Err('{e}') — đúng"),
            Ok(Ok(b)) => {
                let dung = so_loi_gpu() - loi0;
                // dùng tiếp đối tượng đã "thành công" cũng không được panic
                let tiep = catch_unwind(AssertUnwindSafe(|| b.gan(&mt(2)).is_err()));
                println!("[kiem_8_3] xương {idx}: moi trả Ok (so_xuong {}) nhưng làm tăng {dung} lỗi GPU; gan tiếp: {tiep:?}", b.so_xuong);
                if dung > 0 {
                    xau.push(format!("xương {idx}: moi trả Ok nhưng bộ đệm ma trận không tạo được ({dung} lỗi wgpu)"));
                }
            }
        }
    }
    let _ = truoc;
    assert!(xau.is_empty(), "{xau:?}");
}

/// (2d) Vượt giới hạn bộ đệm: 17 triệu ảnh hưởng × 8 byte = 136 MB > 128 MiB → Err rõ, không cấp phát GPU.
#[test]
fn vuot_gioi_han_bo_dem_tra_loi() {
    if !co_gpu() {
        return;
    }
    let g = gpu_chung().unwrap();
    let toi_da = g.may.limits().max_storage_buffer_binding_size as u64;
    let so = (toi_da / 8 + 1000) as usize;
    let da = Da { con_tro: vec![0, so as u32], xuong: vec![0; so], trong_so: vec![0.0; so] };
    let (d, p) = tren(1);
    let truoc = so_loi_gpu();
    let r = GanDaGpu::moi(&g.may, &g.hang, &d, &p, &da);
    println!("[kiem_8_3] {so} ảnh hưởng (giới hạn thiết bị {toi_da} byte): {:?}", r.as_ref().err());
    assert!(r.is_err());
    assert_eq!(so_loi_gpu(), truoc);
}

#[path = "kiem_xem_8_3/ve_toc_do.rs"]
mod ve_toc_do; // (3) vẽ thẳng + (4) tốc độ: tests/kiem_xem_8_3/ve_toc_do.rs
