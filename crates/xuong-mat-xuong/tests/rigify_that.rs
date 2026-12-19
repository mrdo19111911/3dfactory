//! MAT-4.1: xương rigify mặt dựng từ dữ liệu NGUỒN thật (Antonia) so với đáp án `vang/nguon/mat_khop.npz`.
//! Chạy `cargo test -p xuong-mat-xuong --test rigify_that -- --nocapture` để xem bảng báo cáo.

mod chung;

use xuong_kieu::kieu::DVec3;
use xuong_mat_xuong::cay::{kiem_cay, noi_voi, ten_cha, CHA_GOC, HAM};
use xuong_mat_xuong::kieu::{KhopDinh, KHONG_CHA, SO_XUONG_RIGIFY};
use xuong_mat_xuong::rigify::{dung_rigify, ten_xuong_tu_nhom, NguonDau};

const NGUONG: f64 = 1e-6;

/// Vị trí f64 từ chính trọng số f32 của khớp (tách sai số tổng f32 khỏi sai số dữ liệu).
fn vi_tri64(k: &KhopDinh, nen: &[DVec3]) -> DVec3 {
    k.chi_so.iter().zip(&k.trong_so).fold(k.lech.as_dvec3(), |s, (&i, &w)| s + nen[i as usize] * w as f64)
}

#[test]
fn rigify_that() {
    let Some(d) = chung::nap() else { return };
    let r = dung_rigify(&d.khop, &d.nhom).expect("dựng xương rigify");
    let x = &r.xuong;

    // 1. Số xương + đối chiếu tên với ds_xuong của đáp án (bỏ tai, `face`, MCH-lip-handle).
    let mut can: Vec<String> = d.nhom.ten.iter().filter_map(|t| ten_xuong_tu_nhom(t).map(String::from)).collect();
    let mut co: Vec<String> = x.iter().map(|b| b.ten.clone()).collect();
    let mut ds: Vec<String> =
        d.ds_ten.iter().filter(|t| !t.starts_with("ear") && *t != "face" && !t.starts_with("MCH-")).cloned().collect();
    can.sort();
    co.sort();
    ds.sort();
    assert_eq!(co, can, "tên xương ≠ tên nhóm");
    assert_eq!(co, ds, "tên xương ≠ ds_xuong của đáp án");
    assert_eq!(x.len(), SO_XUONG_RIGIFY, "số xương thật {}", x.len());

    // 2. Vị trí đầu/đuôi trên lưới nghỉ = khớp đáp án; đầu suy chuỗi số = dau_suy của NGUỒN.
    let (mut lech_max, mut lech_max32, mut dem) = (0.0f64, 0.0f64, [0usize; 3]);
    let vt = |i: i64| d.vi_tri[i as usize];
    for (b, ng) in x.iter().zip(&r.nguon_dau) {
        let j = d.ds_ten.iter().position(|t| *t == b.ten).unwrap();
        let mut so = vec![(&b.duoi, d.ds_khop_duoi[j])];
        match ng {
            NguonDau::Rieng => so.push((&b.dau, d.ds_khop_dau[j])),
            NguonDau::ChuoiSo => {
                assert!(d.ds_dau_suy[j] >= 0, "{}: NGUỒN không suy được", b.ten);
                assert_eq!(&b.dau, &d.khop.khop[d.ds_dau_suy[j] as usize], "{}: đầu ≠ dau_suy", b.ten);
                so.push((&b.dau, d.ds_dau_suy[j]));
            }
            NguonDau::QuyUoc => assert_eq!(d.ds_dau_suy[j], -1, "{}", b.ten),
        }
        dem[*ng as usize] += 1;
        for (k, i) in so {
            assert!(i >= 0, "{}: thiếu khớp đáp án", b.ten);
            lech_max = lech_max.max((vi_tri64(k, &d.nen64) - vt(i)).length());
            lech_max32 = lech_max32.max((k.vi_tri(&d.nen).as_dvec3() - vt(i)).length());
        }
    }
    println!("xương {} = riêng {} + chuỗi số {} + quy ước {}", x.len(), dem[0], dem[1], dem[2]);
    println!("lệch vị trí max: f64 {lech_max:.3e} m, KhopDinh::vi_tri f32 {lech_max32:.3e} m");
    assert!(lech_max < NGUONG && lech_max32 < NGUONG);
    assert_eq!(dem, [27, 43, 13]);

    // 3. Đầu suy (chuỗi số + quy ước): đầu = đuôi cha CHÍNH XÁC; báo độ dài xương để kiểm hợp lý.
    println!("{:<16} {:<16} {:>9} {:>9}", "xương (quy ước)", "nối đuôi của", "dài mm", "cách cha");
    for (i, (b, ng)) in x.iter().zip(&r.nguon_dau).enumerate() {
        if *ng == NguonDau::Rieng {
            continue;
        }
        // Xương NỐI (suy vị trí) tách khỏi cha biến đổi (MAT-4.1 mở lại): đầu = đuôi xương nối.
        let noi = noi_voi(&b.ten).unwrap_or_else(|| panic!("{}: không có xương nối", b.ten));
        let j = x.iter().position(|y| y.ten == noi).unwrap_or_else(|| panic!("{}: thiếu xương nối {noi}", b.ten));
        assert_eq!(b.dau, x[j].duoi, "{}: đầu ≠ đuôi xương nối {noi}", b.ten);
        let dai = (vi_tri64(&b.duoi, &d.nen64) - vi_tri64(&b.dau, &d.nen64)).length() * 1e3;
        assert!(dai > 0.5 && dai < 80.0, "{}: dài {dai} mm", b.ten);
        if *ng == NguonDau::QuyUoc {
            println!("{:<16} {:<16} {:>9.2} {:>9}  cha biến đổi {}", b.ten, noi, dai, "0 (nối)", ten_cha(x, i));
        }
    }

    // 4. Cây: gốc head, không vòng (cha đứng trước), mọi xương có cha.
    kiem_cay(x).unwrap();
    let con_head: Vec<&str> = x.iter().filter(|b| b.cha == KHONG_CHA).map(|b| b.ten.as_str()).collect();
    assert!(x.iter().enumerate().all(|(i, b)| b.cha == KHONG_CHA || (b.cha as usize) < i));
    let jaw = x.iter().position(|b| b.ten == HAM).unwrap();
    let duoi_ham = |mut i: usize| loop {
        match x[i].cha {
            KHONG_CHA => break false,
            c if c as usize == jaw => break true,
            c => i = c as usize,
        }
    };
    let ham: Vec<&str> = (0..x.len()).filter(|&i| duoi_ham(i)).map(|i| x[i].ten.as_str()).collect();
    println!("gốc {CHA_GOC}: {} con trực tiếp {:?}", con_head.len(), con_head);
    println!("dưới {HAM}: {} xương {:?}", ham.len(), ham);
    for t in ["lip.B.L", "lip.B.R.001", "chin", "chin.001", "teeth.B", "tongue.002"] {
        assert!(ham.contains(&t), "{t} không dưới hàm");
    }
    // MAT-4.1 mở lại (2026-12-11): nhóm cằm/hàm dưới/má dưới dưới `jaw`; xương ngoài nhóm không bị kéo theo.
    for t in ["chin.L", "chin.R", "jaw.L.001", "jaw.R.001", "cheek.B.L", "cheek.B.R"] {
        assert!(ham.contains(&t), "{t} không dưới hàm");
    }
    for t in ["lip.T.L", "teeth.T", "jaw.L", "jaw.R", "temple.L", "brow.T.L", "brow.T.R.003", "nose.L", "cheek.B.L.001", "cheek.B.R.001"] {
        assert!(!ham.contains(&t), "{t} không được dưới hàm");
    }
}
