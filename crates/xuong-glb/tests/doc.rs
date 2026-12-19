//! Các ca của `xuong-xem/tests/doc.rs` chuyển sang API mới (`xuong_glb::kieu::doc/doc_tep` → `KetQuaDoc`)
//! + ba GLB giả của `gia.rs`. File thật thiếu → in "bỏ qua".
mod chung_doc;
use chung_doc::{gan_don_vi, kiem_chung, Dung};
use glam::{Mat4, Vec3};
use std::path::Path;
use xuong_glb::gia;
use xuong_glb::kieu::{doc, doc_tep, LoiGlb};

const NGUOI: &str = "D:/single-person-v4/xuong/luong/ra/nguoi_khung/nguoi_khung.glb";
const ONG: &str = "D:/single-person-v4/viewer/song/thu_b.glb";

#[test]
fn nguoi_khung_that() {
    if !Path::new(NGUOI).exists() {
        println!("bỏ qua: không có {NGUOI}");
        return;
    }
    let kq = doc_tep(Path::new(NGUOI)).expect("đọc được nguoi_khung.glb");
    let nv = &kq.nhan_vat;
    assert_eq!((nv.ten.as_str(), nv.dinh.len(), nv.tam.len()), ("nguoi_khung", 36030, 71980));
    assert!(nv.khung.so_xuong() >= 54, "số xương = {}", nv.khung.so_xuong());
    let da = nv.da.as_ref().unwrap();
    assert!(da.nhieu_nhat() > 4 && da.nhieu_nhat() <= 8, "nhieu_nhat = {}", da.nhieu_nhat());
    assert_eq!(nv.hinh.len(), 24);
    assert!(nv.hinh.iter().any(|h| h.ten == "eyeBlinkLeft"));
    assert!(nv.hinh.iter().all(|h| !h.chi_so.is_empty()));
    assert_eq!(kq.hoat_anh.len(), 1);
    let a = &kq.hoat_anh[0];
    assert_eq!((a.ten.as_str(), a.so_khung), ("di_bo", 32));
    assert!((a.fps - 30.0).abs() < 1e-3 && !a.kenh.is_empty());
    kiem_chung(nv, &kq.hoat_anh);
    for b in 0..nv.khung.so_xuong() {
        assert!(gan_don_vi(nv.khung.xuong[b].nghi * nv.khung.nghich_gan_cua(b), 1e-4), "xương {b}: nghỉ × IBM ≠ I");
    }
    println!("nguoi_khung: {} xương, {} cảnh báo: {:?}", nv.khung.so_xuong(), kq.canh_bao.len(), kq.canh_bao);
}

#[test]
fn ong_nho_that() {
    if !Path::new(ONG).exists() {
        println!("bỏ qua: không có {ONG}");
        return;
    }
    let kq = doc_tep(Path::new(ONG)).expect("đọc được thu_b.glb");
    assert_eq!(kq.nhan_vat.khung.so_xuong(), 4);
    assert!(!kq.nhan_vat.dinh.is_empty() && !kq.nhan_vat.tam.is_empty());
    kiem_chung(&kq.nhan_vat, &kq.hoat_anh);
}

#[test]
fn tep_khong_ton_tai_tra_loi() {
    let e = doc_tep(Path::new("khong_co_tep_nay.glb")).unwrap_err();
    assert!(matches!(&e, LoiGlb::Doc(m) if m.contains("không mở được")), "{e}");
}

/// GLB tối thiểu: 1 tam giác, nút gốc không-joint dời (1,0,0), skin liệt kê CON trước CHA,
/// 2 bộ JOINTS/WEIGHTS chưa chuẩn hoá, 1 nút gạt có tên, 1 hoạt ảnh 3 mốc cách 0,5 giây.
fn dung_glb() -> Vec<u8> {
    let mut d = Dung::default();
    let vt = d.f32(&[0., 0., 0., 1., 0., 0., 0., 1., 0.], 3, "VEC3", r#","min":[0,0,0],"max":[1,1,0]"#);
    let cs = d.them(&[0, 0, 1, 0, 2, 0], 3, 5123, "SCALAR", "");
    let j0 = d.them(&[0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0], 3, 5121, "VEC4", "");
    let w0 = d.f32(&[2., 2., 0., 0., 1., 0., 0., 0., 1., 0., 0., 0.], 4, "VEC4", "");
    let j1 = d.them(&[0; 12], 3, 5121, "VEC4", "");
    let w1 = d.f32(&[0., 0., 0., 0., 1., 0., 0., 0., 0., 0., 0., 0.], 4, "VEC4", "");
    let gat = d.f32(&[0., 0., 0., 0., 0.5, 0., 0., 0., 0.], 3, "VEC3", r#","min":[0,0,0],"max":[0,0.5,0]"#);
    let mut ibm = Vec::new();
    for t in [[-1.0f32, -3.0, 0.0], [-1.0, -2.0, 0.0]] {
        ibm.extend_from_slice(&Mat4::from_translation(Vec3::from_array(t)).to_cols_array());
    }
    let ibm = d.f32(&ibm, 16, "MAT4", "");
    let moc = d.f32(&[0.0, 0.5, 1.0], 1, "SCALAR", r#","min":[0],"max":[1]"#);
    let con = d.f32(&[0., 1., 0., 0., 2., 0., 0., 1., 0.], 3, "VEC3", "");
    let cha = d.f32(&[0., 2., 0., 0., 2., 0., 0., 4., 0.], 3, "VEC3", "");
    d.glb(&format!(
        r#""scene":0,"scenes":[{{"nodes":[0,3]}}],
"nodes":[{{"name":"goc","translation":[1,0,0],"children":[2]}},{{"name":"con","translation":[0,1,0]}},
{{"name":"cha","translation":[0,2,0],"children":[1]}},{{"name":"luoi","mesh":0,"skin":0}}],
"skins":[{{"joints":[1,2],"inverseBindMatrices":{ibm}}}],
"meshes":[{{"extras":{{"targetNames":["cuoi"]}},"primitives":[{{"indices":{cs},
"attributes":{{"POSITION":{vt},"JOINTS_0":{j0},"WEIGHTS_0":{w0},"JOINTS_1":{j1},"WEIGHTS_1":{w1}}},
"targets":[{{"POSITION":{gat}}}]}}]}}],
"animations":[{{"name":"thu","samplers":[{{"input":{moc},"output":{con}}},{{"input":{moc},"output":{cha}}}],
"channels":[{{"sampler":0,"target":{{"node":1,"path":"translation"}}}},
{{"sampler":1,"target":{{"node":2,"path":"translation"}}}}]}}]"#
    ))
}

#[test]
fn glb_tu_dung() {
    let kq = doc(&dung_glb()).expect("đọc được GLB tự dựng");
    let nv = &kq.nhan_vat;
    kiem_chung(nv, &kq.hoat_anh);
    assert_eq!((nv.dinh.len(), nv.tam.len()), (3, 1));
    // Skin liệt kê con trước cha → xếp lại; `nghi` là ma trận THẾ GIỚI (đã gồm nút gốc không-joint).
    let x = &nv.khung.xuong;
    assert_eq!((x[0].ten.as_str(), x[0].cha, x[1].ten.as_str(), x[1].cha), ("cha", None, "con", Some(0)));
    assert!(nv.khung.dau(0).abs_diff_eq(Vec3::new(1.0, 2.0, 0.0), 1e-6));
    assert!(nv.khung.dau(1).abs_diff_eq(Vec3::new(1.0, 3.0, 0.0), 1e-6));
    assert!((x[0].dai - 1.0).abs() < 1e-6);
    for b in 0..2 {
        assert!(gan_don_vi(x[b].nghi * nv.khung.nghich_gan_cua(b), 1e-6));
    }
    // Da: đỉnh 0 chia đôi (2,2 → 0,5; 0,5), đỉnh 1 gom hai bộ, đỉnh 2 một xương "con" (chỉ số mới 1).
    let da = nv.da.as_ref().unwrap();
    assert_eq!(da.con_tro, vec![0, 2, 4, 5]);
    assert_eq!(da.xuong, vec![1, 0, 0, 1, 1]);
    assert!(da.trong_so.iter().zip([0.5, 0.5, 0.5, 0.5, 1.0]).all(|(a, b)| (a - b).abs() < 1e-6));
    assert_eq!(nv.hinh.len(), 1);
    assert_eq!((nv.hinh[0].ten.as_str(), &nv.hinh[0].chi_so[..]), ("cuoi", &[1u32][..]));
    assert_eq!(nv.hinh[0].delta, vec![Vec3::new(0.0, 0.5, 0.0)]);
    // Hoạt ảnh: mốc đều 0,5 s → 2 fps, 3 khung.
    let a = &kq.hoat_anh[0];
    assert_eq!((a.ten.as_str(), a.fps, a.so_khung, a.kenh.len()), ("thu", 2.0, 3, 2));
    let (cha, con) = (&a.kenh[0], &a.kenh[1]);
    assert_eq!((cha.xuong, con.xuong), (0, 1));
    assert_eq!(con.t.as_ref().unwrap()[1], Vec3::new(0.0, 2.0, 0.0));
    assert!(con.r.is_none() && con.s.is_none());
    // "cha" có tổ tiên không-joint → giá trị đã nhân dời (1,0,0), đủ cả t/r/s.
    assert!(cha.t.as_ref().unwrap()[2].abs_diff_eq(Vec3::new(1.0, 4.0, 0.0), 1e-6));
    assert!(cha.r.is_some() && cha.s.is_some());
}

#[test]
fn ba_glb_gia() {
    let kq = doc(&gia::glb_tam_giac()).expect("tam giác");
    let nv = &kq.nhan_vat;
    assert_eq!(nv.dinh, vec![Vec3::ZERO, Vec3::X, Vec3::Y]);
    assert_eq!((nv.tam.clone(), nv.khung.so_xuong(), nv.da.is_none(), nv.nhom.len()), (vec![[0, 1, 2]], 0, true, 1));
    assert!(nv.uv.is_none() && nv.phap.is_none() && kq.hoat_anh.is_empty());

    let kq = doc(&gia::glb_da_hai_xuong()).expect("da hai xương");
    let nv = &kq.nhan_vat;
    kiem_chung(nv, &kq.hoat_anh);
    let dinh: Vec<Vec3> = gia::DINH_DA.chunks(3).map(Vec3::from_slice).collect();
    assert_eq!((nv.dinh.clone(), nv.tam.clone()), (dinh, vec![[0, 1, 2], [2, 1, 3]]));
    let ten: Vec<&str> = nv.khung.xuong.iter().map(|x| x.ten.as_str()).collect();
    assert_eq!((ten, nv.khung.xuong[1].cha), (vec!["goc", "con"], Some(0)));
    assert!(nv.khung.dau(1).abs_diff_eq(Vec3::Y, 1e-7));
    assert_eq!(nv.khung.nghich_gan_cua(1), Mat4::from_translation(-Vec3::Y));
    let da = nv.da.as_ref().unwrap();
    assert_eq!((&da.con_tro[..], &da.xuong[..]), (&[0u32, 1, 2, 4, 6][..], &[0u32, 0, 0, 1, 0, 1][..]));
    assert_eq!(da.trong_so, vec![1.0, 1.0, 0.5, 0.5, 0.5, 0.5]);

    let kq = doc(&gia::glb_hinh_bien_dang()).expect("nút gạt");
    let h = &kq.nhan_vat.hinh;
    assert_eq!(h.len(), 1);
    assert_eq!((h[0].ten.as_str(), &h[0].chi_so[..], &h[0].delta[..]), ("phong", &[2u32][..], &[Vec3::new(0.0, 0.0, 0.5)][..]));
}
