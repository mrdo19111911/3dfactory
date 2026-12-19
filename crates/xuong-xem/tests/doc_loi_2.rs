//! Test tái hiện lỗi đọc GLB (XEM-0.4): lỗi 3 (accessor thưa không được kiểm) và lỗi 4 (gộp nhầm nút gạt không tên).
mod glb_tu_dung;

use glam::Vec3;
use glb_tu_dung::{byte_f32, doc_byte, doc_khong_panic, min_max, Dung};
use std::time::{Duration, Instant};

const TAM_GIAC: [f32; 9] = [0., 0., 0., 1., 0., 0., 0., 1., 0.];

/// Accessor VEC3 không có bufferView, có phần thưa: chỉ số u16 `chi_so`, giá trị `gia_tri`.
/// `lech_gia_tri` = byteOffset của phần giá trị (cố ý làm tràn), `count_thua` ghi đè số phần tử thưa.
fn thua(d: &mut Dung, count: usize, chi_so: &[u16], gia_tri: &[f32], lech_gia_tri: usize, count_thua: usize) -> usize {
    let b: Vec<u8> = chi_so.iter().flat_map(|x| x.to_le_bytes()).collect();
    let vi = d.view(&b);
    let vv = d.view(&byte_f32(gia_tri));
    let mm = min_max(&[0., 0., 0., 1., 1., 1.]);
    d.acc_tho(format!(
        r#"{{"componentType":5126,"count":{count},"type":"VEC3"{mm},"sparse":{{"count":{count_thua},
"indices":{{"bufferView":{vi},"componentType":5123}},"values":{{"bufferView":{vv},"byteOffset":{lech_gia_tri}}}}}}}"#
    ))
}

/// Một lưới, POSITION là `vt`, một nút gạt tên "cuoi" là `gat`.
fn glb_mot_luoi(d: &Dung, vt: usize, gat: usize) -> Vec<u8> {
    d.glb(&format!(
        r#""scene":0,"scenes":[{{"nodes":[0]}}],"nodes":[{{"mesh":0}}],
"meshes":[{{"extras":{{"targetNames":["cuoi"]}},"primitives":[{{"attributes":{{"POSITION":{vt}}},"targets":[{{"POSITION":{gat}}}]}}]}}]"#
    ))
}

#[test]
fn loi3_thua_dung_doc_duoc() {
    let mut d = Dung::default();
    // Vị trí: nền 0, thưa đặt đỉnh 1 = (1,0,0), đỉnh 2 = (0,1,0). Nút gạt: thưa đặt đỉnh 2 += (0,0.5,0).
    let vt = thua(&mut d, 3, &[1, 2], &[1., 0., 0., 0., 1., 0.], 0, 2);
    let gat = thua(&mut d, 3, &[2], &[0., 0.5, 0.], 0, 1);
    let nv = doc_byte("loi3_dung", &glb_mot_luoi(&d, vt, gat)).expect("đọc được file thưa đúng");
    assert_eq!(nv.dinh, vec![Vec3::ZERO, Vec3::X, Vec3::Y]);
    assert_eq!(nv.hinh.len(), 1);
    assert_eq!((nv.hinh[0].chi_so.clone(), nv.hinh[0].delta.clone()), (vec![2], vec![Vec3::new(0., 0.5, 0.)]));
}

#[test]
fn loi3_thua_hong_tra_loi_khong_panic() {
    // (tên, chỉ số thưa, byteOffset phần giá trị, count thưa) — mỗi bộ hỏng một kiểu.
    let hong: [(&str, &[u16], usize, usize); 3] = [
        ("tran_gia_tri", &[2], 8, 1),   // giá trị đọc từ byte 8 của view 12 byte → tràn
        ("chi_so_vuot", &[1, 7], 0, 2), // chỉ số 7 ≥ count 3
        ("count_0", &[2], 0, 0),        // count thưa = 0
    ];
    for (ten, cs, lech, so) in hong {
        let mut d = Dung::default();
        let vt = d.vi_tri(&TAM_GIAC);
        let gt: Vec<f32> = cs.iter().flat_map(|_| [0.0f32, 0.5, 0.0]).collect();
        let gat = thua(&mut d, 3, cs, &gt, lech, so);
        let kq = doc_khong_panic(ten, &glb_mot_luoi(&d, vt, gat)).unwrap_or_else(|_| panic!("{ten}: panic"));
        let e = kq.err().unwrap_or_else(|| panic!("{ten}: phải trả Err"));
        println!("[loi3] {ten}: {e}");
        assert!(e.contains("thưa"), "{ten}: thông báo chưa rõ: {e}");
    }
}

#[test]
fn loi3_khong_view_khong_thua_la_0() {
    let mut d = Dung::default();
    let vt = d.vi_tri(&TAM_GIAC);
    let mm = min_max(&[0.; 3]);
    let rong = d.acc_tho(format!(r#"{{"componentType":5126,"count":3,"type":"VEC3"{mm}}}"#));
    let vt2 = d.acc_tho(format!(r#"{{"componentType":5126,"count":3,"type":"VEC3"{mm}}}"#));
    let than = format!(
        r#""scene":0,"scenes":[{{"nodes":[0]}}],"nodes":[{{"mesh":0}}],
"meshes":[{{"primitives":[{{"attributes":{{"POSITION":{vt}}},"targets":[{{"POSITION":{rong}}}]}},
{{"attributes":{{"POSITION":{vt2}}}}}]}}]"#
    );
    let nv = doc_byte("loi3_rong", &d.glb(&than)).expect("accessor không view, không thưa = toàn 0");
    assert_eq!(nv.dinh.len(), 6);
    assert!(nv.dinh[3..].iter().all(|v| *v == Vec3::ZERO));
    assert!(nv.hinh[0].chi_so.is_empty(), "nút gạt toàn 0 không có delta nào");
    // count khổng lồ mà không có dữ liệu: Err ngay, không cấp phát.
    let mut d = Dung::default();
    let vt = d.vi_tri(&TAM_GIAC);
    let mm = min_max(&[0.; 3]);
    let lon = d.acc_tho(format!(r#"{{"componentType":5126,"count":4000000000,"type":"VEC3"{mm}}}"#));
    let t0 = Instant::now();
    let kq = doc_khong_panic("loi3_lon", &glb_mot_luoi(&d, vt, lon)).expect("không panic");
    assert!(kq.is_err() && t0.elapsed() < Duration::from_secs(1), "{:?}", kq.err());
}

/// Hai lưới, mỗi lưới một nút gạt; nút 2 dùng lại lưới 0. `ten` = tên nút gạt (None = không tên).
fn glb_hai_luoi(ten: Option<&str>) -> Vec<u8> {
    let mut d = Dung::default();
    let vt = d.vi_tri(&TAM_GIAC);
    let gat = d.vi_tri(&[0., 0., 0., 0., 0.5, 0., 0., 0., 0.]);
    let extras = ten.map_or(String::new(), |t| format!(r#""extras":{{"targetNames":["{t}"]}},"#));
    let luoi = format!(r#"{{{extras}"primitives":[{{"attributes":{{"POSITION":{vt}}},"targets":[{{"POSITION":{gat}}}]}}]}}"#);
    d.glb(&format!(
        r#""scene":0,"scenes":[{{"nodes":[0,1,2]}}],"nodes":[{{"mesh":0}},{{"mesh":1}},{{"mesh":0}}],
"meshes":[{luoi},{luoi}]"#
    ))
}

#[test]
fn loi4_nut_gat_khong_ten_khong_gop_giua_cac_luoi() {
    let nv = doc_byte("loi4_khong_ten", &glb_hai_luoi(None)).expect("đọc được");
    let ten: Vec<&str> = nv.hinh.iter().map(|h| h.ten.as_str()).collect();
    println!("[loi4] tên mặc định: {ten:?}");
    assert_eq!(nv.hinh.len(), 2, "hai lưới khác nhau → hai thanh trượt: {ten:?}");
    assert_ne!(ten[0], ten[1]);
    // Lưới 0 được hai nút dùng → thanh của nó có 2 đỉnh (đỉnh 1 của nút 0 và của nút 2).
    assert_eq!(nv.hinh[0].chi_so, vec![1, 7]);
    assert_eq!(nv.hinh[1].chi_so, vec![4]);
}

#[test]
fn loi4_nut_gat_cung_ten_van_gop() {
    let nv = doc_byte("loi4_cung_ten", &glb_hai_luoi(Some("cuoi"))).expect("đọc được");
    assert_eq!(nv.hinh.len(), 1, "cùng tên ở nhiều lưới → một thanh trượt (chủ ý)");
    assert_eq!(nv.hinh[0].ten, "cuoi");
    assert_eq!(nv.hinh[0].chi_so, vec![1, 4, 7]);
}
