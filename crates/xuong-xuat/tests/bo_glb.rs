//! XUAT-2.11: bộ "glb". 11 ca golden: (1) khứ hồi (xuất → `khu_hoi::doc_lai` → `luoi_khung`) so `ra.luoi(_cat).ha<i>` ≤ 0,05 mm
//! mọi khung, cả chế độ Thua và Dac; (2) thống kê trùng `ra.thong_ke.*`; (3) chế độ Dac: cấu trúc JSON GLB trùng GLB Python
//! (scenes/skins/nodes/mesh/animations bằng nhau, accessor/bufferView cùng kiểu-số lượng-thứ tự; chỉ khác kiểu chỉ số
//! u16 so với u32); (4) thời gian ghi người thật; (5) 3 primitive + ảnh + vật liệu qua bộ xuất; (6) lỗi đầu vào.
//! Đặt biến môi trường `XUAT_B_RA=<thư mục>` để ghi các GLB Dac ra đĩa (cho Python `doc_glb` đọc thử).

mod xuat_b_chung;

use std::time::Instant;
use xuong_glb::kieu::tach;
use xuong_kieu::kieu::{LoaiBe, MoTaVatLieu, NhomLuoi, Vec2};
use xuong_vang::kieu::Vang;
use xuong_xuat::bo_glb::BoXuatGlb;
use xuong_xuat::gia::DuLieuGia;
use xuong_xuat::khu_hoi::{doc_lai, lech_lon_nhat, luoi_khung};
use xuong_xuat::kieu::{BangTen, BoXuat, CachGhiHinh, GoiXuat, KetQuaXuat, KieuKhop, LoiXuat, TuyChonXuat};
use xuat_b_chung::{byte_glb, chuyen_dong_tu_vang, doc_gltf, luoi_vang, nhan_vat_tu_vang, tuy_chon, vang, CA};

const NGUONG_KHUNG_M: f32 = 5e-5; // 0,05 mm

fn xuat_ca(v: &Vang, cach: CachGhiHinh) -> (KetQuaXuat, f32) {
    let nv = nhan_vat_tu_vang(v);
    let cd = chuyen_dong_tu_vang(v);
    let goi = GoiXuat { ten: "nhan_vat", nhan_vat: &nv, chuyen_dong: &cd, vat_lieu: &[], anh: &[], vrm: None, bieu_cam: None };
    let kq = BoXuatGlb.xuat(&goi, &tuy_chon(v, cach)).unwrap_or_else(|e| panic!("xuất lỗi: {e}"));
    // Khứ hồi lưới mọi khung so golden.
    let dl = doc_lai(&kq.byte).unwrap();
    assert_eq!(dl.hoat_anh.len(), cd.len(), "số animation đọc lại");
    let mut lon = 0f32;
    for i in 0..cd.len() {
        let (f, vang_luoi) = luoi_vang(v, i);
        let n = nv.dinh.len();
        assert_eq!(f, cd[i].so_khung);
        for k in 0..f {
            let l = luoi_khung(&dl, i, k).unwrap();
            lon = lon.max(lech_lon_nhat(&l, &vang_luoi[k * n..(k + 1) * n]));
        }
    }
    (kq, lon)
}

#[test]
fn khu_hoi_golden_moi_ca() {
    let mut da_chay = 0;
    for ca in CA {
        let v = vang(ca);
        for (cach, ten) in [(CachGhiHinh::Thua, "thua"), (CachGhiHinh::Dac, "dac")] {
            let (kq, lech) = xuat_ca(&v, cach);
            println!("DO khu_hoi_{ca}.{ten}_mm={:.5} (co_tep={} byte, ghi {:.1} ms)", lech * 1000.0, kq.byte.len(), kq.thong_ke.mili_giay);
            assert!(lech <= NGUONG_KHUNG_M, "{ca}/{ten}: lưới khứ hồi lệch {} mm > 0,05", lech * 1000.0);
            if cach == CachGhiHinh::Dac {
                if let Ok(d) = std::env::var("XUAT_B_RA") {
                    std::fs::write(format!("{d}/{ca}_dac.glb"), &kq.byte).unwrap();
                }
            }
            da_chay += 1;
        }
    }
    assert_eq!(da_chay, 2 * CA.len());
}

fn so_k(v: &Vang, k: &str) -> i64 {
    v.i64(&format!("ra.thong_ke.{k}")).unwrap()[0]
}

#[test]
fn thong_ke_khop_python_moi_ca() {
    let mut da_chay = 0;
    for ca in CA {
        let v = vang(ca);
        let (kq, _) = xuat_ca(&v, CachGhiHinh::Thua);
        let t = &kq.thong_ke;
        let cung = [
            ("so_nut", t.so_nut as i64),
            ("so_xuong", t.so_xuong as i64),
            ("so_dinh", t.so_dinh as i64),
            ("so_tam", t.so_tam as i64),
            ("so_hinh", t.so_hinh as i64),
            ("so_hoat_anh", t.so_hoat_anh as i64),
            ("so_khung", t.so_khung as i64),
        ];
        let mut lech = 0;
        for (k, x) in cung {
            lech += usize::from(so_k(&v, k) != x);
        }
        let kieu = v.chuoi("ra.thong_ke.kieu_khop").unwrap()[0].clone();
        lech += usize::from((kieu == "ushort") != (t.kieu_khop == KieuKhop::U16));
        let cat = v.f64("ra.thong_ke.trong_so_cat_lon_nhat").unwrap()[0];
        let lech_cat = (cat - t.trong_so_cat_lon_nhat as f64).abs();
        assert_eq!(t.hoat_anh.len(), t.so_hoat_anh as usize);
        for (i, h) in t.hoat_anh.iter().enumerate() {
            let g = |k: &str| v.i64(&format!("ra.thong_ke.ha{i}.{k}")).unwrap()[0];
            let (a, b) = ((h.so_khung as i64, h.kenh_xoay as i64, h.kenh_tinh_tien as i64), (g("so_khung"), g("kenh_xoay"), g("kenh_tinh_tien")));
            lech += usize::from(a != b || h.kenh_hinh as i64 != g("kenh_hinh") || h.hinh_bo_qua.len() as i64 != g("so_hinh_bo_qua"));
            lech += usize::from(h.ten != v.chuoi(&format!("ra.ha{i}.ten")).unwrap()[0]);
        }
        assert_eq!(t.co_tep as usize, kq.byte.len());
        println!("DO thong_ke_{ca}.truong_lech={lech} cat_lech={lech_cat:.2e}");
        assert_eq!(lech, 0, "{ca}: thống kê khác Python");
        assert!(lech_cat <= 1e-6, "{ca}: trong_so_cat_lon_nhat lệch {lech_cat}");
        assert_eq!(t.kieu_khop == KieuKhop::U16, kieu == "ushort");
        da_chay += 1;
    }
    assert_eq!(da_chay, CA.len());
}

/// Đếm chỗ khác nhau giữa GLB Rust (Dac) và GLB Python về cấu trúc JSON.
fn so_cau_truc(ca: &str, rust: &[u8]) -> (usize, Vec<String>) {
    let (r, p) = (tach(rust).unwrap().json, tach(&byte_glb(ca)).unwrap().json);
    let mut sai = Vec::new();
    let mut kt = |ten: &str, dung: bool| {
        if !dung {
            sai.push(ten.to_string());
        }
    };
    for k in ["scene", "scenes", "skins", "animations"] {
        kt(k, r[k] == p[k]);
    }
    let (nr, np) = (r["nodes"].as_array().unwrap(), p["nodes"].as_array().unwrap());
    kt("nodes.len", nr.len() == np.len());
    for (i, (a, b)) in nr.iter().zip(np).enumerate() {
        let khoa = |x: &serde_json::Value| x.as_object().unwrap().keys().cloned().collect::<Vec<_>>();
        for k in ["name", "children", "mesh", "skin"] {
            kt(&format!("nodes[{i}].{k}"), a[k] == b[k]);
        }
        kt(&format!("nodes[{i}].keys"), khoa(a) == khoa(b));
    }
    let (mr, mp) = (&r["meshes"][0], &p["meshes"][0]);
    for k in ["name", "weights", "extras"] {
        kt(&format!("mesh.{k}"), mr[k] == mp[k]);
    }
    let (pr, pp) = (&mr["primitives"][0], &mp["primitives"][0]);
    kt("mesh.primitives.len", mr["primitives"].as_array().unwrap().len() == 1);
    for k in ["attributes", "material", "mode", "targets"] {
        kt(&format!("primitive.{k}"), pr[k] == pp[k]);
    }
    kt("primitive.indices", pr["indices"] == pp["indices"]);
    let (ar, ap) = (r["accessors"].as_array().unwrap(), p["accessors"].as_array().unwrap());
    kt("accessors.len", ar.len() == ap.len());
    let acc_chi_so = pp["indices"].as_u64().unwrap() as usize;
    for (i, (a, b)) in ar.iter().zip(ap).enumerate() {
        kt(&format!("accessors[{i}].type/count"), a["type"] == b["type"] && a["count"] == b["count"]);
        kt(&format!("accessors[{i}].componentType"), i == acc_chi_so || a["componentType"] == b["componentType"]);
        kt(&format!("accessors[{i}].min/max co"), a.get("min").is_some() == b.get("min").is_some());
        if let (Some(x), Some(y)) = (a.get("max"), b.get("max")) {
            let d = x.as_array().unwrap().iter().zip(y.as_array().unwrap()).fold(0f64, |m, (u, w)| m.max((u.as_f64().unwrap() - w.as_f64().unwrap()).abs()));
            kt(&format!("accessors[{i}].max"), d <= 1e-6);
        }
    }
    let (vr, vp) = (r["bufferViews"].as_array().unwrap(), p["bufferViews"].as_array().unwrap());
    kt("bufferViews.len", vr.len() == vp.len());
    let view_chi_so = p["accessors"][acc_chi_so]["bufferView"].as_u64().unwrap() as usize;
    for (i, (a, b)) in vr.iter().zip(vp).enumerate() {
        kt(&format!("bufferViews[{i}].target"), a["target"] == b["target"]);
        kt(&format!("bufferViews[{i}].byteLength"), i == view_chi_so || a["byteLength"] == b["byteLength"]);
    }
    (sai.len(), sai)
}

#[test]
fn cau_truc_dac_trung_glb_python_moi_ca() {
    let mut da_chay = 0;
    for ca in CA {
        let v = vang(ca);
        let (kq, _) = xuat_ca(&v, CachGhiHinh::Dac);
        let (n, sai) = so_cau_truc(ca, &kq.byte);
        println!("DO cau_truc_{ca}={n} {:?}", &sai[..sai.len().min(6)]);
        assert_eq!(n, 0, "{ca}: cấu trúc GLB khác Python: {sai:?}");
        da_chay += 1;
    }
    assert_eq!(da_chay, CA.len());
}

#[test]
fn thoi_gian_ghi_nguoi_that() {
    for ca in ["nguoi_k8", "nguoi_phu"] {
        let v = vang(ca);
        let nv = nhan_vat_tu_vang(&v);
        let cd = chuyen_dong_tu_vang(&v);
        let goi = GoiXuat { ten: "nhan_vat", nhan_vat: &nv, chuyen_dong: &cd, vat_lieu: &[], anh: &[], vrm: None, bieu_cam: None };
        let tc = tuy_chon(&v, CachGhiHinh::Thua);
        let mut ms: Vec<f64> = (0..7)
            .map(|_| {
                let t = Instant::now();
                let kq = BoXuatGlb.xuat(&goi, &tc).unwrap();
                assert!(!kq.byte.is_empty());
                t.elapsed().as_secs_f64() * 1000.0
            })
            .collect();
        ms.sort_by(f64::total_cmp);
        let (tv, toi_thieu) = (ms[3], ms[0]);
        let ban = if cfg!(debug_assertions) { "debug" } else { "release" };
        println!("DO ghi_ms_{ca}={tv:.1} (trung vị 7 lần, nhanh nhất {toi_thieu:.1}, {} đỉnh, bản {ban})", nv.dinh.len());
        assert!(tv <= 300.0, "{ca}: ghi {tv:.1} ms > 300 ms (bản {ban})");
    }
}

#[test]
fn ba_primitive_anh_vat_lieu_qua_bo_xuat() {
    let g = DuLieuGia::moi();
    let mut nv = g.nhan_vat.clone();
    let t = nv.tam.len() as u32;
    nv.uv = Some((0..nv.dinh.len()).map(|i| Vec2::new((i % 5) as f32 / 5.0, (i % 3) as f32 / 3.0)).collect());
    nv.nhom = vec![
        NhomLuoi { tam: 0..100, vat_lieu: 0, loai: LoaiBe::Da },
        NhomLuoi { tam: 100..300, vat_lieu: 1, loai: LoaiBe::Toc },
        NhomLuoi { tam: 300..t, vat_lieu: 2, loai: LoaiBe::Vai },
    ];
    let vl = vec![
        MoTaVatLieu { ten: "da".into(), anh_mau: Some(0), ..Default::default() },
        MoTaVatLieu { ten: "toc".into(), anh_mau: Some(1), anh_phap: Some(0), ..Default::default() },
        MoTaVatLieu { ten: "ao".into(), ..Default::default() },
    ];
    let anh = vec![g.anh[0].clone(), g.anh[0].clone()]; // hai ảnh y hệt → một image
    let goi = GoiXuat { nhan_vat: &nv, vat_lieu: &vl, anh: &anh, chuyen_dong: &g.chuyen_dong, ..g.goi() };
    let kq = BoXuatGlb.xuat(&goi, &TuyChonXuat::default()).unwrap();
    let (doc, buf) = doc_gltf(&kq.byte);
    let m = doc.meshes().next().unwrap();
    assert_eq!(m.primitives().len(), 3);
    assert_eq!(doc.materials().len(), 3);
    assert_eq!((doc.images().len(), doc.textures().len()), (1, 1), "ảnh trùng chỉ ghi một lần");
    let _ = &buf;
    assert_eq!(doc.skins().len(), 1);
    // đọc lại bằng xuong-glb: 3 nhóm, vật liệu 0/1/2
    let dl = doc_lai(&kq.byte).unwrap();
    let nhom: Vec<u32> = dl.nhan_vat.nhom.iter().map(|n| n.vat_lieu).collect();
    assert_eq!(nhom, [0, 1, 2]);
    assert_eq!(dl.nhan_vat.tam.len(), nv.tam.len());
    assert_eq!(dl.nhan_vat.hinh.len(), 1);
    assert_eq!(dl.hoat_anh.len(), 1);
}

#[test]
fn cac_tuy_chon_va_loi() {
    let g = DuLieuGia::moi();
    let goi = g.goi();
    let sai = |r: Result<KetQuaXuat, LoiXuat>| assert!(matches!(r, Err(LoiXuat::DauVaoSai(_))), "kỳ vọng DauVaoSai");
    sai(BoXuatGlb.xuat(&goi, &TuyChonXuat { so_xuong_moi_dinh: 5, ..Default::default() }));
    sai(BoXuatGlb.xuat(&GoiXuat { nhan_vat: &Default::default(), ..goi }, &TuyChonXuat::default()));
    // Bo: không morph target, không kênh weights, nút gạt trong chuyển động báo bỏ qua.
    let kq = BoXuatGlb.xuat(&goi, &TuyChonXuat { hinh: CachGhiHinh::Bo, ..Default::default() }).unwrap();
    let j = tach(&kq.byte).unwrap().json;
    assert!(j["meshes"][0]["primitives"][0].get("targets").is_none());
    assert_eq!(kq.thong_ke.so_hinh, 0);
    assert_eq!(kq.thong_ke.hoat_anh[0].kenh_hinh, 0);
    assert_eq!(kq.thong_ke.hoat_anh[0].hinh_bo_qua, ["phinh"]);
    assert!(kq.canh_bao.iter().any(|c| c.contains("phinh")));
    // Mặc định (Thua) có targetNames + kênh weights; vật liệu mặc định "da".
    let kq = BoXuatGlb.xuat(&goi, &TuyChonXuat::default()).unwrap();
    let j = tach(&kq.byte).unwrap().json;
    assert_eq!(j["meshes"][0]["extras"]["targetNames"], serde_json::json!(["phinh"]));
    assert_eq!(kq.thong_ke.hoat_anh[0].kenh_hinh, 1);
    // Unity: xương có tên VRM đổi tên.
    let u = BoXuatGlb.xuat(&goi, &TuyChonXuat { bang_ten: BangTen::Unity, ..Default::default() }).unwrap();
    let ju = tach(&u.byte).unwrap().json;
    assert_eq!(ju["nodes"][2]["name"], "LeftLowerArm");
    assert_eq!(j["nodes"][2]["name"], "cang_tay");
    assert_eq!((BoXuatGlb.ten(), BoXuatGlb.duoi()), ("glb", "glb"));
}
