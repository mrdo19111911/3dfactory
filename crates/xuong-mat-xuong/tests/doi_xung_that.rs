//! MAT-4.4 (lượt sửa) trên dữ liệu thật Antonia: (1) trọng số đối xứng L/R; (2) bù phân tán không chạm vùng
//! môi–hàm và gương nhau; (3) hàm quay 15°: cạnh da quanh miệng không giãn quá ngưỡng. Đỉnh gương và xương gương
//! dùng `doi_xung` (ghép hình học, đã có unit test riêng); trọng số so sánh tự cộng.
//! Bảng: `cargo test -p xuong-mat-xuong --release --test doi_xung_that -- --nocapture`.

#[allow(dead_code)]
mod chung;
mod nap_mat;

use glam::{Mat4, Quat};
use std::collections::{HashMap, HashSet};
use xuong_kieu::kieu::{Da, Vec3};
use xuong_mat_hinh::kieu::Ke;
use xuong_mat_xuong::bang_duong::dung_duong_mat;
use xuong_mat_xuong::be_mat::BeMat;
use xuong_mat_xuong::doi_xung::{guong_dinh, guong_xuong, DUNG_SAI_DINH, DUNG_SAI_XUONG, KHONG_GUONG};
use xuong_mat_xuong::kieu::{ThamSoTrongSo, VaoTrongSo, KHONG_CHA};
use xuong_mat_xuong::lop::{bang_lop, dung_lop};
use xuong_mat_xuong::mat_na::y_moi_duoi;
use xuong_mat_xuong::rigify::dung_rigify;
use xuong_mat_xuong::trong_so_mat::dung_trong_so;

/// Nửa tổng |chênh| giữa hàng i và hàng gương j (xương mặt đổi theo `gx`, xương thân giữ — da thân đối xứng tên).
fn tv_guong(da: &Da, i: usize, j: usize, gx: &[u32], so_than: usize) -> f64 {
    let mut m: HashMap<usize, f64> = HashMap::new();
    let (x, w) = da.hang(i);
    x.iter().zip(w).for_each(|(&b, &v)| *m.entry(b as usize).or_default() += v as f64);
    let (x, w) = da.hang(j);
    for (&b, &v) in x.iter().zip(w) {
        let b = b as usize;
        *m.entry(if b < so_than { b } else { so_than + gx[b - so_than] as usize }).or_default() -= v as f64;
    }
    0.5 * m.values().map(|v| v.abs()).sum::<f64>()
}

fn pct(v: &[f64], p: f64) -> f64 {
    let mut v = v.to_vec();
    v.sort_by(f64::total_cmp);
    v.get(((v.len().max(1) - 1) as f64 * p) as usize).copied().unwrap_or(0.0)
}

#[test]
fn doi_xung_that() {
    let Some(du) = nap_mat::nap() else { return };
    let nen = &du.dang[0];
    let n = nen.len();
    let be = BeMat::moi(nen, &du.tam_da).unwrap();
    let duong = dung_duong_mat(&be, &du.moc).expect("16 đường");
    let rig = dung_rigify(&du.nguon.khop, &du.nguon.nhom).expect("rigify");
    let bo = dung_lop(&be, &duong, &rig.xuong, &bang_lop()).expect("lớp xương");
    let ke = Ke::tu_tam(&du.tam_da, n);
    let vao = VaoTrongSo { dinh: nen, ke_da: &ke, bo: &bo, nhom: &du.nguon.nhom, da_than: &du.da_than, ten_than: &du.ten_than, y_moi_duoi: y_moi_duoi(&bo, nen).unwrap(), manh: &du.manh };
    let ts = ThamSoTrongSo::default();
    let r = dung_trong_so(&vao, &ts).unwrap();
    let r0 = dung_trong_so(&vao, &ThamSoTrongSo { mat_muc_tieu: 1.0, ..ts }).unwrap();
    let st = du.ten_than.len();
    let mut la_da = vec![false; n];
    du.tam_da.iter().flatten().for_each(|&i| la_da[i as usize] = true);

    // 1. Đối xứng: mọi xương mặt có gương; da mặt (m = 1) có đỉnh gương.
    let (gd, gx) = (guong_dinh(nen, DUNG_SAI_DINH), guong_xuong(&bo.xuong, nen, DUNG_SAI_XUONG));
    let khong: Vec<&str> = (0..gx.len()).filter(|&b| gx[b] == KHONG_GUONG).map(|b| bo.xuong[b].ten.as_str()).collect();
    assert!(khong.is_empty(), "xương không gương: {khong:?}");
    let tap: Vec<usize> = (0..n).filter(|&i| la_da[i] && r.mat_na[i] >= 1.0 && gd[i] != KHONG_GUONG).collect();
    assert!(tap.len() > 5000, "{}", tap.len());
    for (ten, da, nguong_max) in [("trước cắt", &r.truoc_cat, 1e-4), ("sau cắt", &r.da, 0.02)] {
        let v: Vec<f64> = tap.iter().map(|&i| tv_guong(da, i, gd[i] as usize, &gx, st)).collect();
        let mx = v.iter().cloned().fold(0.0, f64::max);
        println!("đối xứng L/R {ten} ({} đỉnh da mặt): p95 {:.2e} p99 {:.2e} max {mx:.2e}", v.len(), pct(&v, 0.95), pct(&v, 0.99));
        // Trước cắt: trường khoảng cách đã đối xứng nên chỉ còn sai số làm tròn. Sau cắt: chỉ lệch khi hai ô bằng
        // nhau tranh chỗ thứ k (hoà), lệch ≤ ô bị bỏ — nhỏ hơn hẳn mức trước sửa (p95 0,18, max 0,64).
        assert!(mx <= nguong_max && pct(&v, 0.99) <= 1e-4);
    }

    // 2. Bù phân tán: không đỉnh nào có hàng rigify chạm `lip.*`/cây hàm bị bù; đỉnh bù thì gương cũng bù.
    let ham = bo.xuong.iter().position(|x| x.ten == "jaw").unwrap();
    let theo_ham = |mut b: usize| loop {
        if b == ham {
            break true;
        }
        match bo.xuong[b].cha {
            KHONG_CHA => break false,
            c => b = c as usize,
        }
    };
    let khoa: Vec<bool> = (0..bo.so_rigify).map(|b| bo.xuong[b].ten.starts_with("lip.") || theo_ham(b)).collect();
    let bu: Vec<usize> = (0..n).filter(|&i| r.truoc_cat.hang(i) != r0.truoc_cat.hang(i)).collect();
    let bus: HashSet<usize> = bu.iter().copied().collect();
    let (mut bu_moi, mut lech) = (0usize, 0usize);
    for &i in &bu {
        let (x, _) = r0.truoc_cat.hang(i);
        let x_moi = x.iter().any(|&b| (b as usize) >= st && (b as usize - st) < bo.so_rigify && khoa[b as usize - st]);
        bu_moi += x_moi as usize;
        lech += (gd[i] == KHONG_GUONG || !bus.contains(&(gd[i] as usize))) as usize;
    }
    println!("bù phân tán {} đỉnh ({}): ở vùng môi–hàm {bu_moi}, không có gương cùng bù {lech}", bu.len(), r.bao.so_dinh_bu);
    assert!(bu.len() == r.bao.so_dinh_bu && bu_moi == 0 && lech == 0);

    // 3. Hàm quay 15° quanh đầu `jaw` (xương thuộc cây hàm quay, còn lại đứng yên): cạnh da trong 20 mm quanh
    // stomion giãn/nén tối đa ≤ 4,5 mm (người kiểm: rigify thuần 7,11; có bù ở môi 7,67; Gauss không bù 3,68).
    let pj = bo.xuong[ham].dau.vi_tri(nen);
    let aj = Mat4::from_translation(pj) * Mat4::from_quat(Quat::from_rotation_x(15f32.to_radians())) * Mat4::from_translation(-pj);
    let m: Vec<Mat4> = (0..st + bo.xuong.len()).map(|b| if b >= st && theo_ham(b - st) { aj } else { Mat4::IDENTITY }).collect();
    let lbs = |i: usize| -> Vec3 {
        let (x, w) = r.da.hang(i);
        x.iter().zip(w).fold(Vec3::ZERO, |s, (&b, &v)| s + m[b as usize].transform_point3(nen[i]) * v)
    };
    let sto = nen[du.moc.iter().find(|q| q.0 == "stomion").unwrap().1 as usize];
    let mut canh: HashSet<(usize, usize)> = HashSet::new();
    for t in &du.tam_da {
        for k in 0..3 {
            let (a, b) = (t[k] as usize, t[(k + 1) % 3] as usize);
            if nen[a].distance(sto) < 0.02 && nen[b].distance(sto) < 0.02 {
                canh.insert((a.min(b), a.max(b)));
            }
        }
    }
    let gian: Vec<f64> = canh.iter().map(|&(a, b)| ((lbs(a) - lbs(b)).length() - (nen[a] - nen[b]).length()).abs() as f64 * 1e3).collect();
    let mx = gian.iter().cloned().fold(0.0, f64::max);
    println!("hàm 15°: {} cạnh quanh miệng, giãn p99 {:.2} max {mx:.2} mm", gian.len(), pct(&gian, 0.99));
    assert!(gian.len() > 500 && mx <= 4.5);
}
