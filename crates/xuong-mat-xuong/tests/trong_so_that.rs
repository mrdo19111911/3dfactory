//! MAT-4.4 trên dữ liệu thật (Antonia): trọng số 177 xương mặt + da thân 54 xương, mặt nạ vùng mặt, cắt 8.
//! Tiêu chí (04_mat.md): tổng = 1 ± 1e-5; ≤ 8 ảnh hưởng; mất trọng số trung bình < 1 %, tệ nhất < 15 %; 0 đỉnh da
//! mặt có trọng số cổ; dải chuyển tiếp ≥ 15 mm dưới môi dưới (B1). Đo ĐỘC LẬP với hàm được thử: tổng/số ảnh hưởng
//! tự cộng; mất mát tự sắp từ `truoc_cat` (không dùng `cat_k`/báo cáo); môi dưới lấy từ MỐC (đỉnh nhô nhất trên
//! đường giữa giữa stomion và sublabiale), không từ xương; "da mặt" = đỉnh da cao hơn môi dưới − 15 mm thuộc vùng đầu
//! (da thân có head/neck). Bảng: `cargo test -p xuong-mat-xuong --release --test trong_so_that -- --nocapture`.

#[allow(dead_code)]
mod chung;
mod nap_mat;

use xuong_kieu::kieu::Da;
use xuong_mat_hinh::kieu::Ke;
use xuong_mat_xuong::bang_duong::dung_duong_mat;
use xuong_mat_xuong::be_mat::BeMat;
use xuong_mat_xuong::kieu::{ThamSoTrongSo, VaoTrongSo};
use xuong_mat_xuong::lop::{bang_lop, dung_lop};
use xuong_mat_xuong::mat_na::y_moi_duoi;
use xuong_mat_xuong::rigify::dung_rigify;
use xuong_mat_xuong::trong_so_mat::dung_trong_so;

const K: usize = 8;
const B1: f32 = 0.015;

/// Phần trọng số bị bỏ khi giữ `k` ô nặng nhất (trên tổng hàng); hàng rỗng → None.
fn mat_k(w: &[f32], k: usize) -> Option<f64> {
    let mut v: Vec<f64> = w.iter().map(|&x| x as f64).collect();
    let tong: f64 = v.iter().sum();
    (tong > 0.0).then(|| {
        v.sort_by(|a, b| b.total_cmp(a));
        v.iter().skip(k).sum::<f64>() / tong
    })
}

fn w_cua(da: &Da, i: usize, b: u32) -> f32 {
    let (x, w) = da.hang(i);
    x.iter().zip(w).filter(|(&k, _)| k == b).map(|(_, &v)| v).sum()
}

/// Môi dưới từ mốc: đỉnh da gần đường giữa (|x| < 1 mm) có y giữa sublabiale và stomion, nhô nhất (z lớn nhất).
fn moi_duoi_moc(du: &nap_mat::DuLieuThat, la_da: &[bool]) -> f32 {
    let moc = |t: &str| du.dang[0][du.moc.iter().find(|m| m.0 == t).expect(t).1 as usize];
    let (st, sl) = (moc("stomion"), moc("sublabiale"));
    let nen = &du.dang[0];
    let i = (0..nen.len())
        .filter(|&i| la_da[i] && nen[i].x.abs() < 1e-3 && nen[i].y < st.y - 1e-3 && nen[i].y > sl.y)
        .max_by(|&a, &b| nen[a].z.total_cmp(&nen[b].z))
        .expect("đỉnh môi dưới");
    nen[i].y
}

#[test]
fn trong_so_that() {
    let Some(du) = nap_mat::nap() else { return };
    let nen = &du.dang[0];
    let n = nen.len();
    let be = BeMat::moi(nen, &du.tam_da).unwrap();
    let duong = dung_duong_mat(&be, &du.moc).expect("16 đường");
    let rig = dung_rigify(&du.nguon.khop, &du.nguon.nhom).expect("rigify");
    let bo = dung_lop(&be, &duong, &rig.xuong, &bang_lop()).expect("lớp xương");
    let ke = Ke::tu_tam(&du.tam_da, n);
    let y_moi = y_moi_duoi(&bo, nen).expect("xương môi");
    let ts = ThamSoTrongSo::default();
    let vao = VaoTrongSo { dinh: nen, ke_da: &ke, bo: &bo, nhom: &du.nguon.nhom, da_than: &du.da_than, ten_than: &du.ten_than, y_moi_duoi: y_moi, manh: &du.manh };
    let t0 = std::time::Instant::now();
    let r = dung_trong_so(&vao, &ts).expect("trọng số");
    println!("dựng trọng số {:.0} ms; {ts:?}", t0.elapsed().as_secs_f64() * 1e3);
    let (so_than, so) = (du.ten_than.len(), du.ten_than.len() + bo.xuong.len());
    assert_eq!(r.so_than, so_than);
    r.da.kiem(n, so).unwrap();
    // 0. Mảnh răng (loại 2) là vật cứng: mọi đỉnh nghe đúng MỘT xương răng, trọng số 1, chung cả mảnh.
    for m in (0..du.loai_manh.len()).filter(|&m| du.loai_manh[m] == 2) {
        let ds: Vec<usize> = (0..n).filter(|&i| du.manh[i] as usize == m).collect();
        let b0 = r.da.hang(ds[0]).0[0];
        assert!(ds.iter().all(|&i| r.da.hang(i) == (&[b0][..], &[1.0f32][..])), "mảnh răng {m} không cứng");
        println!("mảnh răng {m}: {} đỉnh chỉ nghe {}", ds.len(), bo.xuong[b0 as usize - so_than].ten);
    }
    println!("đỉnh răng cứng (báo cáo hàm): {}", r.bao.so_dinh_cung);

    // Vùng đầu (độc lập): da thân có head/neck, hoặc có nhóm mặt rigify.
    let (dau, co) = (du.ten_than.iter().position(|t| t == "head").unwrap() as u32, du.ten_than.iter().position(|t| t == "neck").unwrap() as u32);
    let mut co_nhom = vec![false; n];
    du.nguon.nhom.dinh.iter().zip(&du.nguon.nhom.trong_so).filter(|x| *x.1 > 0.0).for_each(|(&i, _)| co_nhom[i as usize] = true);
    let vung: Vec<bool> = (0..n).map(|i| co_nhom[i] || du.da_than.hang(i).0.iter().any(|&b| b == dau || b == co)).collect();
    let mut la_da = vec![false; n];
    du.tam_da.iter().flatten().for_each(|&i| la_da[i as usize] = true);

    // 1. Tổng = 1 ± 1e-5, ≤ 8 ảnh hưởng (tự cộng); hàng sau cắt = k ô nặng nhất của trước cắt, chuẩn hoá lại.
    let (mut lech_tong, mut nhieu, mut lech_cat) = (0.0f64, 0usize, 0.0f32);
    for i in 0..n {
        let (x, w) = r.da.hang(i);
        if !w.is_empty() {
            lech_tong = lech_tong.max((w.iter().map(|&a| a as f64).sum::<f64>() - 1.0).abs());
        }
        nhieu = nhieu.max(x.len());
        let (xt, wt) = r.truoc_cat.hang(i);
        let mut o: Vec<usize> = (0..wt.len()).collect();
        o.sort_by(|&a, &b| wt[b].total_cmp(&wt[a]));
        let giu: f32 = o.iter().take(K).map(|&j| wt[j]).sum();
        for &j in o.iter().take(K) {
            lech_cat = lech_cat.max((w_cua(&r.da, i, xt[j]) - wt[j] / giu).abs());
        }
    }
    println!("tổng hàng lệch 1 max {lech_tong:.2e} (≤ 1e-5); ảnh hưởng max {nhieu} (≤ 8); hàng cắt vs top-8 trước cắt lệch {lech_cat:.1e}");
    assert!(lech_tong <= 1e-5 && nhieu <= K && lech_cat < 1e-5);

    // 2. Mất trọng số khi cắt 8 (tự đo trên truoc_cat).
    let (mut tb, mut so_v, mut lon, mut i_lon, mut qua) = (0.0f64, 0usize, 0.0f64, 0usize, 0usize);
    for i in (0..n).filter(|&i| vung[i]) {
        let w = r.truoc_cat.hang(i).1;
        qua += (w.len() > K) as usize;
        if let Some(m) = mat_k(w, K) {
            (tb, so_v) = (tb + m, so_v + 1);
            if m > lon {
                (lon, i_lon) = (m, i);
            }
        }
    }
    let tb = tb / so_v as f64;
    let p = nen[i_lon] * 1e3;
    println!("mất khi cắt 8, vùng đầu {so_v} đỉnh ({qua} đỉnh > 8 ảnh hưởng trước cắt): trung bình {:.3} % (< 1 %), tệ nhất {:.2} % (< 15 %) tại đỉnh {i_lon} ({:.1}, {:.1}, {:.1}) mm", tb * 100.0, lon * 100.0, p.x, p.y, p.z);
    println!("báo cáo hàm: {:?}", r.bao);
    println!("bù phân tán (nâng phần Gauss): {} đỉnh", r.bao.so_dinh_bu);
    let tho: Vec<f64> = (0..n).filter_map(|i| mat_k(&nhom_tho(&du.nguon.nhom, i), K)).collect();
    println!("đối chiếu: chỉ nhóm rigify thô cắt 8: trung bình {:.3} %, tệ nhất {:.2} %", tho.iter().sum::<f64>() / tho.len() as f64 * 100.0, tho.iter().cloned().fold(0.0, f64::max) * 100.0);
    assert!(qua > 0, "trước cắt phải còn đỉnh > 8 ảnh hưởng (không cắt ngầm trước)");
    assert!(tb < 0.01 && lon < 0.15);
    kiem_b1(&du, &r, &la_da, &vung, (dau, co), &co_nhom, y_moi);
}

/// Mục 3–4 (B1, dải chuyển tiếp) của `trong_so_that`. `dc` = (chỉ số `head`, chỉ số `neck`) trong da thân; `y_moi` =
/// môi dưới hàm dựng dùng (từ xương môi).
fn kiem_b1(du: &nap_mat::DuLieuThat, r: &xuong_mat_xuong::kieu::DaMat, la_da: &[bool], vung: &[bool], dc: (u32, u32), co_nhom: &[bool], y_moi: f32) {
    let ((dau, co), nen, n, so_than) = (dc, &du.dang[0], du.dang[0].len(), r.so_than);
    // 3. B1: môi dưới từ mốc; mọi đỉnh có cổ thấp hơn ≥ 15 mm; da mặt (cao hơn) không cổ, chỉ head + xương mặt.
    let y_li = moi_duoi_moc(du, la_da);
    println!("môi dưới: từ mốc {:.1} mm, hàm dùng (xương môi) {:.1} mm; mép mặt nạ {:.1}, mép dưới dải {:.1} mm", y_li * 1e3, y_moi * 1e3, r.bao.y_tren * 1e3, r.bao.y_duoi * 1e3);
    let (mut cao_nhat_co, mut da_mat, mut da_mat_co, mut than_la) = (f32::NEG_INFINITY, 0usize, 0usize, 0usize);
    for i in 0..n {
        let c = w_cua(&r.da, i, co);
        if c > 0.0 {
            cao_nhat_co = cao_nhat_co.max(nen[i].y);
        }
        if la_da[i] && vung[i] && nen[i].y >= y_li - B1 {
            da_mat += 1;
            da_mat_co += (c > 0.0) as usize;
            than_la += r.da.hang(i).0.iter().any(|&b| b < so_than as u32 && b != dau) as usize;
        }
    }
    let co_goc = (0..n).filter(|&i| w_cua(&du.da_than, i, co) > 0.0 && nen[i].y >= y_li - B1).count();
    println!("đỉnh có cổ cao nhất {:.1} mm = môi dưới − {:.1} mm (≥ 15); da mặt {da_mat} đỉnh: {da_mat_co} có cổ, {than_la} có xương thân khác head (da thân gốc: {co_goc} đỉnh có cổ ở đây)", cao_nhat_co * 1e3, (y_li - cao_nhat_co) * 1e3);
    assert!(y_li - cao_nhat_co >= B1 && da_mat_co == 0 && than_la == 0);
    // Biên B1 theo đúng MỐC `moi_duoi_giua` (điểm giữa môi dưới, người kiểm đo 15,22 mm — dư mỏng).
    let y_mdg = nen[du.moc.iter().find(|m| m.0 == "moi_duoi_giua").expect("mốc moi_duoi_giua").1 as usize].y;
    println!("đỉnh có cổ cao nhất = mốc moi_duoi_giua − {:.2} mm (≥ 15)", (y_mdg - cao_nhat_co) * 1e3);
    assert!(y_mdg - cao_nhat_co >= B1);
    let fs_co = (0..n).filter(|&i| co_nhom[i] && w_cua(&r.da, i, co) > 0.0).count();
    println!("(tham khảo) đỉnh có nhóm mặt rigify VÀ cổ: {fs_co} — theo khẳng định trên đều thấp hơn môi dưới ≥ 15 mm (vùng dưới cằm/họng)");

    // 4. Dải chuyển tiếp: đỉnh 0 < m < 1 đều thấp hơn môi dưới ≥ 15 mm; cổ biến mất dần (không bậc thang).
    let dai: Vec<usize> = (0..n).filter(|&i| r.mat_na[i] > 0.0 && r.mat_na[i] < 1.0).collect();
    let cao_dai = dai.iter().map(|&i| nen[i].y).fold(f32::NEG_INFINITY, f32::max);
    println!("dải chuyển tiếp: {} đỉnh, cao nhất môi dưới − {:.1} mm", dai.len(), (y_li - cao_dai) * 1e3);
    assert!(!dai.is_empty() && y_li - cao_dai >= B1);
}

/// Hàng nhóm rigify thô của đỉnh `i` (bỏ tai), để đối chiếu mất mát.
fn nhom_tho(g: &xuong_mat::kieu::NhomTrongSo, i: usize) -> Vec<f32> {
    let mut w = Vec::new();
    for k in 0..g.so_nhom() {
        if g.ten[k].contains("ear") {
            continue;
        }
        let (a, b) = (g.con_tro[k] as usize, g.con_tro[k + 1] as usize);
        if let Ok(j) = g.dinh[a..b].binary_search(&(i as u32)) {
            w.push(g.trong_so[a + j]);
        }
    }
    w.retain(|&x| x > 0.0);
    w
}
