//! G6 — Xuất kèm tóc/áo/biểu cảm + hộp "Lưu". Dữ liệu GIẢ: `xuong_vrm::gia::nhan_vat_a` + 3 hình ARKit giả + lưới phụ
//! `xuong_xuat::phu::phu_gia` cắm thẳng vào kho Toc/Vai (như tầng G5 ghi `da_luoi`). Một test `#[ignore]` với Antonia thật.
//! Chạy: `XUONG_XEM_AN_CUA_SO=1 cargo test -p xuong-app --offline --test de_dung_xuat` (thêm `-- --ignored` cho Antonia).
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use xuong_app::gia_ghep::MayNguoiCoDinh;
use xuong_app::kieu::{LuoiVe, TangId};
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::kieu::DangXuat;
use xuong_kieu::kieu::{ChuyenDong, Hinh, LoaiBe, NhanVat, Vec3};
use xuong_xuat::kieu::{GoiXuat, ThemVrm, TuyChonXuat};

const HAN: Duration = Duration::from_secs(60);

fn thu(ten: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("de_dung_xuat_{}_{ten}", std::process::id()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn nv_arkit() -> NhanVat {
    let mut nv = xuong_vrm::gia::nhan_vat_a();
    for t in ["eyeBlinkLeft", "eyeBlinkRight", "jawOpen"] {
        nv.hinh.push(Hinh { ten: t.into(), chi_so: vec![0], delta: vec![Vec3::new(0.0, 0.001, 0.0)] });
    }
    nv
}

fn app(nv: NhanVat, tm: &Path) -> UngDungXuong {
    let mut u = UngDungXuong::moi_ghep(NguonGhep::gia_voi(Box::new(MayNguoiCoDinh(nv)), "giả"), None);
    u.thu_muc_xuat = Some(tm.to_path_buf());
    assert!(u.cho_tinh_xong(HAN), "{:?}", u.nhat_ky.xem());
    u
}

/// Cắm lưới phụ giả vào kho Toc/Vai. `co_da` = false → `da_luoi` thiếu (Vai: None; Toc: Some([None])).
fn gan_phu(u: &mut UngDungXuong, co_da: bool) {
    let nv = u.nhan_vat_hien_tai().unwrap().clone();
    for p in xuong_xuat::phu::phu_gia(&nv) {
        let t = if matches!(p.vat_lieu.loai, LoaiBe::Toc) { TangId::Toc } else { TangId::Vai };
        let k = u.kho.entry(t).or_default();
        let n = p.dinh.len();
        k.luoi.push(LuoiVe { vi_tri: p.dinh, phap: vec![Vec3::Y; n], uv: p.uv, tam: p.tam, dong: false });
        k.du_lieu.da_luoi = match (co_da, t) {
            (true, _) => Some(Arc::new(vec![Some(p.da)])),
            (false, TangId::Toc) => Some(Arc::new(vec![None])),
            (false, _) => None,
        };
    }
}

/// JSON của GLB (khối 0).
fn json(byte: &[u8]) -> serde_json::Value {
    let n = u32::from_le_bytes(byte[12..16].try_into().unwrap()) as usize;
    serde_json::from_slice(&byte[20..20 + n]).unwrap()
}

fn loi_vrm(byte: &[u8]) -> Vec<String> {
    xuong_kiem_vrm::chay::kiem_byte(byte).into_iter().filter(|l| l.muc == xuong_kiem_vrm::kieu::Muc::Loi).map(|l| format!("{l:?}")).collect()
}

/// Byte GLB theo ĐƯỜNG CŨ (trước G6): vật liệu rỗng, ThemVrm không biểu cảm.
fn glb_cu(u: &UngDungXuong) -> Vec<u8> {
    let nv = u.nhan_vat_hien_tai().unwrap();
    let cd: Vec<ChuyenDong> = u.kho.get(&TangId::Dong).and_then(|k| k.du_lieu.chuyen_dong.as_deref().cloned()).into_iter().collect();
    let them = ThemVrm::default();
    let goi = GoiXuat { ten: &nv.ten, nhan_vat: nv, chuyen_dong: &cd, vat_lieu: &[], anh: &[], vrm: Some(&them), bieu_cam: None };
    use xuong_xuat::kieu::BoXuat;
    xuong_xuat::bo_glb::BoXuatGlb.xuat(&goi, &TuyChonXuat::default()).unwrap().byte
}

#[test]
fn ao_toc_vao_glb_vrm_doc_lai_duoc_va_co_bieu_cam() {
    let tm = thu("gop");
    let mut u = app(nv_arkit(), &tm);
    let n_than = u.nhan_vat_hien_tai().unwrap().dinh.len();
    let nhom_than = u.nhan_vat_hien_tai().unwrap().nhom_hieu_luc().len();
    gan_phu(&mut u, true);
    let glb = std::fs::read(u.xuat_dang(DangXuat::Glb).expect("xuất GLB")).unwrap();
    let j = json(&glb);
    let prim = j["meshes"][0]["primitives"].as_array().unwrap().len();
    assert_eq!(prim, nhom_than + 2, "thân + áo + tóc");
    assert!(j["materials"].as_array().unwrap().len() >= 3, "{}", j["materials"]);
    let doc = xuong_glb::kieu::doc(&glb).expect("xuong_glb đọc lại");
    // GLB gộp dùng chung một accessor POSITION cho mọi primitive → bộ đọc có thể nhân bản đỉnh: chỉ đòi ≥
    assert!(doc.nhan_vat.dinh.len() >= n_than + 8, "{} < {}", doc.nhan_vat.dinh.len(), n_than + 8);
    let vrm = std::fs::read(u.xuat_dang(DangXuat::Vrm).expect("xuất VRM")).unwrap();
    assert!(loi_vrm(&vrm).is_empty(), "{:?}", loi_vrm(&vrm));
    let j = json(&vrm);
    assert_eq!(j["meshes"][0]["primitives"].as_array().unwrap().len(), nhom_than + 2);
    let bc = &j["extensions"]["VRMC_vrm"]["expressions"];
    assert!(bc["preset"]["blink"].is_object() && bc["preset"]["aa"].is_object(), "{bc}");
    assert!(bc["custom"]["jawOpen"].is_object(), "{bc}");
    println!("[G6] glb {} B, vrm {} B, prim {prim}", glb.len(), vrm.len());
}

#[test]
fn thieu_da_van_xuat_nhu_cu_va_bao_luu_y() {
    let tm = thu("thieu_da");
    let mut u = app(nv_arkit(), &tm);
    let cu = glb_cu(&u);
    let khong_phu = std::fs::read(u.xuat_dang(DangXuat::Glb).unwrap()).unwrap();
    assert!(khong_phu == cu, "không tóc/áo: byte GLB phải trùng đường cũ");
    gan_phu(&mut u, false);
    let thieu = std::fs::read(u.xuat_dang(DangXuat::Glb).unwrap()).unwrap();
    assert!(thieu == cu, "lưới thiếu da bị bỏ qua: byte như cũ");
    u.xuat_nen.bat = true;
    u.bam_xuat(DangXuat::Glb);
    assert!(u.cho_xuat_nen_xong(HAN));
    let tb = u.thong_bao_xuat.clone().unwrap_or_default();
    assert!(tb.starts_with("đã xuất") && tb.contains("Lưu ý") && tb.contains("tóc") && tb.contains("áo"), "{tb}");
}

#[test]
fn hop_luu_huy_thi_khong_ghi_chon_thi_ghi_dung_cho() {
    std::env::set_var("XUONG_XEM_AN_CUA_SO", "1");
    std::env::remove_var("XUONG_HOP_TEP");
    let tm = thu("hop");
    let mut u = app(nv_arkit(), &tm.join("tu_dong"));
    u.hoi_duong = true;
    u.bam_xuat(DangXuat::Vrm);
    assert!(u.cho_xuat_nen_xong(HAN));
    assert_eq!(u.thong_bao_xuat.as_deref(), Some("Đã huỷ xuất"));
    assert!(!tm.join("tu_dong").exists(), "huỷ thì không được ghi gì");
    let dich = tm.join("chon").join("toi chon.vrm");
    std::fs::create_dir_all(dich.parent().unwrap()).unwrap();
    std::env::set_var("XUONG_HOP_TEP", &dich);
    gan_phu(&mut u, true);
    u.bam_xuat(DangXuat::Vrm);
    assert!(u.cho_xuat_nen_xong(HAN));
    std::env::remove_var("XUONG_HOP_TEP");
    let tb = u.thong_bao_xuat.clone().unwrap_or_default();
    assert!(tb.starts_with("Đã xuất: ") && tb.contains("toi chon.vrm") && (tb.contains(" KB)") || tb.contains(" MB)")), "{tb}");
    let byte = std::fs::read(&dich).expect("tệp ở đúng chỗ đã chọn");
    assert!(loi_vrm(&byte).is_empty(), "{:?}", loi_vrm(&byte));
    assert_eq!(json(&byte)["meshes"][0]["primitives"].as_array().unwrap().len(), u.nhan_vat_hien_tai().unwrap().nhom_hieu_luc().len() + 2);
}

/// Antonia thật + `bo_cong_so` + tóc đã chốt (cần dữ liệu dưới SP4_GOC và tầng G5 ghi `da_luoi`).
/// Ra: `kiem/anh_moi/giao_dien_2026-12-15/ra/antonia_ao_toc.{glb,vrm}`. Kiểm tay thêm: `cargo run -p xuong-kiem-vrm -- <tệp.vrm>`.
#[test]
#[ignore]
fn antonia_that_ao_toc_37_morph() {
    use xuong_app::xuat_cli::{dung_nguoi, nguon_ghep, xuat_byte, DangCli, NguonCli};
    let goc = xuong_app::ghep::goc_du_an();
    let npz = goc.join("newcharmorph").join("du_lieu").join("antonia_e.npz");
    let mut d = xuong_app::kieu::DuAn::default();
    d.do_mac.insert("bo_cong_so".into());
    d.toc = Some("voluminous_long_ponytail_with_bones".into());
    let nguoi = dung_nguoi(nguon_ghep(&NguonCli::Tep(npz), None).unwrap(), d).expect("dựng Antonia");
    let nv = &nguoi.nhan_vat;
    let loai: Vec<LoaiBe> = nv.nhom.iter().map(|g| g.loai).collect();
    assert!(loai.contains(&LoaiBe::Toc) && loai.contains(&LoaiBe::Vai), "thiếu tóc/áo trong nhân vật gộp: {loai:?}");
    let ra = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/giao_dien_2026-12-15/ra");
    std::fs::create_dir_all(&ra).unwrap();
    for (dang, duoi) in [(DangCli::Glb, "glb"), (DangCli::Vrm, "vrm")] {
        let kq = xuat_byte(dang, &nguoi, 0, None).unwrap();
        std::fs::write(ra.join(format!("antonia_ao_toc.{duoi}")), &kq.byte).unwrap();
        let j = json(&kq.byte);
        let ten = j["meshes"][0]["extras"]["targetNames"].as_array().map_or(0, |a| a.len());
        println!("[G6 Antonia] {duoi}: {:.1} MB, prim {}, morph {ten}, nhóm {loai:?}", kq.byte.len() as f64 / 1e6, j["meshes"][0]["primitives"].as_array().unwrap().len());
        assert!(ten >= 37, "morph {ten}");
        if duoi == "vrm" {
            assert!(loi_vrm(&kq.byte).is_empty(), "{:?}", loi_vrm(&kq.byte));
            assert!(j["extensions"]["VRMC_vrm"]["expressions"]["custom"].as_object().map_or(0, |o| o.len()) >= 37);
        }
    }
}
