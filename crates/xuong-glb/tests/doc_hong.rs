//! File hỏng / ca biên: cắt cụt, hỏng byte ngẫu nhiên tất định, accessor thưa hỏng (lỗi cũ #3), mốc thời gian
//! lạc (lỗi cũ #2), lưới không skin con của xương (lỗi cũ #1), nút gạt không tên ở hai mesh (lỗi cũ #4).
//! Tất cả: Err hoặc kết quả đúng, 0 panic.
mod chung_doc;
use chung_doc::{gan_da, the_gioi, Dung};
use glam::{DMat4, DQuat, DVec3, Mat4, Quat, Vec3};
use serde_json::json;
use xuong_glb::gia::ba_glb_gia;
use xuong_glb::kieu::{doc, BoDem, Dich, HoatAnh, KieuPhan, LoiGlb};
use xuong_kieu::kieu::KenhXuong;

/// Vài GLB mẫu: 3 GLB giả + 2 ca vàng nhỏ (nếu có) + GLB thưa hợp lệ.
fn mau() -> Vec<(String, Vec<u8>)> {
    let mut v: Vec<(String, Vec<u8>)> = ba_glb_gia().into_iter().map(|(t, g)| (t.to_string(), g)).collect();
    for ca in ["gia", "ng_g1_k4_s4"] {
        let p = xuong_vang::nap::thu_muc_goc().join("xuat").join(format!("{ca}.glb"));
        if let Ok(g) = std::fs::read(&p) {
            v.push((ca.to_string(), g));
        }
    }
    v.push(("thua".into(), glb_thua(&[2], 3, None)));
    v
}

#[test]
fn cat_cut_khong_panic() {
    for (ten, g) in mau() {
        for phan in [10, 50, 99] {
            let r = doc(&g[..g.len() * phan / 100]);
            assert!(r.is_err(), "{ten} cắt còn {phan} %: phải Err");
        }
    }
}

#[test]
fn hong_byte_ngau_nhien_khong_panic() {
    let mut s: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut buoc = || {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (s >> 33) as usize
    };
    let (mut ok, mut loi) = (0, 0);
    for (ten, g) in mau() {
        for lan in 0..200 {
            let mut h = g.clone();
            for _ in 0..1 + buoc() % 8 {
                let i = buoc() % h.len();
                h[i] = (buoc() & 0xFF) as u8;
            }
            let r = std::panic::catch_unwind(|| doc(&h).map(|_| ()));
            match r {
                Ok(Ok(())) => ok += 1,
                Ok(Err(_)) => loi += 1,
                Err(_) => panic!("{ten} lần {lan}: PANIC"),
            }
        }
    }
    println!("hỏng byte: {ok} Ok, {loi} Err, 0 panic");
}

/// Tam giác + 1 nút gạt THƯA (accessor nền không view). `view_chi_so` = Some(v) ghi đè bufferView chỉ số.
fn glb_thua(chi_so: &[u32], so_nen: usize, view_chi_so: Option<usize>) -> Vec<u8> {
    let mut d = Dung::default();
    let vt = d.f32(&[0., 0., 0., 1., 0., 0., 0., 1., 0.], 3, "VEC3", r#","min":[0,0,0],"max":[1,1,0]"#);
    let b: Vec<u8> = chi_so.iter().flat_map(|x| x.to_le_bytes()).collect();
    let vc = view_chi_so.unwrap_or_else(|| d.view(&b));
    let gt: Vec<u8> = (0..chi_so.len()).flat_map(|_| [0f32, 0.0, 0.5]).flat_map(|x| x.to_le_bytes()).collect();
    let vg = d.view(&gt);
    let n = chi_so.len();
    let thua = d.acc_tho(format!(
        r#"{{"componentType":5126,"count":{so_nen},"type":"VEC3","sparse":{{"count":{n},"indices":{{"bufferView":{vc},"componentType":5125}},"values":{{"bufferView":{vg}}}}}}}"#
    ));
    d.glb(&format!(r#""nodes":[{{"mesh":0}}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":{vt}}},"targets":[{{"POSITION":{thua}}}]}}]}}]"#))
}

#[test]
fn thua_dung_va_hong() {
    let kq = doc(&glb_thua(&[2], 3, None)).expect("thưa hợp lệ");
    let h = &kq.nhan_vat.hinh[0];
    assert_eq!((&h.ten[..], &h.chi_so[..], &h.delta[..]), ("hinh_m0_0", &[2u32][..], &[Vec3::new(0.0, 0.0, 0.5)][..]));
    let hong = [
        ("chỉ số ngoài count", glb_thua(&[5], 3, None)),
        ("chỉ số không tăng", glb_thua(&[2, 1], 3, None)),
        ("bufferView chỉ số không tồn tại", glb_thua(&[2], 3, Some(99))),
        ("count thưa > count nền", glb_thua(&[0, 1, 2], 2, None)),
    ];
    for (ten, g) in &hong {
        assert!(doc(g).is_err(), "{ten}: phải Err");
    }
    // Chỉ số thưa đọc nhầm từ view POSITION (giá trị rác): Err hoặc Ok, không panic.
    let _ = doc(&glb_thua(&[0, 1], 3, Some(0)));
}

/// Hoạt ảnh trên GLB giả hai xương với các mốc `moc` (translation của xương con).
fn glb_hoat(moc: &[f32]) -> Vec<u8> {
    let mut d = Dung::default();
    let vt = d.f32(&[0., 0., 0., 1., 0., 0., 0., 1., 0.], 3, "VEC3", r#","min":[0,0,0],"max":[1,1,0]"#);
    let m = d.f32(moc, 1, "SCALAR", "");
    let t: Vec<f32> = moc.iter().flat_map(|_| [0.0, 1.0, 0.0]).collect();
    let o = d.f32(&t, 3, "VEC3", "");
    d.glb(&format!(
        r#""nodes":[{{"mesh":0,"skin":0}},{{"name":"a","children":[2]}},{{"name":"b","translation":[0,1,0]}}],
"skins":[{{"joints":[1,2]}}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":{vt}}}}}]}}],
"animations":[{{"samplers":[{{"input":{m},"output":{o}}}],"channels":[{{"sampler":0,"target":{{"node":2,"path":"translation"}}}}]}}]"#
    ))
}

#[test]
fn moc_thoi_gian_lac_tra_err() {
    let ok = doc(&glb_hoat(&[0.0, 0.5, 1.0])).expect("mốc thường");
    assert_eq!(ok.hoat_anh[0].so_khung, 3);
    assert!(matches!(doc(&glb_hoat(&[0.0, 1.0 / 30.0, 2.0 / 30.0, 1e6])), Err(LoiGlb::QuaLon(_))));
    assert!(matches!(doc(&glb_hoat(&[0.0, 1e-5, 2e-5])), Err(LoiGlb::QuaLon(_))));
    assert!(matches!(doc(&glb_hoat(&[0.0, 1e6])), Ok(_)), "2 mốc đều cách 1e6 s = 2 khung");
}

const TAM: [f32; 9] = [0.0, 0.0, 0.0, 0.1, 0.0, 0.0, 0.0, 0.1, 0.0];

#[test]
fn luoi_khong_skin_con_cua_xuong_di_theo() {
    let mut bo = BoDem::moi();
    let vt = bo.them_f32(&TAM, KieuPhan::Vec3, Some(Dich::Dinh), true).unwrap();
    let j = bo.them_u8(&[0; 12], KieuPhan::Vec4, Some(Dich::Dinh), false).unwrap();
    let w = bo.them_f32(&[1., 0., 0., 0., 1., 0., 0., 0., 1., 0., 0., 0.], KieuPhan::Vec4, Some(Dich::Dinh), false).unwrap();
    let ibm = bo.them_f32(&Mat4::from_translation(-Vec3::Y).to_cols_array(), KieuPhan::Mat4, None, false).unwrap();
    let js = json!({ "asset": {"version": "2.0"},
        "nodes": [{ "name": "goc", "translation": [0.0, 1.0, 0.0], "children": [1] },
                  { "name": "mat", "mesh": 1, "translation": [0.0, 0.0, 1.0] }, { "mesh": 0, "skin": 0 }],
        "skins": [{ "joints": [0], "inverseBindMatrices": ibm }],
        "meshes": [{ "primitives": [{ "attributes": { "POSITION": vt, "JOINTS_0": j, "WEIGHTS_0": w } }] },
                   { "primitives": [{ "attributes": { "POSITION": vt } }] }] });
    let nv = doc(&bo.dong_goi(js).unwrap()).expect("đọc").nhan_vat;
    let da = nv.da.as_ref().unwrap();
    // Nút "mat" (chỉ số 1) đứng trước nút lưới có skin (2) → đỉnh 0..3 là của "mat".
    assert!((0..3).all(|i| da.hang(i) == (&[0u32][..], &[1.0f32][..])), "lưới con gắn cứng 100 % vào 'goc'");
    let goc = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    let ha = HoatAnh { so_khung: 1, fps: 30.0, kenh: vec![KenhXuong { xuong: 0, t: None, r: Some(vec![goc]), s: None }], ..Default::default() };
    let w_mat = DMat4::from_rotation_translation(DQuat::from_rotation_z(std::f64::consts::FRAC_PI_2), DVec3::Y) * DMat4::from_translation(DVec3::Z);
    for (tu_the, w_mat) in [(None, DMat4::from_translation(DVec3::new(0.0, 1.0, 1.0))), (Some((&ha, 0)), w_mat)] {
        let p = gan_da(&nv, &the_gioi(&nv, tu_the), &[]);
        for (i, c) in TAM.chunks(3).enumerate() {
            let mong = w_mat.transform_point3(Vec3::from_slice(c).as_dvec3()).as_vec3();
            assert!(p[i].abs_diff_eq(mong, 1e-6), "đỉnh {i}: {} ≠ {mong}", p[i]);
        }
    }
}

fn glb_hai_mesh(ten: Option<[&str; 2]>) -> Vec<u8> {
    let mut bo = BoDem::moi();
    let vt = bo.them_f32(&TAM, KieuPhan::Vec3, Some(Dich::Dinh), true).unwrap();
    let dt = bo.them_f32(&[0., 0., 0., 0., 0., 0., 0., 0., 0.5], KieuPhan::Vec3, Some(Dich::Dinh), true).unwrap();
    let mesh = |i: usize| match ten {
        Some(t) => json!({ "primitives": [{ "attributes": { "POSITION": vt }, "targets": [{ "POSITION": dt }] }], "extras": { "targetNames": [t[i]] } }),
        None => json!({ "primitives": [{ "attributes": { "POSITION": vt }, "targets": [{ "POSITION": dt }] }] }),
    };
    let js = json!({ "asset": {"version": "2.0"}, "nodes": [{ "mesh": 0 }, { "mesh": 1 }], "meshes": [mesh(0), mesh(1)] });
    bo.dong_goi(js).unwrap()
}

#[test]
fn nut_gat_khong_ten_hai_mesh_khong_gop() {
    let h = doc(&glb_hai_mesh(None)).unwrap().nhan_vat.hinh;
    let ten: Vec<&str> = h.iter().map(|x| x.ten.as_str()).collect();
    assert_eq!(ten, ["hinh_m0_0", "hinh_m1_0"]);
    assert_eq!((h[0].chi_so.clone(), h[1].chi_so.clone()), (vec![2], vec![5]));
    // Cùng tên ở hai mesh thì GỘP (chủ ý): một Hinh, đỉnh của cả hai.
    let h = doc(&glb_hai_mesh(Some(["a", "a"]))).unwrap().nhan_vat.hinh;
    assert_eq!((h.len(), h[0].chi_so.clone()), (1, vec![2, 5]));
}
