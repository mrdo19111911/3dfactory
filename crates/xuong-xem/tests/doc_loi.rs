//! Test tái hiện lỗi đọc GLB (XEM-0.4): lỗi 1 (lưới không skin là con của xương) và lỗi 2 (số khung không trần).
mod glb_tu_dung;

use glam::{Mat4, Quat, Vec3};
use glb_tu_dung::{doc_byte, doc_khong_panic, Dung};
use std::time::{Duration, Instant};
use xuong_xem::da::gan_da;
use xuong_xem::kieu::{LuoiRa, NhanVat};

/// Tam giác nhỏ dùng chung cho các lưới.
const TAM_GIAC: [f32; 9] = [0., 0., 0., 0.1, 0., 0., 0., 0.1, 0.];

/// Cây nút: "goc"(joint, dời 0,1,0) → "khop_phu"(không joint, dời 0,0,0.5 + xoay 30° quanh y) → "mat"(lưới, dời 1,0,0);
/// "goc" → "ngon"(joint, dời 0,1,0); "rieng"(lưới, gốc cảnh, dời 5,0,0) không có tổ tiên xương.
/// `ibm_dung` = false: nghịch đảo gắn của "goc" cố ý lệch (đơn vị) để thử luật bù `nghich_gan`.
fn glb_luoi_con(ibm_dung: bool) -> Vec<u8> {
    let mut d = Dung::default();
    let vt = d.vi_tri(&TAM_GIAC);
    let cs = d.u16(&[0, 1, 2]);
    let goc = if ibm_dung { Mat4::from_translation(Vec3::new(0., -1., 0.)) } else { Mat4::IDENTITY };
    let ibm = d.mat4(&[goc, Mat4::from_translation(Vec3::new(0., -2., 0.))]);
    let q = Quat::from_rotation_y(30f32.to_radians());
    let than = format!(
        r#""scene":0,"scenes":[{{"nodes":[0,3]}}],
"nodes":[{{"name":"goc","translation":[0,1,0],"children":[1,4]}},
{{"name":"khop_phu","translation":[0,0,0.5],"rotation":[{},{},{},{}],"children":[2]}},
{{"name":"mat","mesh":0,"translation":[1,0,0]}},
{{"name":"rieng","mesh":0,"translation":[5,0,0]}},
{{"name":"ngon","translation":[0,1,0]}}],
"skins":[{{"joints":[0,4],"inverseBindMatrices":{ibm}}}],
"meshes":[{{"primitives":[{{"indices":{cs},"attributes":{{"POSITION":{vt}}}}}]}}]"#,
        q.x, q.y, q.z, q.w
    );
    d.glb(&than)
}

fn lech_max(a: &[Vec3], b: &[Vec3]) -> f32 {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).map(|(x, y)| (*x - *y).length()).fold(0.0, f32::max)
}

fn gan(nv: &NhanVat, xoay_goc: Quat) -> Vec<Vec3> {
    let mut tt = nv.tu_the_nghi();
    let i = nv.xuong.iter().position(|x| x.ten == "goc").expect("có xương goc");
    tt.cuc_bo[i].r = xoay_goc * tt.cuc_bo[i].r;
    let mut ra = LuoiRa::default();
    gan_da(nv, &tt, &mut ra);
    ra.dinh
}

#[test]
fn loi1_luoi_con_cua_xuong_di_theo_xuong() {
    for ibm_dung in [true, false] {
        let nv = doc_byte(&format!("loi1_{ibm_dung}"), &glb_luoi_con(ibm_dung)).expect("đọc được");
        assert_eq!(nv.dinh.len(), 6);
        let tam: Vec<Vec3> = TAM_GIAC.chunks_exact(3).map(Vec3::from_slice).collect();
        // Thế giới của "mat" và "rieng" theo cây nút glTF (đáp án độc lập với bộ đọc).
        let khop_phu = Mat4::from_rotation_translation(Quat::from_rotation_y(30f32.to_radians()), Vec3::new(0., 0., 0.5));
        let mat = Mat4::from_translation(Vec3::Y) * khop_phu * Mat4::from_translation(Vec3::X);
        let rieng = Mat4::from_translation(Vec3::new(5., 0., 0.));
        let nghi: Vec<Vec3> =
            tam.iter().map(|p| mat.transform_point3(*p)).chain(tam.iter().map(|p| rieng.transform_point3(*p))).collect();
        // Tư thế nghỉ: hiển thị trùng cảnh glTF.
        let l = lech_max(&gan(&nv, Quat::IDENTITY), &nghi);
        assert!(l <= 1e-5, "ibm_dung={ibm_dung}: tư thế nghỉ lệch {l}");
        if ibm_dung {
            assert!(lech_max(&nv.dinh, &nghi) <= 1e-5, "lưới gốc phải là lưới nghỉ khi IBM khớp");
        }
        // Quay "goc" 90° quanh z: đỉnh của "mat" quay theo, "rieng" đứng yên.
        let r = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
        let mat_moi = Mat4::from_translation(Vec3::Y) * Mat4::from_quat(r) * khop_phu * Mat4::from_translation(Vec3::X);
        let mong: Vec<Vec3> =
            tam.iter().map(|p| mat_moi.transform_point3(*p)).chain(tam.iter().map(|p| rieng.transform_point3(*p))).collect();
        let l = lech_max(&gan(&nv, r), &mong);
        assert!(l <= 1e-5, "ibm_dung={ibm_dung}: quay 90° lệch {l}");
    }
}

/// Một joint, một tam giác, một hoạt ảnh dời với các mốc `moc` (mỗi phần tử là một kênh).
fn glb_hoat(moc: &[&[f32]]) -> Vec<u8> {
    let mut d = Dung::default();
    let vt = d.vi_tri(&TAM_GIAC);
    let ibm = d.mat4(&[Mat4::IDENTITY]);
    let (mut sampler, mut kenh) = (vec![], vec![]);
    let duong = ["translation", "scale"];
    for (k, m) in moc.iter().enumerate() {
        let lo = m.iter().copied().fold(f32::INFINITY, f32::min);
        let hi = m.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let vao = d.f32(m, 1, "SCALAR", &format!(r#","min":[{lo}],"max":[{hi}]"#));
        let gt: Vec<f32> = m.iter().flat_map(|_| [1.0f32, 1.0, 1.0]).collect();
        let ra = d.f32(&gt, 3, "VEC3", "");
        sampler.push(format!(r#"{{"input":{vao},"output":{ra}}}"#));
        kenh.push(format!(r#"{{"sampler":{k},"target":{{"node":0,"path":"{}"}}}}"#, duong[k % 2]));
    }
    let than = format!(
        r#""scene":0,"scenes":[{{"nodes":[0,1]}}],
"nodes":[{{"name":"goc"}},{{"name":"luoi","mesh":0,"skin":0}}],
"skins":[{{"joints":[0],"inverseBindMatrices":{ibm}}}],
"meshes":[{{"primitives":[{{"attributes":{{"POSITION":{vt}}}}}]}}],
"animations":[{{"name":"hong","samplers":[{}],"channels":[{}]}}]"#,
        sampler.join(","),
        kenh.join(",")
    );
    d.glb(&than)
}

#[test]
fn loi2_hoat_anh_qua_nhieu_khung_tra_loi_nhanh() {
    // Kiểu 1: một mốc lạc ở 1e6 giây (30 fps → 3e7 khung). Kiểu 2: bước đều cực nhỏ 2 µs, hai kênh cách nhau 1 s.
    let kieu: [(&str, Vec<&[f32]>); 2] = [
        ("moc_lac", vec![&[0.0, 1.0, 1e6]]),
        ("buoc_nho", vec![&[0.0, 2e-6], &[1.0, 1.0 + 2e-6]]),
    ];
    for (ten, moc) in kieu {
        let t0 = Instant::now();
        let kq = doc_khong_panic(ten, &glb_hoat(&moc)).expect("không được panic");
        let tg = t0.elapsed();
        let e = kq.as_ref().err().unwrap_or_else(|| panic!("{ten}: phải trả Err, nhận Ok"));
        println!("[loi2] {ten}: {tg:?} → {e}");
        assert!(e.contains("khung"), "{ten}: thông báo chưa rõ: {e}");
        assert!(tg < Duration::from_secs(1), "{ten}: mất {tg:?}");
    }
    // Hoạt ảnh bình thường vẫn đọc được.
    let nv = doc_byte("loi2_thuong", &glb_hoat(&[&[0.0, 0.5, 1.0]])).expect("đọc được");
    assert_eq!((nv.hoat_anh[0].fps, nv.hoat_anh[0].so_khung), (2.0, 3));
}
