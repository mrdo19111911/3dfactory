//! MAT-4.4 / MAT-7.3 trên dữ liệu thật (Antonia): giãn cạnh da khi há hàm và khi cúi đầu — chốt hồi quy của vòng
//! hạ mép mặt nạ xuống đáy cằm (người kiểm đợt 13: dồn trọng số thân sang hàm ở góc hàm → há 25° có 30 cạnh > 2×,
//! tệ nhất 4,74×; cúi 35° 118 cạnh > 2× vùng gáy/họng).
//! Phép đo như người kiểm (`kiem13_b1`): LBS (`b1::ma_tran_da`: head xoay quanh khớp đầu, cây con `jaw` xoay quanh
//! đầu xương `jaw`, xương thân khác đứng yên); tỉ số độ dài cạnh da sau/trước, chỉ cạnh có hai đỉnh trong vùng (hệ
//! đầu nghỉ): gáy/họng = y ∈ [menton − 40, viền môi dưới − 15] mm, |x| ≤ 70 mm, z < bản lề hàm; trước bản lề =
//! cùng dải y tới viền môi dưới, |x| ≤ khoé + 10 mm, z ≥ bản lề.
//! Ngưỡng = bản trước vòng đó (không tệ hơn): há 25° và 11,63°: 0 cạnh > 2× (gốc: 0 cạnh > 1,5×, tệ nhất 1,315×);
//! cúi 35° vùng gáy/họng ≤ 56 cạnh > 2×.
//! Bảng: `cargo test -p xuong-mat-xuong --release --test gian_ham_that -- --nocapture`.

#[allow(dead_code)]
mod chung;
mod nap_mat;

use glam::{Mat4, Quat};
use xuong_kieu::kieu::Vec3;
use xuong_mat_hinh::kieu::Ke;
use xuong_mat_xuong::b1::{ma_tran_da, TuTheB1, VaoB1};
use xuong_mat_xuong::bang_duong::dung_duong_mat;
use xuong_mat_xuong::be_mat::BeMat;
use xuong_mat_xuong::kieu::{ThamSoTrongSo, VaoTrongSo};
use xuong_mat_xuong::lop::{bang_lop, dung_lop};
use xuong_mat_xuong::mat_na::y_moi_duoi;
use xuong_mat_xuong::rigify::dung_rigify;
use xuong_mat_xuong::trong_so_mat::dung_trong_so;

/// Số cạnh > 2× vùng gáy/họng khi cúi 35° ở bản trước vòng hạ mép (người kiểm đợt 13, `k_b1_old.log`).
const CUI_GOC: usize = 56;

fn nghi_dau() -> Option<Mat4> {
    let v = xuong_vang::nap::nap("loi", "antonia_fk").expect("đọc antonia_fk")?;
    let ten = v.chuoi("vao.khung.ten").unwrap();
    let k = ten.iter().position(|t| t == "head").expect("head");
    let m = v.f64("vao.khung.nghi").unwrap();
    let a: Vec<f32> = m[k * 16..k * 16 + 16].iter().map(|&x| x as f32).collect();
    Some(Mat4::from_cols_slice(&a).transpose())
}

/// Tỉ số độ dài sau/trước của các cạnh có hai đầu trong vùng.
fn ti_so(vao: &VaoB1, tt: &TuTheB1, canh: &[(usize, usize)], trong: &[bool]) -> Vec<f32> {
    let (m, _) = ma_tran_da(vao, tt).expect("ma trận");
    let dat = |i: usize| {
        let (x, w) = vao.da.hang(i);
        x.iter().zip(w).fold(Vec3::ZERO, |s, (&b, &wb)| s + wb * m[b as usize].transform_point3(vao.dinh[i]))
    };
    canh.iter()
        .filter(|&&(a, b)| trong[a] && trong[b])
        .map(|&(a, b)| (dat(a) - dat(b)).length() / (vao.dinh[a] - vao.dinh[b]).length().max(1e-6))
        .collect()
}

fn in_dong(ten: &str, r: &[f32]) -> (usize, usize, f32) {
    let mx = r.iter().cloned().fold(0.0f32, f32::max);
    let (q15, q2) = (r.iter().filter(|&&v| v > 1.5).count(), r.iter().filter(|&&v| v > 2.0).count());
    println!("  {ten:<34} {:>5} cạnh: max {mx:.3}×, > 1,5×: {q15}, > 2×: {q2}", r.len());
    (q15, q2, mx)
}

#[test]
fn gian_ham_that() {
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
    let dau = du.ten_than.iter().position(|t| t == "head").unwrap();
    let vao = VaoB1 { dinh: nen, da: &dm.da, so_than: dm.so_than, dau, nghi_dau: nghi, xuong: &bo.xuong };

    let nghich = nghi.inverse();
    let hd: Vec<Vec3> = nen.iter().map(|&p| nghich.transform_point3(p)).collect();
    let moc = |t: &str| hd[du.moc.iter().find(|m| m.0 == t).unwrap_or_else(|| panic!("mốc {t}")).1 as usize];
    let (me, y_vien) = (moc("menton"), y_moi_duoi(&bo, &hd).expect("viền môi dưới"));
    let x_khoe = 0.5 * (moc("khoe_mieng_t").x.abs() + moc("khoe_mieng_p").x.abs());
    let z_bl = bo.xuong.iter().find(|x| x.ten == "jaw").map(|x| nghich.transform_point3(x.dau.vi_tri(nen)).z).expect("xương jaw");
    let gay: Vec<bool> = hd.iter().map(|p| p.y >= me.y - 0.04 && p.y <= y_vien - 0.015 && p.x.abs() <= 0.07 && p.z < z_bl).collect();
    let truoc: Vec<bool> = hd.iter().map(|p| p.y >= me.y - 0.04 && p.y <= y_vien && p.x.abs() <= x_khoe + 0.01 && p.z >= z_bl).collect();
    let mut canh: Vec<(usize, usize)> = du.tam_da.iter().flat_map(|t| (0..3).map(move |k| (t[k].min(t[(k + 1) % 3]) as usize, t[k].max(t[(k + 1) % 3]) as usize))).collect();
    canh.sort_unstable();
    canh.dedup();

    let mut qua = 0usize;
    for g in [11.63f32, 25.0] {
        let tt = TuTheB1 { ten: format!("há {g}°"), xoay_dau: Quat::IDENTITY, goc_ham: g.to_radians() };
        println!("há hàm {g}° (đầu đứng yên):");
        let (_, a, _) = in_dong("gáy/họng sau bản lề", &ti_so(&vao, &tt, &canh, &gay));
        let (_, b, _) = in_dong("cằm → viền môi, trước bản lề", &ti_so(&vao, &tt, &canh, &truoc));
        qua += a + b;
    }
    let cui = TuTheB1 { ten: "cúi 35°".into(), xoay_dau: Quat::from_rotation_x(35f32.to_radians()), goc_ham: 0.0 };
    println!("cúi 35° (hàm 0):");
    let (_, c, _) = in_dong("gáy/họng sau bản lề", &ti_so(&vao, &cui, &canh, &gay));
    assert!(qua == 0, "há hàm: {qua} cạnh giãn > 2× (gốc 0)");
    assert!(c <= CUI_GOC, "cúi 35°: {c} cạnh > 2× vùng gáy/họng (gốc {CUI_GOC})");
}
