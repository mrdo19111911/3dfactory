//! Kiểm độc lập XEM-2.3 (`kho_anh.rs`): mip 1×1 = trung bình ± 1/255; 4096² ≤ 150 ms.
//! Tự viết bộ sinh và phép trung bình riêng (không dùng `xuong_anh::gia`). Phần GPU bỏ qua nếu không có card.

use std::time::Instant;

use xuong_ve::kho_anh::{cac_muc_nho, kiem_anh, so_muc, KhoAnh};
use xuong_ve::kieu::AnhRgba8;
use xuong_ve::ngoai_man::gpu_chung;

fn xorshift(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

fn ngau_nhien(w: u32, h: u32, hat: u64, srgb: bool) -> AnhRgba8 {
    let mut s = hat.wrapping_mul(0x9E3779B97F4A7C15) | 1;
    let dl = (0..w as usize * h as usize * 4).map(|_| (xorshift(&mut s) >> 24) as u8).collect();
    AnhRgba8 { rong: w, cao: h, dl, srgb }
}

fn tb(a: &AnhRgba8) -> [f64; 4] {
    let mut t = [0f64; 4];
    for p in a.dl.chunks_exact(4) {
        for k in 0..4 {
            t[k] += p[k] as f64;
        }
    }
    t.map(|x| x / (a.rong as f64 * a.cao as f64))
}

/// Trung bình đúng của từng khối (cạnh lũy thừa 2) ở mức `k` (khối 2^k, cắt ở 1 cạnh nếu ảnh hẹp hơn).
fn khoi_tb(a: &AnhRgba8, k: u32) -> Vec<[f64; 4]> {
    let (bx, by) = ((1usize << k).min(a.rong as usize), (1usize << k).min(a.cao as usize));
    let (nw, nh) = (a.rong as usize / bx, a.cao as usize / by);
    let mut ra = Vec::new();
    for y in 0..nh {
        for x in 0..nw {
            let mut t = [0f64; 4];
            for j in 0..by {
                for i in 0..bx {
                    let o = ((y * by + j) * a.rong as usize + x * bx + i) * 4;
                    for c in 0..4 {
                        t[c] += a.dl[o + c] as f64;
                    }
                }
            }
            ra.push(t.map(|v| v / (bx * by) as f64));
        }
    }
    ra
}

#[test]
fn moi_muc_bang_trung_binh_khoi_dung_sai_1() {
    // 6 hạt × nhiều cỡ luỹ thừa 2 (kể cả hẹp, 1×N, N×1, 2×2): MỌI mức, không chỉ mức cuối
    let mut lech_max = 0.0f64;
    for (w, h) in [(2, 2), (4, 1), (1, 8), (8, 8), (64, 4), (4, 64), (128, 128), (512, 32), (1024, 256)] {
        for hat in 1..=6u64 {
            let a = ngau_nhien(w, h, hat * 31 + w as u64, hat % 2 == 0);
            let muc = cac_muc_nho(&a).unwrap();
            assert_eq!(muc.len() as u32 + 1, so_muc(w, h), "{w}x{h}");
            for (i, m) in muc.iter().enumerate() {
                let ref_ = khoi_tb(&a, i as u32 + 1);
                assert_eq!(ref_.len(), m.rong as usize * m.cao as usize, "{w}x{h} mức {}", i + 1);
                assert_eq!(m.srgb, a.srgb);
                for (px, r) in m.dl.chunks_exact(4).zip(&ref_) {
                    for c in 0..4 {
                        let d = (px[c] as f64 - r[c]).abs();
                        lech_max = lech_max.max(d);
                        assert!(d <= 1.0, "{w}x{h} mức {}: byte {} khác trung bình {:.2}", i + 1, px[c], r[c]);
                    }
                }
            }
            let cuoi = muc.last().unwrap();
            let t = tb(&a);
            for c in 0..4 {
                assert!((cuoi.dl[c] as f64 - t[c]).abs() <= 1.0, "{w}x{h} 1x1 kênh {c}");
            }
        }
    }
    println!("[2.3] lệch lớn nhất so trung bình đúng, mọi mức: {lech_max:.3} (cho phép 1)");
}

#[test]
fn cuc_tri_va_khong_luy_thua_2() {
    for (v, ten) in [(0u8, "đen"), (255, "trắng"), (1, "1"), (254, "254")] {
        let a = AnhRgba8 { rong: 256, cao: 128, dl: vec![v; 256 * 128 * 4], srgb: true };
        let m = cac_muc_nho(&a).unwrap();
        assert!(m.iter().all(|x| x.dl.iter().all(|&b| b == v)), "ảnh {ten} phải giữ nguyên mọi mức");
    }
    // nửa 0 nửa 255 theo cột + alpha thay đổi
    let mut a = AnhRgba8 { rong: 64, cao: 64, dl: vec![0; 64 * 64 * 4], srgb: false };
    for (i, p) in a.dl.chunks_exact_mut(4).enumerate() {
        let v = if (i % 64) < 32 { 0 } else { 255 };
        p.copy_from_slice(&[v, 255 - v, v, (i % 256) as u8]);
    }
    let c = cac_muc_nho(&a).unwrap().pop().unwrap();
    let t = tb(&a);
    for k in 0..4 {
        assert!((c.dl[k] as f64 - t[k]).abs() <= 1.0, "cực trị kênh {k}: {} vs {:.2}", c.dl[k], t[k]);
    }
    // cạnh không luỹ thừa 2 (đường chậm): vẫn đúng số mức, cỡ, 1×1 ≈ trung bình
    for (w, h) in [(3, 5), (100, 37), (1, 7), (7, 1), (1000, 3), (4095, 2), (129, 129)] {
        let a = ngau_nhien(w, h, 99 + w as u64, true);
        let m = cac_muc_nho(&a).unwrap();
        assert_eq!(m.len() as u32 + 1, so_muc(w, h), "{w}x{h}");
        let c = m.last().unwrap();
        assert_eq!((c.rong, c.cao), (1, 1), "{w}x{h} mức cuối");
        let t = tb(&a);
        for k in 0..4 {
            let d = (c.dl[k] as f64 - t[k]).abs();
            println!("[2.3] không-luỹ-thừa-2 {w}x{h} kênh {k}: 1x1 {} vs tb {:.2} (lệch {d:.2})", c.dl[k], t[k]);
            assert!(d <= 1.0, "{w}x{h} kênh {k}: lệch {d:.2}");
        }
    }
}

#[test]
fn anh_xau_tra_err_khong_panic() {
    let mut loi: Vec<String> = Vec::new();
    let xau = |r, c, n: usize| AnhRgba8 { rong: r, cao: c, dl: vec![0; n], srgb: true };
    for a in [xau(0, 0, 0), xau(0, 4, 0), xau(4, 0, 0), xau(2, 2, 15), xau(2, 2, 17), xau(u32::MAX, u32::MAX, 4), xau(65536, 65536, 0), xau(1, 1, 0), xau(u32::MAX, 1, 4)] {
        let kq = std::panic::catch_unwind(|| (kiem_anh(&a).is_err(), cac_muc_nho(&a).is_err()));
        match kq {
            Ok(r) => assert_eq!(r, (true, true), "{}x{} len {} phải Err", a.rong, a.cao, a.dl.len()),
            Err(_) => loi.push(format!("{}x{}", a.rong, a.cao)),
        }
    }
    assert!(loi.is_empty(), "PANIC (tràn số nhân u64 ở kho_anh.rs::kiem_anh) với cỡ: {loi:?}");
    assert!(cac_muc_nho(&xau(1, 1, 4)).unwrap().is_empty());
    assert_eq!(so_muc(0, 0), 1);
    assert_eq!(so_muc(u32::MAX, u32::MAX), 32);
}

#[test]
fn tat_dinh_va_do_toc_do_4096() {
    let a = ngau_nhien(4096, 4096, 7, true);
    let mut t_nho = f64::INFINITY;
    let mut kq = None;
    for _ in 0..3 {
        let t = Instant::now();
        let m = cac_muc_nho(&a).unwrap();
        t_nho = t_nho.min(t.elapsed().as_secs_f64() * 1e3);
        if let Some(truoc) = &kq {
            assert_eq!(truoc, &m, "kết quả không tất định giữa các lần chạy");
        }
        kq = Some(m);
    }
    let m = kq.unwrap();
    assert_eq!(m.len(), 12);
    let t = tb(&a);
    for k in 0..4 {
        assert!((m[11].dl[k] as f64 - t[k]).abs() <= 1.0, "4096² mức 1×1 kênh {k}");
    }
    println!("[2.3] cac_muc_nho 4096² (CPU, debug): tốt nhất 3 lần = {t_nho:.0} ms");
    if let Ok(g) = gpu_chung() {
        let mut kho = KhoAnh::moi(&g.may, &g.hang);
        let mut t_tai = f64::INFINITY;
        for id in 1..=3 {
            let t = Instant::now();
            kho.tai(id, &a).unwrap();
            g.may.poll(wgpu::PollType::wait_indefinitely()).ok();
            t_tai = t_tai.min(t.elapsed().as_secs_f64() * 1e3);
        }
        println!("[2.3] KhoAnh::tai 4096² (CPU mip + ghi GPU + chờ GPU, debug): tốt nhất 3 lần = {t_tai:.0} ms; ngưỡng 150 ms (CHƯA xác nhận ở bản tối ưu nếu lớn hơn)");
        assert_eq!(kho.so_anh(), 3);
    }
}

/// Đọc 1 mức của texture về CPU.
fn doc_muc(g: &xuong_ve::thiet_bi::Gpu, tex: &wgpu::Texture, muc: u32, w: u32, h: u32) -> Vec<u8> {
    let buoc = (w * 4).div_ceil(256) * 256;
    let dem = g.may.create_buffer(&wgpu::BufferDescriptor { label: None, size: (buoc * h) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
    let mut l = g.may.create_command_encoder(&Default::default());
    l.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo { texture: tex, mip_level: muc, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        wgpu::TexelCopyBufferInfo { buffer: &dem, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(buoc), rows_per_image: Some(h) } },
        wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
    );
    g.hang.submit([l.finish()]);
    dem.map_async(wgpu::MapMode::Read, .., |_| {});
    g.may.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    let r = dem.get_mapped_range(..).unwrap();
    (0..h as usize).flat_map(|y| r[y * buoc as usize..][..w as usize * 4].to_vec()).collect()
}

#[test]
fn tren_gpu_moi_muc_khop_cpu() {
    let Ok(g) = gpu_chung() else {
        println!("BỎ QUA: không có GPU");
        return;
    };
    let mut kho = KhoAnh::moi(&g.may, &g.hang);
    for (id, (w, h, srgb)) in [(256u32, 64u32, true), (64, 64, false), (1, 1, true), (1, 16, true), (100, 37, true)].into_iter().enumerate() {
        let id = id as u32 + 1;
        let a = ngau_nhien(w, h, id as u64, srgb);
        kho.tai(id, &a).unwrap();
        let ag = kho.lay(id).unwrap();
        assert_eq!((ag.rong, ag.cao, ag.so_muc, ag.srgb), (w, h, so_muc(w, h), srgb));
        let cpu = cac_muc_nho(&a).unwrap();
        assert_eq!(ag.anh.format(), if srgb { wgpu::TextureFormat::Rgba8UnormSrgb } else { wgpu::TextureFormat::Rgba8Unorm });
        assert_eq!(doc_muc(&g, &ag.anh, 0, w, h), a.dl, "{w}x{h} mức 0 trên GPU");
        for (i, m) in cpu.iter().enumerate() {
            assert_eq!(doc_muc(&g, &ag.anh, i as u32 + 1, m.rong, m.cao), m.dl, "{w}x{h} mức {} trên GPU", i + 1);
        }
    }
    // ca xấu: id đè, ảnh hỏng không đổi kho, ảnh vượt cỡ card, bỏ ảnh
    let n = kho.so_anh();
    assert!(kho.tai(99, &AnhRgba8 { rong: 4, cao: 4, dl: vec![0; 3], srgb: true }).is_err());
    assert_eq!(kho.so_anh(), n, "ảnh hỏng làm đổi kho");
    let toi_da = g.may.limits().max_texture_dimension_2d;
    assert!(kho.tai(100, &AnhRgba8 { rong: 1, cao: toi_da + 1, dl: vec![0; (toi_da as usize + 1) * 4], srgb: true }).is_err());
    assert_eq!(kho.so_anh(), n);
    kho.tai(1, &ngau_nhien(8, 8, 5, true)).unwrap(); // đè id 1
    assert_eq!(kho.so_anh(), n);
    assert_eq!(kho.lay(1).unwrap().rong, 8);
    assert!(kho.bo(1) && !kho.bo(1) && kho.lay(1).is_none());
    assert_eq!(xuong_ve::thiet_bi::so_loi_gpu(), 0, "lỗi wgpu");
}
