//! Video → BVH (công cụ ngoài `cong_cu/video_sang_bvh.py`: YOLO pose + MotionBERT-Lite) → bộ nhập Rust.
//! Đọc mọi `xuong/ngoai/video_thu/ra/*.bvh` bằng `doc_bvh` + `bvh_sang_cd`, dựng FK và kiểm: đủ 19 xương VRM
//! (tên đọc thẳng), không NaN, người đứng thẳng (đầu trên hông, hông trên cổ chân), độ dài xương không đổi theo
//! khung. Không có file BVH → bỏ qua có thông báo. Không gọi python.

use std::path::PathBuf;
use xuong_dong::xoay_tg::the_gioi_d;
use xuong_dong_nhap::kieu::*;

const CAN: [&str; 19] = [
    "hips", "spine", "chest", "neck", "head", "leftShoulder", "leftUpperArm", "leftLowerArm", "leftHand",
    "rightShoulder", "rightUpperArm", "rightLowerArm", "rightHand", "leftUpperLeg", "leftLowerLeg", "leftFoot",
    "rightUpperLeg", "rightLowerLeg", "rightFoot",
];

fn file_bvh() -> Vec<PathBuf> {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ngoai/video_thu/ra");
    let mut v: Vec<PathBuf> = std::fs::read_dir(&d)
        .map(|r| r.filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.extension().is_some_and(|e| e == "bvh")).collect())
        .unwrap_or_default();
    v.sort();
    if v.is_empty() {
        eprintln!("BỎ QUA video_bvh: không có *.bvh trong {} (chạy cong_cu/video_sang_bvh.py trước)", d.display());
    }
    v
}

/// Kiểm một file; trả (số khung, số xương, độ lệch độ dài xương lớn nhất m, khoảng hở đầu−hông nhỏ nhất,
/// hông−cổ chân nhỏ nhất).
fn kiem(duong: &PathBuf) -> (usize, usize, f64, f64, f64) {
    let chu = std::fs::read_to_string(duong).unwrap();
    let b = doc_bvh(&chu).unwrap_or_else(|e| panic!("{}: doc_bvh lỗi {e:?}", duong.display()));
    assert!(b.so_khung > 0 && b.du_lieu.iter().all(|x| x.is_finite()), "BVH rỗng hoặc có NaN");
    let (k, cd) = bvh_sang_cd(&b, 1.0, DoiTruc::GiuNguyen);
    assert_eq!(k.so_xuong(), b.nut.len());
    assert_eq!(cd.so_khung, b.so_khung);
    let ten: Vec<String> = k.xuong.iter().map(|x| x.ten.clone()).collect();
    for t in CAN {
        assert!(ten.iter().any(|x| x == t), "thiếu xương {t}");
        assert_eq!(tra_ten(t), TenVrm::tu_ten(t), "tên {t} không đọc thẳng thành VRM");
    }
    let (xa, la) = anh_xa_ten(&ten);
    assert!(la.is_empty(), "tên lạ: {la:?}");
    assert_eq!(xa.len(), CAN.len());
    let i = |t: &str| k.vi_tri(t).unwrap();
    let (hips, head, lf, rf) = (i("hips"), i("head"), i("leftFoot"), i("rightFoot"));
    let w0 = the_gioi_d(&k, &cd, 0);
    let dai0: Vec<f64> = (0..k.so_xuong())
        .map(|j| k.xuong[j].cha.map_or(0.0, |c| (w0[j].w_axis - w0[c].w_axis).truncate().length()))
        .collect();
    let (mut lech, mut dh, mut hc) = (0.0f64, f64::MAX, f64::MAX);
    for f in 0..cd.so_khung {
        let w = the_gioi_d(&k, &cd, f);
        let p: Vec<V3> = w.iter().map(|m| m.w_axis.truncate()).collect();
        assert!(w.iter().all(|m| m.is_finite()), "khung {f}: FK có NaN");
        for (j, x) in k.xuong.iter().enumerate() {
            if let Some(c) = x.cha {
                lech = lech.max(((p[j] - p[c]).length() - dai0[j]).abs());
            }
        }
        dh = dh.min(p[head].y - p[hips].y);
        hc = hc.min(p[hips].y - p[lf].y.max(p[rf].y));
    }
    (cd.so_khung, k.so_xuong(), lech, dh, hc)
}

#[test]
fn bvh_tu_video_nhap_duoc_va_hop_le() {
    for d in file_bvh() {
        let (n, nb, lech, dh, hc) = kiem(&d);
        println!(
            "{}: {n} khung, {nb} xương, lệch độ dài xương lớn nhất {:.2e} m, đầu−hông nhỏ nhất {dh:.3} m, \
             hông−cổ chân nhỏ nhất {hc:.3} m",
            d.file_name().unwrap().to_string_lossy(),
            lech
        );
        assert!(lech < 1e-4, "độ dài xương đổi theo khung: {lech} m");
        assert!(dh > 0.2, "đầu không ở trên hông (khoảng hở {dh} m)");
        assert!(hc > 0.1, "hông không ở trên cổ chân (khoảng hở {hc} m)");
    }
}
