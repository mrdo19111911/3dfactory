//! Test tái hiện XEM-0.4 vòng 2: fps tròn về 0 khi mốc thưa (panic), bước ≤ 1 µs, trần tổng khung × kênh,
//! tên mặc định nút gạt trùng tên mesh có thật.
mod glb_tu_dung;

use glam::{Mat4, Vec3};
use glb_tu_dung::{doc_byte, doc_khong_panic, Dung};
use std::time::{Duration, Instant};

const TAM_GIAC: [f32; 9] = [0., 0., 0., 1., 0., 0., 0., 1., 0.];

/// Một joint + một tam giác có skin; `so_hoat` hoạt ảnh, mỗi hoạt ảnh có một kênh dời cho mỗi phần tử của `moc`.
/// Giá trị dời ở mốc thứ i là (i, 0, 0) để kiểm lấy mẫu đúng tại mốc gốc.
fn glb_hoat(moc: &[&[f32]], so_hoat: usize) -> Vec<u8> {
    let mut d = Dung::default();
    let vt = d.vi_tri(&TAM_GIAC);
    let ibm = d.mat4(&[Mat4::IDENTITY]);
    let (mut sampler, mut kenh) = (vec![], vec![]);
    for (k, m) in moc.iter().enumerate() {
        let lo = m.iter().copied().fold(f32::INFINITY, f32::min);
        let hi = m.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let vao = d.f32(m, 1, "SCALAR", &format!(r#","min":[{lo}],"max":[{hi}]"#));
        let gt: Vec<f32> = (0..m.len()).flat_map(|i| [i as f32, 0.0, 0.0]).collect();
        let ra = d.f32(&gt, 3, "VEC3", "");
        sampler.push(format!(r#"{{"input":{vao},"output":{ra}}}"#));
        kenh.push(format!(r#"{{"sampler":{k},"target":{{"node":0,"path":"translation"}}}}"#));
    }
    let mot = |i: usize| format!(r#"{{"name":"h{i}","samplers":[{}],"channels":[{}]}}"#, sampler.join(","), kenh.join(","));
    let hoat: Vec<String> = (0..so_hoat).map(mot).collect();
    d.glb(&format!(
        r#""scene":0,"scenes":[{{"nodes":[0,1]}}],"nodes":[{{"name":"goc"}},{{"name":"luoi","mesh":0,"skin":0}}],
"skins":[{{"joints":[0],"inverseBindMatrices":{ibm}}}],
"meshes":[{{"primitives":[{{"attributes":{{"POSITION":{vt}}}}}]}}],"animations":[{}]"#,
        hoat.join(",")
    ))
}

#[test]
fn v2_moc_thua_fps_khong_ve_0_va_dung_tai_moc() {
    for (ten, moc) in [("buoc_60s", &[0.0f32, 60.0, 120.0][..]), ("buoc_100s", &[0.0, 100.0][..]), ("buoc_1000s", &[0.0, 1000.0, 2000.0][..])] {
        let nv = doc_khong_panic(ten, &glb_hoat(&[moc], 1)).expect("không được panic").expect("file hợp lệ phải đọc được");
        let a = &nv.hoat_anh[0];
        println!("[v2] {ten}: fps {} khung {}", a.fps, a.so_khung);
        assert!(a.fps.is_finite() && a.fps > 0.0, "{ten}: fps {}", a.fps);
        assert_eq!(a.so_khung, moc.len(), "{ten}");
        // Khung k ở thời điểm k / fps phải trùng mốc gốc thứ k → giá trị dời (k, 0, 0).
        let t = a.kenh[0].t.as_ref().expect("có kênh dời");
        for (k, v) in t.iter().enumerate() {
            assert!((*v - Vec3::new(k as f32, 0.0, 0.0)).length() < 1e-4, "{ten}: khung {k} = {v}");
        }
    }
}

#[test]
fn v2_buoc_1us_tra_loi_nhat_quan() {
    let ca: [(&str, Vec<&[f32]>); 3] = [
        ("mot_kenh", vec![&[0.0, 1e-6, 2e-6]]),
        ("hai_kenh", vec![&[0.0, 1e-6], &[1.0, 1.0 + 1e-6]]),
        ("hai_kenh_nua_us", vec![&[0.0, 5e-7], &[2.0, 2.0 + 5e-7]]),
    ];
    for (ten, moc) in ca {
        let kq = doc_khong_panic(ten, &glb_hoat(&moc, 1)).expect("không panic");
        let e = kq.err().unwrap_or_else(|| panic!("{ten}: bước ≤ 1 µs phải trả Err"));
        println!("[v2] {ten}: {e}");
        assert!(e.contains("bước"), "{ten}: {e}");
    }
}

#[test]
fn v2_tran_tong_khung_nhan_kenh() {
    // Mốc không đều → 30 fps, 3000 s → 90 001 khung mỗi kênh (dưới trần 100 000 khung).
    let moc: &[f32] = &[0.0, 1.0, 3000.0];
    // (a) một hoạt ảnh 230 kênh ≈ 2,07e7; (b) hai hoạt ảnh 120 kênh ≈ 1,08e7 mỗi cái, cộng cả file ≈ 2,16e7.
    for (ten, so_kenh, so_hoat) in [("mot_hoat_230_kenh", 230, 1), ("hai_hoat_120_kenh", 120, 2)] {
        let ds: Vec<&[f32]> = vec![moc; so_kenh];
        let b = glb_hoat(&ds, so_hoat);
        let t0 = Instant::now();
        let kq = doc_khong_panic(ten, &b).expect("không panic");
        let tg = t0.elapsed();
        let e = kq.err().unwrap_or_else(|| panic!("{ten}: phải trả Err"));
        println!("[v2] {ten}: {tg:?} → {e}");
        assert!(e.contains("khung × kênh"), "{ten}: {e}");
        assert!(tg < Duration::from_secs(1), "{ten}: {tg:?}");
    }
}

/// Hai mesh, mỗi mesh một nút gạt không tên; `ten_mesh` = tên của từng mesh (None = không tên).
fn glb_hai_mesh(ten_mesh: [Option<&str>; 2]) -> Vec<u8> {
    let mut d = Dung::default();
    let vt = d.vi_tri(&TAM_GIAC);
    let gat = d.vi_tri(&[0., 0., 0., 0., 0., 0., 0., 0., 0.3]);
    let m: Vec<String> = ten_mesh
        .iter()
        .map(|t| {
            let ten = t.map_or(String::new(), |t| format!(r#""name":"{t}","#));
            format!(r#"{{{ten}"primitives":[{{"attributes":{{"POSITION":{vt}}},"targets":[{{"POSITION":{gat}}}]}}]}}"#)
        })
        .collect();
    d.glb(&format!(r#""scene":0,"scenes":[{{"nodes":[0,1]}}],"nodes":[{{"mesh":0}},{{"mesh":1}}],"meshes":[{}]"#, m.join(",")))
}

#[test]
fn v2_ten_mesh_trung_ten_mac_dinh_khong_gop() {
    for ten_mesh in [[Some("luoi_1"), None], [None, Some("luoi_0")], [Some("luoi_1"), Some("luoi_1")]] {
        let nv = doc_byte("v2_ten", &glb_hai_mesh(ten_mesh)).expect("đọc được");
        let ds: Vec<&str> = nv.hinh.iter().map(|h| h.ten.as_str()).collect();
        println!("[v2] mesh {ten_mesh:?} → nút gạt {ds:?}");
        assert_eq!(nv.hinh.len(), 2, "mesh {ten_mesh:?}: {ds:?}");
    }
}
