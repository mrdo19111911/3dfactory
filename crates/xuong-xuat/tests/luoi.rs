//! XUAT-2.6: lưới nhiều primitive. (1) 11 ca golden: POSITION/NORMAL/JOINTS_n/WEIGHTS_n/chỉ số ghi bằng `ghi_mesh`
//! rồi đọc bằng crate `gltf` trùng GLB Python (POSITION + min/max chính xác, chỉ số, bộ JOINTS/WEIGHTS);
//! (2) 3 primitive thân/tóc/áo chung skin + TEXCOORD_0 lệch 0; (3) ngưỡng u16/u32; (4) lỗi.

mod xuat_b_chung;

use glam::DVec3;
use serde_json::json;
use xuong_glb::kieu::BoDem;
use xuong_kieu::kieu::{LoaiBe, NhomLuoi, Vec2, Vec3};
use xuong_xuat::cat_da::dong_goi;
use xuong_xuat::gia::DuLieuGia;
use xuong_xuat::kieu::{ChiSoTam, LoiXuat};
use xuong_xuat::luoi::{chi_so_nhom, dung, ghi_mesh};
use xuong_xuat::phap_tuyen::{tinh, tinh_f64};
use xuat_b_chung::{byte_glb, doc_gltf, nhan_vat_tu_vang, tuy_chon, vang, CA};

/// Mọi thuộc tính của primitive 0 → (tên, số phần tử, dữ liệu f64 phẳng) — đọc qua `gltf::Reader`.
fn thuoc_tinh(byte: &[u8]) -> (Vec<String>, Vec<[f32; 3]>, Vec<[f32; 3]>, Vec<u32>, Vec<Vec<u16>>, Vec<Vec<f32>>, Option<Vec<f32>>, Option<Vec<f32>>) {
    let (doc, buf) = doc_gltf(byte);
    let pri = doc.meshes().next().unwrap().primitives().next().unwrap();
    let r = pri.reader(|b| Some(&buf[b.index()]));
    let mut ten: Vec<String> = pri.attributes().map(|(s, _)| format!("{s:?}")).collect();
    ten.sort();
    let (mut j, mut w) = (Vec::new(), Vec::new());
    for n in 0.. {
        let (Some(a), Some(b)) = (r.read_joints(n), r.read_weights(n)) else { break };
        j.push(a.into_u16().flatten().collect());
        w.push(b.into_f32().flatten().collect());
    }
    let acc = pri.get(&gltf::Semantic::Positions).unwrap();
    let mm = |v: Option<gltf::json::Value>| v.map(|x| x.as_array().unwrap().iter().map(|e| e.as_f64().unwrap() as f32).collect::<Vec<f32>>());
    (
        ten,
        r.read_positions().unwrap().collect(),
        r.read_normals().unwrap().collect(),
        r.read_indices().unwrap().into_u32().collect(),
        j,
        w,
        mm(acc.min()),
        mm(acc.max()),
    )
}

#[test]
fn luoi_khop_golden_moi_ca() {
    let mut da_chay = 0;
    for ca in CA {
        let v = vang(ca);
        let nv = nhan_vat_tu_vang(&v);
        let n = nv.dinh.len();
        // Pháp tuyến như golden: tính trên đỉnh f64 (xem tests/phap_tuyen.rs).
        let d64: Vec<DVec3> = v.f64("vao.dinh").unwrap().chunks_exact(3).map(DVec3::from_slice).collect();
        let phap: Vec<Vec3> = tinh_f64(&d64, &nv.tam).into_iter().map(|p| p.as_vec3()).collect();
        let lu = dung(&nv, &phap).unwrap();
        assert_eq!(lu.nguyen_thuy.len(), 1, "{ca}: số primitive");
        let phang: Vec<u32> = nv.tam.iter().flatten().copied().collect();
        match &lu.nguyen_thuy[0].chi_so {
            ChiSoTam::U16(c) => assert_eq!(c.iter().map(|&x| x as u32).collect::<Vec<_>>(), phang, "{ca}: chỉ số"),
            ChiSoTam::U32(_) => panic!("{ca}: N = {n} < 65536 phải là u16"),
        }
        let tc = tuy_chon(&v, xuong_xuat::kieu::CachGhiHinh::Thua);
        let dak = dong_goi(nv.da.as_ref().unwrap(), tc.so_xuong_moi_dinh, nv.khung.so_xuong()).unwrap();
        let mut dem = BoDem::moi();
        let mesh = ghi_mesh(&mut dem, "nhan_vat", &lu, Some(&dak), &[], 1).unwrap();
        let glb = dem.dong_goi(json!({ "asset": { "version": "2.0" }, "materials": [{}], "meshes": [mesh] })).unwrap();
        let (ten_m, vt_m, ph_m, ci_m, j_m, w_m, mn_m, mx_m) = thuoc_tinh(&glb);
        let (ten_p, vt_p, ph_p, ci_p, j_p, w_p, mn_p, mx_p) = thuoc_tinh(&byte_glb(ca));
        assert_eq!(ten_m, ten_p, "{ca}: tập thuộc tính");
        assert_eq!(vt_m, vt_p, "{ca}: POSITION phải trùng từng bit");
        assert_eq!((mn_m, mx_m), (mn_p, mx_p), "{ca}: min/max POSITION");
        assert_eq!(ci_m, ci_p, "{ca}: chỉ số tam giác");
        assert_eq!(j_m, j_p, "{ca}: JOINTS");
        let lech_n = ph_m.iter().flatten().zip(ph_p.iter().flatten()).fold(0f32, |m, (a, b)| m.max((a - b).abs()));
        let lech_w = w_m.iter().flatten().zip(w_p.iter().flatten()).fold(0f32, |m, (a, b)| m.max((a - b).abs()));
        assert_eq!(w_m.len(), w_p.len(), "{ca}: số bộ WEIGHTS");
        println!("DO luoi_{ca}.position=0 normal={lech_n:.3e} weights={lech_w:.3e} bo_khop={} chi_so={}", j_m.len(), ci_m.len());
        assert!(lech_n <= 1e-6, "{ca}: NORMAL lệch {lech_n}");
        assert!(lech_w <= 1e-7, "{ca}: WEIGHTS lệch {lech_w}");
        da_chay += 1;
    }
    println!("đã chạy {da_chay}/{} ca", CA.len());
    assert_eq!(da_chay, CA.len());
}

/// Gia + 3 nhóm (thân/tóc/áo) + uv + vật liệu 0/1/2.
fn gia_ba_nhom() -> xuong_kieu::kieu::NhanVat {
    let mut nv = DuLieuGia::moi().nhan_vat;
    let t = nv.tam.len() as u32;
    nv.uv = Some((0..nv.dinh.len()).map(|i| Vec2::new((i % 7) as f32 / 7.0, (i % 11) as f32 / 11.0)).collect());
    nv.nhom = vec![
        NhomLuoi { tam: 0..200, vat_lieu: 0, loai: LoaiBe::Da },
        NhomLuoi { tam: 200..400, vat_lieu: 1, loai: LoaiBe::Toc },
        NhomLuoi { tam: 400..t, vat_lieu: 2, loai: LoaiBe::Vai },
    ];
    nv
}

#[test]
fn ba_primitive_chung_skin() {
    let nv = gia_ba_nhom();
    let phap = tinh(&nv.dinh, &nv.tam);
    let lu = dung(&nv, &phap).unwrap();
    assert_eq!(lu.nguyen_thuy.len(), 3);
    for (p, nhom) in lu.nguyen_thuy.iter().zip(&nv.nhom) {
        let can: Vec<u32> = nv.tam[nhom.tam.start as usize..nhom.tam.end as usize].iter().flatten().copied().collect();
        let ChiSoTam::U16(c) = &p.chi_so else { panic!("N = {} phải u16", nv.dinh.len()) };
        assert_eq!(c.iter().map(|&x| x as u32).collect::<Vec<_>>(), can);
        assert_eq!(p.vat_lieu, nhom.vat_lieu);
    }
    let dak = dong_goi(nv.da.as_ref().unwrap(), 4, 4).unwrap();
    let mut dem = BoDem::moi();
    let mesh = ghi_mesh(&mut dem, "gia", &lu, Some(&dak), &[], 3).unwrap();
    let glb = dem.dong_goi(json!({ "asset": { "version": "2.0" }, "materials": [{}, {}, {}], "meshes": [mesh] })).unwrap();
    let (doc, buf) = doc_gltf(&glb);
    let m = doc.meshes().next().unwrap();
    assert_eq!(m.primitives().len(), 3, "gltf crate đọc đủ 3 primitive");
    let uv_goc = nv.uv.as_ref().unwrap();
    let mut lech_uv = 0f32;
    let mut cung_accessor = std::collections::HashSet::new();
    for (k, p) in m.primitives().enumerate() {
        assert_eq!(p.material().index(), Some(k));
        for s in [gltf::Semantic::Positions, gltf::Semantic::Normals, gltf::Semantic::Joints(0), gltf::Semantic::Weights(0)] {
            cung_accessor.insert((format!("{s:?}"), p.get(&s).unwrap().index()));
        }
        let r = p.reader(|b| Some(&buf[b.index()]));
        let uv: Vec<[f32; 2]> = r.read_tex_coords(0).unwrap().into_f32().collect();
        assert_eq!(uv.len(), uv_goc.len());
        lech_uv = uv.iter().zip(uv_goc).fold(lech_uv, |m, (a, b)| m.max((a[0] - b.x).abs()).max((a[1] - b.y).abs()));
        let so = p.indices().unwrap().count();
        assert_eq!(so, 3 * (nv.nhom[k].tam.end - nv.nhom[k].tam.start) as usize);
        assert_eq!(p.indices().unwrap().data_type(), gltf::accessor::DataType::U16);
    }
    assert_eq!(cung_accessor.len(), 4, "3 primitive dùng CHUNG thuộc tính đỉnh/skin");
    println!("DO luoi_ba_primitive.uv={lech_uv:.3e}");
    assert_eq!(lech_uv, 0.0, "TEXCOORD_0 lệch 0");
}

#[test]
fn nguong_u16_u32() {
    let tam = [[0u32, 1, 2], [2, 3, 0]];
    let nhom = NhomLuoi { tam: 0..2, ..Default::default() };
    assert!(matches!(chi_so_nhom(&tam, &nhom, 65535), ChiSoTam::U16(v) if v == [0, 1, 2, 2, 3, 0]));
    assert!(matches!(chi_so_nhom(&tam, &nhom, 65536), ChiSoTam::U32(v) if v == [0, 1, 2, 2, 3, 0]));
    // khoảng vượt `tam` bị cắt vừa, không panic
    assert!(matches!(chi_so_nhom(&tam, &NhomLuoi { tam: 1..9, ..Default::default() }, 4), ChiSoTam::U16(v) if v == [2, 3, 0]));
    // lưới thật 65536+ đỉnh dùng u32
    let mut nv = xuong_kieu::kieu::NhanVat { dinh: vec![Vec3::ZERO; 70000], tam: vec![[0, 1, 69999]], ..Default::default() };
    nv.dinh[1] = Vec3::X;
    nv.dinh[69999] = Vec3::Y;
    let lu = dung(&nv, &tinh(&nv.dinh, &nv.tam)).unwrap();
    assert!(matches!(&lu.nguyen_thuy[0].chi_so, ChiSoTam::U32(v) if *v == [0, 1, 69999]));
}

#[test]
fn loi_dau_vao() {
    let g = DuLieuGia::moi().nhan_vat;
    let phap = tinh(&g.dinh, &g.tam);
    let sai = |r: Result<_, LoiXuat>| assert!(matches!(r, Err(LoiXuat::DauVaoSai(_))), "kỳ vọng DauVaoSai");
    sai(dung(&g, &[]).map(|_| ()));
    sai(dung(&g, &phap[..phap.len() - 1]).map(|_| ()));
    sai(dung(&xuong_kieu::kieu::NhanVat::default(), &[]).map(|_| ()));
    let mut x = g.clone();
    x.tam[3][1] = 9999;
    sai(dung(&x, &phap).map(|_| ()));
    let mut x = g.clone();
    x.nhom = vec![NhomLuoi { tam: 0..(g.tam.len() as u32 + 5), ..Default::default() }];
    sai(dung(&x, &phap).map(|_| ()));
    let mut x = g.clone();
    x.uv = Some(vec![Vec2::ZERO; 3]);
    sai(dung(&x, &phap).map(|_| ()));
    let mut x = g.clone();
    x.nhom = vec![NhomLuoi { tam: 5..5, ..Default::default() }];
    sai(dung(&x, &phap).map(|_| ()));
    // nhóm rỗng xen giữa bị bỏ, nhóm còn lại giữ
    let mut x = g.clone();
    x.nhom = vec![NhomLuoi { tam: 5..5, ..Default::default() }, NhomLuoi { tam: 0..10, vat_lieu: 1, ..Default::default() }];
    assert_eq!(dung(&x, &phap).unwrap().nguyen_thuy.len(), 1);
    // primitive trỏ vật liệu ngoài danh sách
    let lu = dung(&gia_ba_nhom(), &tinh(&g.dinh, &g.tam)).unwrap();
    let mut dem = BoDem::moi();
    sai(ghi_mesh(&mut dem, "x", &lu, None, &[], 2).map(|_| ()));
}
