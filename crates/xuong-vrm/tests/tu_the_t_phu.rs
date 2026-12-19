//! XUAT-3.8 vòng 5 — khoá độ MÉO lưới nghỉ chữ T của người 174 xương `nguoi_phu` (bậc thang vai/khuỷu do xương phụ
//! bị dời cứng theo tổ tiên). Ba thước, "trước" = cùng người KHÔNG có ghi luật xương phụ (đường dời cứng cũ):
//! (a) lệch đỉnh nghỉ T phu ↔ k8 (da cắt 4 xương như tệp .vrm — đúng thước three-vrm của người kiểm);
//! (b) tỉ lệ cạnh T/A nhỏ nhất và số cạnh đổi góc nhị diện > 20° so với tư thế A (da cắt 4);
//! (c) lưới nghỉ T (da đầy đủ) so với lưới app dựng khi đặt nguoi_phu ở cùng tư thế T: xương chính lấy cục bộ T của
//!     khung mới, xương phụ do `xuong_phu::chuoi::tinh_ghi` tính (luật dẫn động của miền DA).

mod chung_t;

use chung_t::{nguoi, nguoi_tho, vang};
use glam::Vec3;
use std::collections::HashMap;
use xuong_kieu::dong_hoc::nghi_cuc_bo;
use xuong_kieu::kieu::{lbs, NhanVat, TuThe};
use xuong_phu::kieu::GhiPhu;
use xuong_vrm::cat_xuong::cat_da_vrm;
use xuong_vrm::tu_the_t::ve_chu_t;

/// Lưới hiển thị ở nghỉ (nút gạt 0) của `nv`.
fn luoi_nghi(nv: &NhanVat) -> Vec<Vec3> {
    let tt = TuThe { cuc_bo: nghi_cuc_bo(&nv.khung), hinh: vec![0.0; nv.hinh.len()] };
    let mut ra = Vec::new();
    lbs(nv, &tt, &mut ra);
    ra
}

/// Nghỉ T của `nv` (da cắt 4 xương nếu `cat`).
fn nghi_t(nv: &NhanVat, cat: bool) -> NhanVat {
    let nv = if cat { NhanVat { da: nv.da.as_ref().map(|d| cat_da_vrm(d, &nv.khung).0), ..nv.clone() } } else { nv.clone() };
    ve_chu_t(&nv, &[]).expect("ve_chu_t").0
}

/// (lớn nhất, p99, số > 2 mm, số > 5 mm) của khoảng cách từng đỉnh, mm.
fn thong_ke(a: &[Vec3], b: &[Vec3]) -> (f32, f32, usize, usize) {
    let mut d: Vec<f32> = a.iter().zip(b).map(|(x, y)| x.distance(*y) * 1e3).collect();
    d.sort_by(f32::total_cmp);
    let p99 = d[(d.len() * 99) / 100];
    (*d.last().unwrap(), p99, d.iter().filter(|x| **x > 2.0).count(), d.iter().filter(|x| **x > 5.0).count())
}

/// (tỉ lệ cạnh T/A nhỏ nhất, số cạnh đổi góc nhị diện > 20°) giữa lưới A (`dinh`) và T.
fn meo_canh(tam: &[[u32; 3]], a: &[Vec3], t: &[Vec3]) -> (f32, usize) {
    let mut canh: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
    for (f, tg) in tam.iter().enumerate() {
        for i in 0..3 {
            let (u, v) = (tg[i], tg[(i + 1) % 3]);
            canh.entry((u.min(v), u.max(v))).or_default().push(f);
        }
    }
    let phap = |p: &[Vec3], f: usize| {
        let [i, j, k] = tam[f].map(|x| x as usize);
        (p[j] - p[i]).cross(p[k] - p[i]).normalize_or_zero()
    };
    let goc = |p: &[Vec3], f: usize, g: usize| phap(p, f).dot(phap(p, g)).clamp(-1.0, 1.0).acos().to_degrees();
    let (mut ty_le, mut gap) = (f32::INFINITY, 0usize);
    for (&(u, v), mat) in &canh {
        let (u, v) = (u as usize, v as usize);
        let la = a[u].distance(a[v]);
        if la > 1e-9 {
            ty_le = ty_le.min(t[u].distance(t[v]) / la);
        }
        if let [f, g] = mat[..] {
            gap += usize::from((goc(t, f, g) - goc(a, f, g)).abs() > 20.0);
        }
    }
    (ty_le, gap)
}

/// Lưới app dựng khi đặt `nv` (khung A, có ghi) ở tư thế T của khung `moi`: xương chính = cục bộ nghỉ của `moi`,
/// xương phụ = luật dẫn động (`tinh_ghi`); LBS da đầy đủ của `nv`.
fn luoi_app_t(nv: &NhanVat, moi: &NhanVat) -> Vec<Vec3> {
    let ghi = GhiPhu::doc_tu(nv).unwrap();
    let mut tt = TuThe { cuc_bo: nghi_cuc_bo(&moi.khung), hinh: vec![0.0; nv.hinh.len()] };
    xuong_phu::chuoi::tinh_ghi(&nv.khung, &ghi, &xuong_phu::chuoi::mac_dinh(), &mut tt).unwrap();
    let mut ra = Vec::new();
    lbs(nv, &tt, &mut ra);
    ra
}

#[test]
fn nguoi_phu_nghi_t_khong_bac_thang() {
    let (vk, vp) = (vang("nguoi_k8"), vang("nguoi_phu"));
    let k8 = nguoi(&vk, "nguoi_k8");
    let (phu, phu_cu) = (nguoi(&vp, "nguoi_phu"), nguoi_tho(&vp, "nguoi_phu"));
    assert!(!GhiPhu::doc_tu(&phu).unwrap().is_empty() && GhiPhu::doc_tu(&phu_cu).unwrap().is_empty());
    let t_k8 = luoi_nghi(&nghi_t(&k8, true));
    let (t_phu, t_cu) = (luoi_nghi(&nghi_t(&phu, true)), luoi_nghi(&nghi_t(&phu_cu, true)));
    // (a) lệch phu ↔ k8.
    let (a_sau, a_truoc) = (thong_ke(&t_phu, &t_k8), thong_ke(&t_cu, &t_k8));
    println!("DO phu_k8_lech_truoc max={:.3} p99={:.3} >2mm={} >5mm={}", a_truoc.0, a_truoc.1, a_truoc.2, a_truoc.3);
    println!("DO phu_k8_lech_sau max={:.3} p99={:.3} >2mm={} >5mm={}", a_sau.0, a_sau.1, a_sau.2, a_sau.3);
    // (b) méo cạnh so với tư thế A.
    let (b_k8, b_sau, b_truoc) = (meo_canh(&k8.tam, &k8.dinh, &t_k8), meo_canh(&phu.tam, &phu.dinh, &t_phu), meo_canh(&phu.tam, &phu.dinh, &t_cu));
    println!("DO meo_canh_k8 ty_le_min={:.3} gap20={}", b_k8.0, b_k8.1);
    println!("DO meo_canh_phu_truoc ty_le_min={:.3} gap20={}", b_truoc.0, b_truoc.1);
    println!("DO meo_canh_phu_sau ty_le_min={:.3} gap20={}", b_sau.0, b_sau.1);
    // (c) so lưới app dựng ở cùng tư thế T (da đầy đủ).
    let (moi, moi_cu) = (nghi_t(&phu, false), nghi_t(&phu_cu, false));
    let (c_sau, c_truoc) = (
        thong_ke(&luoi_nghi(&moi), &luoi_app_t(&phu, &moi)),
        thong_ke(&luoi_nghi(&moi_cu), &luoi_app_t(&phu, &moi_cu)),
    );
    println!("DO app_t_lech_truoc max={:.3} p99={:.3} >2mm={} >5mm={}", c_truoc.0, c_truoc.1, c_truoc.2, c_truoc.3);
    println!("DO app_t_lech_sau max={:.4} p99={:.4} >2mm={} >5mm={}", c_sau.0, c_sau.1, c_sau.2, c_sau.3);
    let i = (0..t_phu.len()).max_by(|&i, &j| t_phu[i].distance(t_k8[i]).total_cmp(&t_phu[j].distance(t_k8[j]))).unwrap();
    println!("DO phu_k8_lech_max_tai dinh={i} A={:?}", phu.dinh[i]);
    // NGƯỠNG (lý do):
    // (c) thước đúng nhất: lưới nghỉ T phải LÀ lưới app dựng ở tư thế T — cùng dung sai 0,05 mm của XUAT-3.7 (lưới
    //     T = LBS). Đo: 0,0004 mm (trước sửa 45,4 mm).
    assert!(c_sau.0 <= 0.05, "nghỉ T lệch lưới app {} mm", c_sau.0);
    // (b) không méo hơn người 54 xương k8 (đã được người kiểm chấp nhận là mượt): so trực tiếp với số đo k8 cùng
    //     thước. Đo: tỉ lệ nhỏ nhất 0,61 ≥ 0,53 (k8); cạnh gập > 20°: 21 ≤ 28 (k8). Trước sửa: 0,043 và 209.
    assert!(b_sau.0 >= b_k8.0 && b_sau.1 <= b_k8.1, "phu méo hơn k8: {b_sau:?} vs {b_k8:?}");
    // (a) chặn hồi quy: phần lệch còn lại là khác biệt THẬT giữa hai rig (xương sửa bù thể tích theo bảng K), vì (c)
    //     cho thấy lưới phu = lưới app. Nguồn gốc số: số đo 2026-12-12: max 10,149 mm, p99 5,420 mm (trùng đáp án
    //     Python bo_xuong); ngưỡng = số đo × 1,5; lỗi cũ 51,82 / 16,12 mm; điều phối duyệt giữ 2026-12-12. Ngưỡng = số đo × 1,5 (max 10,15 → 15 mm; p99 5,42 → 8 mm), vẫn dưới 1/3 lỗi
    //     cũ (51,8 / 16,1 mm).
    assert!(a_sau.0 <= 15.0 && a_sau.1 <= 8.0, "phu ↔ k8 lệch {a_sau:?}");
}
