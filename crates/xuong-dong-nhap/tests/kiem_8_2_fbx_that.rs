//! KIỂM ĐỘC LẬP (người kiểm, không phải tác giả) — DONG-8.2 FBX thật + phá thử test video_bvh. Mọi test #[ignore].
//!
//! A. `DONG_KIEM_FBX=<thư mục>` chứa `<clip>.bvh` (BVH đã sinh bằng `cong_cu/fbx_sang_bvh.py`). Chạy cùng chuỗi đo
//!    của `tests/fbx_that.rs` (gan_vrm → 6.5 → do_tat_ca, ngưỡng `nguong_nhap`) và IN THÊM: từng khoảng chạm (điểm,
//!    [tu, den], số khung) trước/sau 6.5, độ phủ khung có chạm, biến thể quãng đường = 0 (không tự ước).
//!    `cargo test -p xuong-dong-nhap --offline --test kiem_8_2_fbx_that -- --ignored --nocapture fbx`
//! B. Phá thử: BVH video (`ngoai/video_thu/ra/tug_dung_di_ngoi.bvh`) bị chèn NaN / thiếu xương / lộn ngược → các
//!    kiểm của `tests/video_bvh.rs` (chép nguyên logic, vì hàm ở đó là private) phải panic.

#[path = "fbx_that_chung/mod.rs"]
mod fbx_that_chung;

use fbx_that_chung::*;
use xuong_dong::xoay_tg::the_gioi_d;
use xuong_dong_do::kieu::{do_tat_ca, nguong_nhap};
use xuong_dong_nhap::kieu::*;

fn in_cham(nhan: &str, c: &[KhoangCham], n: usize) {
    let mut phu = vec![false; n];
    let mut s = String::new();
    for k in c {
        let dai = if k.tu <= k.den { k.den - k.tu + 1 } else { n - k.tu + k.den + 1 };
        for i in 0..dai {
            phu[(k.tu + i) % n] = true;
        }
        s += &format!(" {:?}/{}[{}..{}]={}", k.ben, k.diem, k.tu, k.den, dai);
    }
    println!("  {nhan}: {} khoảng; phủ {}/{n} khung;{s}", c.len(), phu.iter().filter(|x| **x).count());
}

fn mot(ten: &str, bvh: &std::path::Path, kd: &BoKhung, qd_tu_uoc: bool) {
    let b = doc_bvh(&std::fs::read_to_string(bvh).unwrap()).expect("doc_bvh");
    let (kn, mut cdn) = bvh_sang_cd(&b, 1.0, DoiTruc::GiuNguyen);
    let ten_n: Vec<String> = kn.xuong.iter().map(|x| x.ten.clone()).collect();
    let (xa, _) = anh_xa_ten(&ten_n);
    bo_khung_cuoi_trung(&kn, &mut cdn);
    let dau = dau_moi_khung(&kn, &cdn);
    let hn = xa[&TenVrm::Hips];
    let cao_n = kn.dau(hn).y as f64;
    let qd = if qd_tu_uoc { uoc_quang_duong(&dau, &xa, cao_n) } else { 0.0 };
    let ti_le = kd.dau(kd.vrm_xuong(TenVrm::Hips).unwrap()).y as f64 / cao_n;
    let mut cd = gan_vrm(&kn, &cdn, &xa, kd);
    cd.lap = true;
    cd.meta.insert("tai_cho".into(), "true".into());
    cd.meta.insert("quang_duong_chu_ky".into(), format!("{}", qd * ti_le));
    let n = nguong_nhap();
    let c0 = do_khoang_cham(kd, &cd);
    let (k0, _) = do_tat_ca(kd, &DongTacRa { cd: cd.clone(), cham: c0.clone(), moc: vec![] }, &n);
    let c1 = sau_nhap(kd, &mut cd, &bang_gioi_han());
    let (k1, _) = do_tat_ca(kd, &DongTacRa { cd: cd.clone(), cham: c1.clone(), moc: vec![] }, &n);
    println!("== {ten} ({}; qd {} = {qd:.3} m nguồn): {} khung @ {} fps, hông nguồn {cao_n:.3} m",
             bvh.display(), if qd_tu_uoc { "tự ước" } else { "ÉP 0" }, cd.so_khung, cd.fps);
    in_cham("chạm TRƯỚC 6.5", &c0, cd.so_khung);
    in_cham("chạm SAU 6.5  ", &c1, cd.so_khung);
    for (nh, k) in [("trước", &k0), ("sau  ", &k1)] {
        println!("  {nh}: T-truot {:.3} mm, chìm {:.3} mm, vượt {} khung (max {:.1}°), gia tốc {:.1}, khung bay {}",
                 k.truot_mm, k.chim_mm, k.vuot_gioi_han.0, k.vuot_gioi_han.1, k.gia_toc_max, k.so_khung_bay);
    }
}

#[test]
#[ignore = "kiểm độc lập: cần DONG_KIEM_FBX"]
fn fbx_that_doc_lap() {
    let d = std::path::PathBuf::from(std::env::var("DONG_KIEM_FBX").expect("đặt DONG_KIEM_FBX"));
    let kd = khung_that(45.0).expect("khung thật A");
    let mut co = 0;
    for ten in ["walk", "idle", "run", "ko_walk", "ko_idle", "ko_run"] {
        let p = d.join(format!("{ten}.bvh"));
        if p.is_file() {
            co += 1;
            mot(ten, &p, &kd, true);
            if ten.ends_with("walk") || ten.ends_with("run") {
                mot(ten, &p, &kd, false);
            }
        }
    }
    assert!(co > 0, "không có BVH nào trong {}", d.display());
}

// ---------- B. phá thử video_bvh (logic chép từ tests/video_bvh.rs::kiem, giữ nguyên các assert) ----------
const CAN: [&str; 19] = [
    "hips", "spine", "chest", "neck", "head", "leftShoulder", "leftUpperArm", "leftLowerArm", "leftHand",
    "rightShoulder", "rightUpperArm", "rightLowerArm", "rightHand", "leftUpperLeg", "leftLowerLeg", "leftFoot",
    "rightUpperLeg", "rightLowerLeg", "rightFoot",
];

fn kiem_video(chu: &str) {
    let b = doc_bvh(chu).unwrap_or_else(|e| panic!("doc_bvh lỗi {e:?}"));
    assert!(b.so_khung > 0 && b.du_lieu.iter().all(|x| x.is_finite()), "BVH rỗng hoặc có NaN");
    let (k, cd) = bvh_sang_cd(&b, 1.0, DoiTruc::GiuNguyen);
    let ten: Vec<String> = k.xuong.iter().map(|x| x.ten.clone()).collect();
    for t in CAN {
        assert!(ten.iter().any(|x| x == t), "thiếu xương {t}");
    }
    let (_, la) = anh_xa_ten(&ten);
    assert!(la.is_empty(), "tên lạ: {la:?}");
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
    assert!(lech < 1e-4, "độ dài xương đổi theo khung: {lech} m");
    assert!(dh > 0.2, "đầu không ở trên hông (khoảng hở {dh} m)");
    assert!(hc > 0.1, "hông không ở trên cổ chân (khoảng hở {hc} m)");
}

fn lon_nguoc(chu: &str) -> String {
    // Đảo dấu Y của mọi OFFSET và Yposition của gốc (số thứ 2 mỗi dòng MOTION) → người lộn ngược.
    let mut motion = false;
    chu.lines()
        .map(|l| {
            let t = l.trim_start();
            if t.starts_with("MOTION") {
                motion = true;
            }
            if t.starts_with("OFFSET") {
                let s: Vec<&str> = t.split_whitespace().collect();
                let y: f64 = s[2].parse().unwrap();
                format!("{}OFFSET {} {} {}", &l[..l.len() - t.len()], s[1], -y, s[3])
            } else if motion && t.chars().next().is_some_and(|c| c == '-' || c.is_ascii_digit()) {
                let mut s: Vec<String> = t.split_whitespace().map(String::from).collect();
                let y: f64 = s[1].parse().unwrap();
                s[1] = format!("{}", -y);
                s.join(" ")
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
#[ignore = "kiểm độc lập: phá thử video_bvh"]
fn video_bvh_pha_thu() {
    let p = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ngoai/video_thu/ra/tug_dung_di_ngoi.bvh");
    let goc = std::fs::read_to_string(&p).unwrap();
    kiem_video(&goc); // bản gốc phải qua
    let i = goc.find("MOTION").unwrap();
    let dong = goc[i..].lines().nth(3).unwrap();
    let nan = goc.replacen(dong, &dong.replacen("0.662190", "nan", 1), 1);
    let thieu = goc.replace("JOINT leftFoot", "JOINT leftFootX");
    let ca: [(&str, String); 3] = [("NaN", nan), ("thiếu xương", thieu), ("lộn ngược", lon_nguoc(&goc))];
    for (ten, chu) in ca {
        let r = std::panic::catch_unwind(|| kiem_video(&chu));
        println!("phá thử {ten}: {}", if r.is_err() { "ĐỎ (đúng)" } else { "XANH (SAI: test không bắt)" });
        assert!(r.is_err(), "{ten}: video_bvh không bắt");
    }
}
