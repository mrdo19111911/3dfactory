//! MAT-7.3 luật chặn B1 trên dữ liệu thật (Antonia): xương MAT-4.3 + trọng số MAT-4.4 (dựng ở lưới nghỉ), LBS
//! `xuong_mat_xuong::b1` khi xoay đầu × há hàm.
//! Tiêu chí (04_mat.md MAT-7.3): cúi 35°, ngửa 30°, nghiêng 20°, xoay 45°, mỗi tư thế × jawOpen {0; 0,5}: đỉnh
//! môi–cằm lệch khỏi biến đổi cứng head∘ham ≤ 0,05 mm; đỉnh có trọng số cổ thấp hơn VIỀN môi dưới ≥ 15 mm, đo
//! trong hệ đầu ở tư thế nghỉ.
//! CÁCH CHẤM DÙNG TẠM (lời tiêu chuẩn không ghi):
//! - jawOpen 0,5 = hàm quay 12,5° = 0,5 × giới hạn cứng 25° (MAT-5.7): góc há thật ở jawOpen = 1 ≤ 25° nên đây là
//!   cận trên (lệch LBS tăng theo góc). In thêm hàm 15° một mình (số tham chiếu của người kiểm MAT-4.4).
//! - "Đỉnh môi–cằm" = đỉnh da vùng đầu, trong hệ đầu nghỉ: y từ mốc `menton` tới viền môi dưới (`y_moi_duoi` =
//!   điểm thấp nhất của xương `lip.B*`/`moi.ngoai.*`), |x| ≤ trung bình |x| hai mốc khoé miệng; KHÔNG điều kiện z ≥ z menton, chỉ z ≥ z bản lề hàm (đầu xương `jaw`): gồm cả mặt
//!   dưới cằm tới menton (quyết 2026-12-11 lần 2, người dùng).
//! - In thêm (không chấm): tập 118 đỉnh của người kiểm (|x| < 30 mm, z > 20 mm, menton → sublabiale) và da trên
//!   viền môi dưới − 15 mm ở há 0 (phải đi cứng theo đầu).
//! Bảng: `cargo test -p xuong-mat-xuong --release --test b1 -- --nocapture`.

#[allow(dead_code)]
mod chung;
mod nap_mat;

use glam::{Mat4, Quat};
use xuong_kieu::kieu::Vec3;
use xuong_mat_hinh::kieu::Ke;
use xuong_mat_xuong::b1::{lech_cung, p95_max, tu_the_chuan, y_co_cao_nhat, TuTheB1, VaoB1};
use xuong_mat_xuong::bang_duong::dung_duong_mat;
use xuong_mat_xuong::be_mat::BeMat;
use xuong_mat_xuong::kieu::{ThamSoTrongSo, VaoTrongSo};
use xuong_mat_xuong::lop::{bang_lop, dung_lop};
use xuong_mat_xuong::mat_na::y_moi_duoi;
use xuong_mat_xuong::rigify::dung_rigify;
use xuong_mat_xuong::trong_so_mat::dung_trong_so;

const NGUONG_LECH: f32 = 5e-5;
const B1: f32 = 0.015;

/// Ma trận nghỉ thế giới của `head` (antonia_fk `vao.khung.nghi`, hàng-trước → glam cột-trước).
fn nghi_dau() -> Option<Mat4> {
    let v = xuong_vang::nap::nap("loi", "antonia_fk").expect("đọc antonia_fk")?;
    let ten = v.chuoi("vao.khung.ten").unwrap();
    let k = ten.iter().position(|t| t == "head").expect("head");
    let m = v.f64("vao.khung.nghi").unwrap();
    let a: Vec<f32> = m[k * 16..k * 16 + 16].iter().map(|&x| x as f32).collect();
    Some(Mat4::from_cols_slice(&a).transpose())
}

fn in_dong(ten: &str, l: &[f32]) -> f32 {
    let (p, m) = p95_max(l);
    let qua = l.iter().filter(|&&x| x > NGUONG_LECH).count();
    println!("  {ten:<26} {:>4} đỉnh: p95 {:>7.3} max {:>7.3} mm, > 0,05 mm: {qua}", l.len(), p * 1e3, m * 1e3);
    m
}

#[test]
fn b1_that() {
    let (Some(du), Some(nghi)) = (nap_mat::nap(), nghi_dau()) else { return };
    let nen = &du.dang[0];
    let n = nen.len();
    let be = BeMat::moi(nen, &du.tam_da).unwrap();
    let duong = dung_duong_mat(&be, &du.moc).expect("16 đường");
    let rig = dung_rigify(&du.nguon.khop, &du.nguon.nhom).expect("rigify");
    let bo = dung_lop(&be, &duong, &rig.xuong, &bang_lop()).expect("lớp xương");
    let ke = Ke::tu_tam(&du.tam_da, n);
    let y_moi = y_moi_duoi(&bo, nen).expect("xương môi");
    let vao_ts = VaoTrongSo { dinh: nen, ke_da: &ke, bo: &bo, nhom: &du.nguon.nhom, da_than: &du.da_than, ten_than: &du.ten_than, y_moi_duoi: y_moi, manh: &du.manh };
    let dm = dung_trong_so(&vao_ts, &ThamSoTrongSo::default()).expect("trọng số");
    let (dau, co) = (du.ten_than.iter().position(|t| t == "head").unwrap(), du.ten_than.iter().position(|t| t == "neck").unwrap());
    let vao = VaoB1 { dinh: nen, da: &dm.da, so_than: dm.so_than, dau, nghi_dau: nghi, xuong: &bo.xuong };

    // Hệ đầu nghỉ: mọi đỉnh + mốc.
    let nghich = nghi.inverse();
    let hd: Vec<Vec3> = nen.iter().map(|&p| nghich.transform_point3(p)).collect();
    let moc = |t: &str| hd[du.moc.iter().find(|m| m.0 == t).unwrap_or_else(|| panic!("mốc {t}")).1 as usize];
    let y_vien = y_moi_duoi(&bo, &hd).expect("viền môi dưới (hệ đầu)");
    let (me, sl) = (moc("menton"), moc("sublabiale"));
    let x_khoe = 0.5 * (moc("khoe_mieng_t").x.abs() + moc("khoe_mieng_p").x.abs());
    // Bản lề hàm (đầu xương `jaw`): đỉnh sau bản lề không đi theo hàm (chẩm, gáy) nên không thuộc môi–cằm; từ bản lề
    // về trước là cả thân hàm: mặt trước cằm, mặt dưới cằm tới đường viền hàm.
    let z_ban_le = bo.xuong.iter().find(|x| x.ten == "jaw").map(|x| nghich.transform_point3(x.dau.vi_tri(nen)).z).expect("xương jaw");
    let mut la_da = vec![false; n];
    du.tam_da.iter().flatten().for_each(|&i| la_da[i as usize] = true);
    let vung: Vec<bool> = (0..n).map(|i| du.da_than.hang(i).0.iter().any(|&b| b as usize == dau || b as usize == co)).collect();
    let chon = |f: &dyn Fn(Vec3, Vec3) -> bool| -> Vec<u32> { (0..n).filter(|&i| la_da[i] && vung[i] && f(hd[i], nen[i])).map(|i| i as u32).collect() };
    let mc = chon(&|p, _| p.y >= me.y && p.y <= y_vien && p.x.abs() <= x_khoe && p.z >= z_ban_le);
    let kiem = chon(&|_, w| w.x.abs() < 0.03 && w.z > 0.02 && w.y >= nen[du.moc.iter().find(|m| m.0 == "menton").unwrap().1 as usize].y && w.y <= nen[du.moc.iter().find(|m| m.0 == "sublabiale").unwrap().1 as usize].y);
    let tren = chon(&|p, _| p.y >= y_vien - B1);
    println!("hệ đầu nghỉ: viền môi dưới y {:.2} mm, sublabiale {:.2}, menton {:.2}; |x| khoé {:.1} mm", y_vien * 1e3, sl.y * 1e3, me.y * 1e3, x_khoe * 1e3);
    println!("tập môi–cằm {} đỉnh (chấm); tập người kiểm {} đỉnh; da trên viền − 15 mm {} đỉnh", mc.len(), kiem.len(), tren.len());
    assert!(mc.len() > 50, "tập môi–cằm quá nhỏ");

    // 1. Lệch khỏi head∘ham ở mọi tư thế chuẩn (+ hàm 15° một mình, tham chiếu).
    let mut tt = tu_the_chuan(12.5f32.to_radians());
    tt.push(TuTheB1 { ten: "chỉ hàm 15° (tham chiếu)".into(), xoay_dau: Quat::IDENTITY, goc_ham: 15f32.to_radians() });
    let mut te = 0.0f32;
    for t in &tt {
        println!("{}:", t.ten);
        let m = in_dong("môi–cằm (chấm)", &lech_cung(&vao, t, &mc).unwrap());
        in_dong("người kiểm 118", &lech_cung(&vao, t, &kiem).unwrap());
        if t.goc_ham == 0.0 {
            in_dong("da trên viền − 15 mm", &lech_cung(&vao, t, &tren).unwrap());
        }
        if !t.ten.contains("tham chiếu") {
            te = te.max(m);
        }
    }

    // 2. Đỉnh có trọng số cổ thấp hơn viền môi dưới ≥ 15 mm (hệ đầu nghỉ).
    let y_co = y_co_cao_nhat(&vao, co).expect("có đỉnh nghe cổ");
    println!("đỉnh có cổ cao nhất: viền môi dưới − {:.2} mm (≥ 15)", (y_vien - y_co) * 1e3);
    println!("TỆ NHẤT môi–cằm qua 12 tư thế: {:.3} mm (≤ 0,05)", te * 1e3);
    println!("DO b1_moi_cam_te_nhat_mm={:.4} mm", te * 1e3);
    println!("DO b1_co_cach_vien_moi_mm={:.3} mm", (y_vien - y_co) * 1e3);
    println!("DO b1_so_dinh_moi_cam={} dinh", mc.len());
    assert!(y_vien - y_co >= B1, "cổ quá cao");
    assert!(te <= NGUONG_LECH, "B1: môi–cằm lệch {:.3} mm > 0,05", te * 1e3);
}
