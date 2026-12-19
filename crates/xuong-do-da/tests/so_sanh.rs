//! DA-1.8: so sánh LBS / DQS / CoR (có/không xương phụ) bằng cùng bộ đo của cổng.
//! Nhanh (mặc định): dữ liệu giả `xuong_kieu::gia::nhan_vat_gia`. Bảng Antonia (in Markdown cho `SO_SANH_GAN_DA.md`):
//! `cargo test -p xuong-do-da --release --test so_sanh -- --ignored --nocapture --test-threads=1`.

mod chung_cong;

use chung_cong::antonia;
use xuong_da::kieu::{tao, CachGan, GanCor};
use xuong_do_da::cong::CauHinhCong;
use xuong_do_da::kieu::*;
use xuong_do_da::so_sanh::bang::{bang_tom_tat, bang_truot_p, bang_tu_the, bang_vung};
use xuong_do_da::so_sanh::{do_bo, ms_khung, so_sanh_cach, tom_tat, DongSoSanh};
use xuong_do_da::tu_the_chuan::gap_ban_le;
use xuong_kieu::kieu::*;

fn gan_theo(c: CachGan) -> impl Fn(&NhanVat) -> Box<dyn GanDa> {
    move |nv: &NhanVat| -> Box<dyn GanDa> {
        if c == CachGan::Cor {
            // tâm xoay tính đa luồng (chuẩn bị), gắn da 1 luồng như LBS/DQS để so thời gian công bằng
            let n = std::thread::available_parallelism().map_or(1, |x| x.get());
            let mut g = GanCor { so_luong: n, ..Default::default() };
            g.chuan_bi(nv);
            g.so_luong = 1;
            return Box::new(g);
        }
        let mut g = tao(c);
        g.chuan_bi(nv);
        g
    }
}

const BA: [(CachGan, &str); 3] = [(CachGan::Lbs, "LBS"), (CachGan::Dqs, "DQS"), (CachGan::Cor, "CoR")];

#[test]
fn tom_tat_cong_dung() {
    let a = ChiSo { v_v0: 0.9, r_r0: 0.8, lat: 2, xuyen_them: 3, nep_moi: 1, loi_mm: 4.0, lom_mm: -1.0, canh_max: 1.5, ..Default::default() };
    let b = ChiSo { v_v0: 1.05, r_r0: 0.95, lat: 1, gian2: 7, loi_mm: 2.0, lom_mm: -6.0, canh_max: 2.5, ..Default::default() };
    let t = tom_tat([(&a, false), (&b, true)]);
    assert_eq!((t.so_o, t.o_dat, t.lat, t.xuyen, t.nep, t.gian2), (2, 1, 3, 3, 1, 7));
    assert_eq!((t.v_xau, t.r_min, t.loi_max, t.lom_min, t.canh_max), (0.9, 0.8, 4.0, -6.0, 2.5));
}

/// Ống giả gập khuỷu 90°/140°: cùng thước cho ba cách; CoR và DQS giữ thể tích ≥ LBS; thời gian hữu hạn.
#[test]
fn ba_cach_tren_ong_gia() {
    let nv = gia::nhan_vat_gia(16, 41);
    let bo: Vec<_> = [90.0, 140.0].iter().map(|&g| gap_ban_le(&nv.khung, TenVrm::LeftLowerArm, g).unwrap()).collect();
    let mut v = Vec::new();
    for (c, ten) in BA {
        let g = gan_theo(c)(&nv);
        let o = do_bo(&nv, g.as_ref(), &[], &bo);
        let ms = ms_khung(&nv, g.as_ref(), &[], &bo, 3);
        assert_eq!(o.len(), 2);
        assert!(o.iter().all(|x| x.2.v_v0.is_finite() && x.2.r_r0.is_finite()) && ms.is_finite() && ms >= 0.0);
        println!("{ten}: {:?} {ms:.4} ms/khung", o.iter().map(|x| (x.0.as_str(), x.2.v_v0, x.2.r_r0, x.2.lat, x.2.loi_mm)).collect::<Vec<_>>());
        v.push(o.iter().map(|x| x.2.v_v0).collect::<Vec<_>>());
    }
    for k in 0..2 {
        assert!(v[1][k] >= v[0][k] - 1e-4 && v[2][k] >= v[0][k] - 1e-4, "gập {k}: LBS/DQS/CoR V {:?}", v.iter().map(|x| x[k]).collect::<Vec<_>>());
    }
}

/// Khung không đủ VRM: cổng trượt "tu_the" (không panic), thời gian NaN, bảng vẫn in được.
#[test]
fn khung_thieu_vrm_khong_panic() {
    let nv = gia::nhan_vat_gia(12, 25);
    let g = gan_theo(CachGan::Dqs);
    let d = so_sanh_cach("DQS", &nv, &g, &[], &CauHinhCong::default(), 1);
    assert!(!d.n.dat && d.n.chung.truot.iter().any(|s| s.starts_with("tu_the")) && d.ms_khung.is_nan());
    assert!(bang_tom_tat(&[d.clone()]).contains("| DQS |") && bang_tu_the(&[d.clone()]).contains("khuyu_45") && bang_vung(&[d.clone()]).contains("vùng") && bang_truot_p(&[d]).contains("chỉ số"));
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1"]
fn so_sanh_antonia_in_bang() {
    let nv = antonia();
    let phu = xuong_phu::chuoi::mac_dinh();
    // DA-5.2: "+phụ" = xương phụ MẶC ĐỊNH (#14, 206 xương), cổng nền v5. Bảng cũ (V1, nền v4) ở biên bản DA-1.8.
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&nv).expect("thêm xương phụ");
    let ch = CauHinhCong::default();
    let mut ds: Vec<DongSoSanh> = Vec::new();
    for (bat, nvx, p) in [(true, &nvp, &phu[..]), (false, &nv, &[][..])] {
        for (c, ten) in BA {
            let g = gan_theo(c);
            let ten = format!("{ten}{}", if bat { "+phụ" } else { "" });
            let d = so_sanh_cach(&ten, nvx, &g, p, &ch, 20);
            eprintln!("xong {ten}: N {} P {}", d.n.o.iter().filter(|o| o.truot.is_empty()).count(), d.p.o.iter().filter(|o| o.truot.is_empty()).count());
            assert_eq!(d.n.o.len(), 67, "{ten}: {:?}", d.n.chung.truot);
            ds.push(d);
        }
    }
    println!("k = {} (NEN_K), luồng gắn da = 1\n\n{}\n{}\n{}\n{}", ch.k, bang_tom_tat(&ds), bang_truot_p(&ds), bang_tu_the(&ds), bang_vung(&ds));
}
