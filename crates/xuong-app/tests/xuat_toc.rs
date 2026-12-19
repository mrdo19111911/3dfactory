//! Xuất GLB/VRM: tóc kèm ảnh sợi đã nhuộm màu đang chọn và ghi công tác giả; đồ lót đúng màu đã chọn, áo khác giữ nguyên.
//! Dữ liệu giả như `de_dung_xuat.rs`.
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use xuong_app::gia_ghep::MayNguoiCoDinh;
use xuong_app::kieu::{LuoiVe, TangId};
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::kieu::DangXuat;
use xuong_kieu::kieu::{LoaiBe, Vec3};

fn app(ten: &str) -> (UngDungXuong, PathBuf) {
    let tm = std::env::temp_dir().join(format!("xuat_toc_{}_{ten}", std::process::id()));
    let nguon = NguonGhep::gia_voi(Box::new(MayNguoiCoDinh(xuong_vrm::gia::nhan_vat_a())), "giả");
    let mut u = UngDungXuong::moi_ghep(nguon, None);
    u.thu_muc_xuat = Some(tm.clone());
    assert!(u.cho_tinh_xong(Duration::from_secs(60)), "{:?}", u.nhat_ky.xem());
    (u, tm)
}

/// Một lưới tóc và `so_ao` lưới áo, đều có da.
fn gan_phu(u: &mut UngDungXuong, so_ao: usize) {
    let nv = u.nhan_vat_hien_tai().unwrap().clone();
    for p in xuong_xuat::phu::phu_gia(&nv) {
        let (t, so) = if p.vat_lieu.loai == LoaiBe::Toc { (TangId::Toc, 1) } else { (TangId::Vai, so_ao) };
        let k = u.kho.entry(t).or_default();
        let n = p.dinh.len();
        let l = LuoiVe { vi_tri: p.dinh, phap: vec![Vec3::Y; n], uv: p.uv, tam: p.tam, dong: false };
        k.luoi = vec![l; so];
        k.du_lieu.da_luoi = Some(Arc::new(vec![Some(p.da); so]));
    }
}

fn json(p: &Path) -> serde_json::Value {
    let byte = std::fs::read(p).unwrap();
    let n = u32::from_le_bytes(byte[12..16].try_into().unwrap()) as usize;
    serde_json::from_slice(&byte[20..20 + n]).unwrap()
}

/// Vật liệu các nhóm theo thứ tự primitive, có tên bắt đầu bằng `dau`.
fn vat_lieu(j: &serde_json::Value, dau: &str) -> Vec<serde_json::Value> {
    let prim = j["meshes"][0]["primitives"].as_array().unwrap();
    let vl = prim.iter().map(|p| j["materials"][p["material"].as_u64().unwrap() as usize].clone());
    vl.filter(|v| v["name"].as_str().unwrap().starts_with(dau)).collect()
}

#[test]
fn toc_kem_anh_soi_dung_mau_va_ghi_cong() {
    let (mut u, _) = app("toc");
    gan_phu(&mut u, 1);
    u.kho.get_mut(&TangId::Toc).unwrap().du_lieu.toc_anh = Some(Arc::new(xuong_toc::sinh_anh::anh_soi().clone()));
    u.du_an.toc = Some("voluminous_long_ponytail_with_bones".into());
    u.du_an.ngoai_hinh.mau_toc = Some([0.5, 0.05, 0.02]);
    for dang in [DangXuat::Glb, DangXuat::Vrm] {
        let p = u.xuat_dang(dang).unwrap();
        let j = json(&p);
        let v = &vat_lieu(&j, "toc")[0];
        assert!(v["name"].as_str().unwrap().contains("zHairezt") && v["name"].as_str().unwrap().contains("CC-BY"), "{v}");
        assert_eq!(v["alphaMode"], "MASK");
        assert!(v["pbrMetallicRoughness"]["baseColorTexture"].is_object(), "{v}");
        let doc = xuong_glb::kieu::doc_tep(&p).unwrap();
        let i = doc.vat_lieu.iter().find(|v| v.ten.starts_with("toc")).unwrap().anh_mau.unwrap();
        let a = xuong_anh::png::ra_rgba8(&doc.anh[i as usize]).unwrap();
        let tong = |c: usize| a.dl.chunks_exact(4).filter(|p| p[3] > 128).map(|p| p[c] as u64).sum::<u64>();
        assert!(tong(0) > 2 * tong(1) && tong(1) > tong(2), "ảnh phải nhuộm đỏ: {} {} {}", tong(0), tong(1), tong(2));
    }
}

#[test]
fn do_lot_do_thi_luoi_dau_do_ao_khac_giu_nguyen() {
    let (mut u, _) = app("lot");
    gan_phu(&mut u, 2);
    let mau = |u: &mut UngDungXuong| -> Vec<Vec<f64>> {
        let j = json(&u.xuat_dang(DangXuat::Glb).unwrap());
        let so = |v: &serde_json::Value| v["pbrMetallicRoughness"]["baseColorFactor"].as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect();
        vat_lieu(&j, "vai").iter().map(so).collect()
    };
    let cu = mau(&mut u);
    assert!(cu.len() == 2 && cu[0] == cu[1], "không có đồ lót: hai áo cùng màu như cũ, {cu:?}");
    u.kho.get_mut(&TangId::Vai).unwrap().du_lieu.do_lot = Some([0.75, 0.0, 0.0]);
    let moi = mau(&mut u);
    assert_eq!(moi, [vec![0.75, 0.0, 0.0, 1.0], cu[1].clone()]);
    // lưới đồ lót không vào được tệp (thiếu da) → không áo nào nhận màu của nó
    let k = u.kho.get_mut(&TangId::Vai).unwrap();
    let da = k.du_lieu.da_luoi.as_ref().unwrap()[1].clone();
    k.du_lieu.da_luoi = Some(Arc::new(vec![None, da]));
    assert_eq!(mau(&mut u), cu[1..]);
}
