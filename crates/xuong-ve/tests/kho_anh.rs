//! XEM-2.3: mipmap CPU (thuần, không cần GPU) + tải ảnh lên GPU (bỏ qua nếu không có card).

use std::time::Instant;

use xuong_anh::gia::nhieu;
use xuong_ve::kho_anh::{cac_muc_nho, so_muc, KhoAnh};
use xuong_ve::kieu::AnhRgba8;

/// Trung bình từng kênh (thang byte).
fn trung_binh(a: &AnhRgba8) -> [f64; 4] {
    let mut s = [0f64; 4];
    for p in a.dl.chunks_exact(4) {
        for k in 0..4 {
            s[k] += p[k] as f64;
        }
    }
    s.map(|x| x / (a.rong as f64 * a.cao as f64))
}

fn kiem_chuoi(a: &AnhRgba8) {
    let muc = cac_muc_nho(a).unwrap();
    assert_eq!(muc.len() as u32 + 1, so_muc(a.rong, a.cao), "số mức {}×{}", a.rong, a.cao);
    let (mut w, mut h) = (a.rong, a.cao);
    for m in &muc {
        (w, h) = ((w / 2).max(1), (h / 2).max(1));
        assert_eq!((m.rong, m.cao, m.dl.len() as u32, m.srgb), (w, h, w * h * 4, a.srgb));
    }
    let cuoi = muc.last().unwrap();
    assert_eq!((cuoi.rong, cuoi.cao), (1, 1));
    let tb = trung_binh(a);
    for k in 0..4 {
        assert!((cuoi.dl[k] as f64 - tb[k]).abs() <= 1.0, "{}×{} kênh {k}: 1×1 = {} còn trung bình {:.3}", a.rong, a.cao, cuoi.dl[k], tb[k]);
    }
}

#[test]
fn mip_cuoi_bang_trung_binh_anh() {
    for (w, h, hat) in [(256, 256, 1), (512, 64, 2), (1, 128, 3), (64, 1, 4), (2, 2, 5), (300, 200, 6), (7, 5, 7)] {
        kiem_chuoi(&nhieu(w, h, hat));
    }
    // dải màu dốc (không ngẫu nhiên) — dễ lộ sai số làm tròn tích luỹ
    kiem_chuoi(&xuong_anh::gia::dai_mau(1024, 512));
    assert!(cac_muc_nho(&nhieu(1, 1, 9)).unwrap().is_empty());
    assert_eq!((so_muc(1, 1), so_muc(4096, 4096), so_muc(300, 200), so_muc(1, 1024)), (1, 13, 9, 11));
}

#[test]
fn mip_anh_deu_giu_nguyen_va_2x2_dung() {
    let deu = AnhRgba8 { rong: 64, cao: 16, dl: [10u8, 128, 251, 77].repeat(64 * 16), srgb: false };
    for m in cac_muc_nho(&deu).unwrap() {
        assert!(m.dl.chunks_exact(4).all(|p| p == [10, 128, 251, 77]), "ảnh đều phải giữ nguyên ở mức {}×{}", m.rong, m.cao);
    }
    let a = AnhRgba8 { rong: 2, cao: 2, dl: vec![0, 0, 0, 0, 255, 255, 255, 255, 1, 2, 3, 4, 100, 50, 25, 0], srgb: true };
    // (0+255+1+100)/4 = 89, (0+255+2+50)/4 = 76.75, (0+255+3+25)/4 = 70.75, (0+255+4+0)/4 = 64.75
    assert_eq!(cac_muc_nho(&a).unwrap()[0].dl, vec![89, 77, 71, 65]);
    assert!(cac_muc_nho(&AnhRgba8 { rong: 0, cao: 4, dl: vec![], srgb: true }).is_err());
    assert!(cac_muc_nho(&AnhRgba8 { rong: 2, cao: 2, dl: vec![0; 15], srgb: true }).is_err());
}

/// Thời gian tính mipmap 4096² trên CPU (in ra; tiêu chí 150 ms là cho cả lượt tải — xem test dưới).
#[test]
fn mip_4096_do_thoi_gian() {
    let a = nhieu(4096, 4096, 42);
    let t = Instant::now();
    let muc = cac_muc_nho(&a).unwrap();
    println!("mipmap CPU 4096²: {:.1} ms ({} mức)", t.elapsed().as_secs_f64() * 1e3, muc.len() + 1);
    assert_eq!(muc.len(), 12);
}

/// Tải 4096² lên GPU (mipmap CPU + ghi mọi mức + chờ GPU xong). Tiêu chí ≤ 150 ms chỉ ĐÒI ở bản tối ưu
/// (`cargo test -p xuong-ve --release --test kho_anh`); bản debug chỉ in số đo.
#[test]
fn tai_4096_duoi_150ms() {
    let Ok(gpu) = xuong_ve::ngoai_man::gpu_chung() else { return println!("BỎ QUA: không có GPU") };
    let mut kho = KhoAnh::moi(&gpu.may, &gpu.hang);
    kho.tai(1, &nhieu(64, 64, 1)).unwrap(); // hâm nóng đường ghi
    let a = nhieu(4096, 4096, 42);
    let t = Instant::now();
    kho.tai(2, &a).unwrap();
    gpu.may.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    let ms = t.elapsed().as_secs_f64() * 1e3;
    println!("tải 4096² lên GPU: {ms:.1} ms");
    let a2 = kho.lay(2).unwrap();
    assert_eq!((a2.rong, a2.cao, a2.so_muc), (4096, 4096, 13));
    if !cfg!(debug_assertions) {
        assert!(ms <= 150.0, "tải 4096² mất {ms:.1} ms > 150 ms");
    }
}

#[test]
fn kho_tu_choi_id_anh_soi() {
    let Ok(gpu) = xuong_ve::ngoai_man::gpu_chung() else { return println!("BỎ QUA: không có GPU") };
    let mut kho = KhoAnh::moi(&gpu.may, &gpu.hang);
    assert!(kho.tai(xuong_ve::kieu::ANH_SOI, &nhieu(8, 8, 1)).is_err());
    assert_eq!(kho.so_anh(), 0);
}
