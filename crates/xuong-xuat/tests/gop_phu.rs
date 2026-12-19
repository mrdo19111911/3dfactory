//! Gộp áo + tóc vào thân (`phu::gop_phu`): (1) không phụ → byte GLB trùng đường cũ; (2) có `phu_gia` → đọc lại bằng
//! `xuong_glb::kieu::doc` và crate `gltf`: số đỉnh = thân + phụ, đỉnh thân và nút gạt giữ nguyên, Σw = 1, một skin,
//! số primitive = 1 + số món, mọi primitive đủ morph target; (3) đầu vào sai → `DauVaoSai`, không panic.

use xuong_kieu::kieu::{Da, LoaiBe, NhomLuoi, Vec2, Vec3};
use xuong_xuat::bo_glb::BoXuatGlb;
use xuong_xuat::gia::DuLieuGia;
use xuong_xuat::kieu::{BoXuat, GoiXuat, LoiXuat, LuoiPhu, TuyChonXuat};
use xuong_xuat::phu::{gop_phu, phu_gia};

const SAI_SO: f32 = 1e-6;

fn xuat(goi: &GoiXuat) -> Vec<u8> {
    BoXuatGlb.xuat(goi, &TuyChonXuat::default()).unwrap_or_else(|e| panic!("xuất lỗi: {e}")).byte
}

#[test]
fn phu_rong_trung_byte() {
    let dl = DuLieuGia::moi();
    let goi = dl.goi();
    let (nv2, vl) = gop_phu(&dl.nhan_vat, &dl.vat_lieu, &[]).unwrap();
    assert_eq!(nv2, dl.nhan_vat, "phụ rỗng phải trả nguyên thân");
    let goi2 = GoiXuat { nhan_vat: &nv2, vat_lieu: &vl, ..goi };
    assert_eq!(xuat(&goi), xuat(&goi2), "byte GLB phải trùng đường cũ");
}

#[test]
fn gop_doc_lai() {
    let dl = DuLieuGia::moi();
    let phu = phu_gia(&dl.nhan_vat);
    assert_eq!(phu.len(), 2);
    let (nv2, vl) = gop_phu(&dl.nhan_vat, &dl.vat_lieu, &phu).unwrap();
    let n = dl.nhan_vat.dinh.len();
    let them: usize = phu.iter().map(|p| p.dinh.len()).sum();
    assert_eq!(nv2.dinh.len(), n + them);
    assert_eq!(vl.len(), 1 + phu.len());
    let byte = xuat(&GoiXuat { nhan_vat: &nv2, vat_lieu: &vl, ..dl.goi() });

    let doc = xuong_glb::kieu::doc(&byte).unwrap_or_else(|e| panic!("đọc lại: {e}"));
    let nv = &doc.nhan_vat;
    // Bộ ghi dùng chung một accessor POSITION; bộ đọc nối đỉnh từng primitive → 3 × (thân + phụ). Số đỉnh kiểm ở gltf bên dưới.
    for (a, b) in nv.dinh[..n + them].iter().zip(&nv2.dinh) {
        assert!((*a - *b).abs().max_element() <= SAI_SO, "đỉnh lệch");
    }
    assert_eq!(nv.nhom.len(), 1 + phu.len(), "mỗi món một nhóm (primitive)");
    assert_eq!(nv.hinh.len(), dl.nhan_vat.hinh.len(), "số nút gạt giữ nguyên");
    let (h0, h1) = (&dl.nhan_vat.hinh[0], &nv.hinh[0]);
    assert_eq!((&h0.ten, &h0.chi_so[..]), (&h1.ten, &h1.chi_so[..h0.chi_so.len()]));
    for (a, b) in h0.delta.iter().zip(&h1.delta) {
        assert!((*a - *b).abs().max_element() <= SAI_SO, "delta nút gạt lệch");
    }
    let da = nv.da.as_ref().expect("đọc lại phải có da");
    for i in 0..da.so_dinh() {
        let tong: f32 = da.hang(i).1.iter().sum();
        assert!((tong - 1.0).abs() <= 1e-5, "đỉnh {i}: Σw = {tong}");
    }

    let g = gltf::Gltf::from_slice(&byte).unwrap();
    assert_eq!(g.skins().count(), 1, "chung một skin");
    assert_eq!(g.nodes().filter(|x| x.skin().is_some()).count(), 1, "một nút lưới dùng skin");
    let mesh = g.meshes().next().unwrap();
    assert_eq!(mesh.primitives().count(), 1 + phu.len());
    let vt: Vec<_> = mesh.primitives().map(|p| p.get(&gltf::Semantic::Positions).unwrap()).collect();
    assert_eq!(vt[0].count(), n + them, "số đỉnh = thân + phụ");
    assert!(vt.iter().all(|a| a.index() == vt[0].index()), "mọi primitive chung một accessor POSITION");
    for p in mesh.primitives() {
        assert_eq!(p.morph_targets().count(), dl.nhan_vat.hinh.len(), "primitive thiếu morph target");
    }
}

fn mot_loi(nv: &xuong_kieu::kieu::NhanVat, p: LuoiPhu, ten: &str) {
    match gop_phu(nv, &[], &[p]) {
        Err(LoiXuat::DauVaoSai(s)) => println!("{ten}: {s}"),
        other => panic!("{ten}: cần DauVaoSai, được {:?}", other.map(|_| ())),
    }
}

#[test]
fn loi_dau_vao() {
    let dl = DuLieuGia::moi();
    let nv = &dl.nhan_vat;
    let tot = || phu_gia(nv).remove(0);
    let (mut p, mut q);
    p = tot();
    p.da.con_tro.pop();
    mot_loi(nv, p, "da sai số đỉnh");
    p = tot();
    p.uv = Some(vec![Vec2::ZERO]);
    mot_loi(nv, p, "uv sai số đỉnh");
    p = tot();
    p.tam[0][0] = 99;
    mot_loi(nv, p, "tam ra ngoài");
    p = tot();
    p.da.xuong[0] = 99;
    mot_loi(nv, p, "xương ngoài khung");
    q = tot();
    q.da = Da { con_tro: vec![0, 0, 1, 2, 3], xuong: vec![0; 3], trong_so: vec![1.0; 3] };
    mot_loi(nv, q, "hàng da rỗng");
    p = tot();
    p.da.trong_so[0] = 0.5;
    mot_loi(nv, p, "Σw ≠ 1");
    p = tot();
    p.dinh[0] = Vec3::NAN;
    mot_loi(nv, p, "đỉnh NaN");
    let mut khong_da = nv.clone();
    khong_da.da = None;
    mot_loi(&khong_da, tot(), "thân không da");
    let mut vl_ngoai = nv.clone();
    vl_ngoai.nhom = vec![NhomLuoi { tam: 0..vl_ngoai.tam.len() as u32, vat_lieu: 5, loai: LoaiBe::Da }];
    mot_loi(&vl_ngoai, tot(), "nhóm thân trỏ vật liệu ngoài danh sách");
}
