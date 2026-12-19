//! Kiểm chặn "động tác không phải chạy thì không có khung bay" (khung không điểm tì nào đã khai chạm VÀ cao ≤ 0,5 mm).
use xuong_dong::gia::{khung_gia, tinh_tien_tu_doi_tg_nghi};
use xuong_dong_do::bao_cao::ly_do_truot;
use xuong_dong_do::gia::{cham_ca_clip, ra_nghi_gia};
use xuong_dong_do::kieu::*;

const N: usize = 10;

/// Clip đứng yên; khai chạm hai chân chỉ cho các khung 0..=`den` (khung sau đó "bỏ khai").
fn clip(k: &BoKhung, ten: &str, den: usize) -> DongTacRa {
    let mut ra = ra_nghi_gia(k, N);
    ra.cd.ten = ten.into();
    ra.cham = cham_ca_clip(k, Ben::Trai, N);
    ra.cham.extend(cham_ca_clip(k, Ben::Phai, N));
    for c in ra.cham.iter_mut() {
        c.den = den;
    }
    ra
}

fn lyd(k: &BoKhung, ra: &DongTacRa) -> (KetQuaDo, Vec<&'static str>) {
    let n = nguong_cho(&ra.cd.ten);
    let (kq, _) = do_tat_ca(k, ra, &n);
    let ld = ly_do_truot(&kq, &n);
    (kq, ld)
}

#[test]
fn bo_khai_cham_3_khung_fail_khung_bay() {
    let k = khung_gia(0, true, &[]);
    for ten in ["dung_nghi", "quay_nguoi", "ngoi", "di_bo"] {
        let (kq, ld) = lyd(&k, &clip(&k, ten, N - 4));
        assert_eq!(kq.so_khung_bay, 3, "{ten}");
        assert!(ld.contains(&"khung_bay"), "{ten}: {ld:?}");
    }
}

#[test]
fn chay_co_pha_bay_khong_chiu_khung_bay() {
    let k = khung_gia(0, true, &[]);
    let (kq, ld) = lyd(&k, &clip(&k, "chay", N - 4));
    assert_eq!(kq.so_khung_bay, 3);
    assert!(!ld.contains(&"khung_bay"), "{ld:?}");
}

#[test]
fn chan_ho_san_2mm_co_khai_cham_van_fail() {
    let k = khung_gia(0, true, &[]);
    let mut ra = clip(&k, "dung_nghi", N - 1);
    for ten in [TenVrm::LeftFoot, TenVrm::RightFoot] {
        let x = k.vrm_xuong(ten).unwrap();
        for f in 0..N {
            let o = ra.cd.o(f, x);
            ra.cd.tinh_tien[o] = tinh_tien_tu_doi_tg_nghi(&k, x, V3::Y * 0.002);
        }
    }
    let (kq, ld) = lyd(&k, &ra);
    assert_eq!(kq.so_khung_bay, N, "{kq:?}");
    assert!(ld.contains(&"khung_bay"), "{ld:?}");
}

/// Clip KHÔNG khai chạm nào, hai chân nhấc 2 mm (có khung bay thật, như test chan_ho_san_2mm).
fn clip_khong_cham(k: &BoKhung, ten: &str) -> DongTacRa {
    let mut ra = ra_nghi_gia(k, N);
    ra.cd.ten = ten.into();
    ra.cham.clear();
    for tn in [TenVrm::LeftFoot, TenVrm::RightFoot] {
        let x = k.vrm_xuong(tn).unwrap();
        for f in 0..N {
            let o = ra.cd.o(f, x);
            ra.cd.tinh_tien[o] = tinh_tien_tu_doi_tg_nghi(k, x, V3::Y * 0.002);
        }
    }
    ra
}

#[test]
fn thu_bien_do_mien_khung_bay_con_ten_khac_van_fail() {
    let k = khung_gia(0, true, &[]);
    // thu_bien_do: miễn khung_bay (không chấm), dù clip không khai chạm và có khung bay
    let (kq, ld) = lyd(&k, &clip_khong_cham(&k, "thu_bien_do"));
    assert!(kq.so_khung_bay > 0, "clip phải có khung bay: {kq:?}");
    assert!(!ld.contains(&"khung_bay"), "thu_bien_do: {ld:?}");
    // các tên còn lại: cùng clip phải FAIL khung_bay
    for ten in ["tho", "dung_nghi", "quay_nguoi", "ngoi", "di_bo", "xyz"] {
        let (kq, ld) = lyd(&k, &clip_khong_cham(&k, ten));
        assert!(kq.so_khung_bay > 0, "{ten}: {kq:?}");
        assert!(ld.contains(&"khung_bay"), "{ten}: {ld:?}");
    }
}

#[test]
fn doan_ti_ghe_cua_ngoi_khong_bi_dem() {
    let k = khung_gia(0, true, &[]);
    let mut ra = clip(&k, "ngoi", 1); // khung 2..=9 không khai chạm
    ra.moc = vec![("cham_ghe".into(), 2.0 / ra.cd.fps as f64), ("roi_ghe".into(), 9.0 / ra.cd.fps as f64)];
    // Mông phải THẬT SỰ ở mặt ghế (hình học xác nhận): cao_ghe = độ cao đáy chậu của tư thế nghỉ giả.
    let y = xuong_dong_do::ghe::day_chau_tu(&k, &ra.cd, 2, &xuong_dong::xoay_tg::the_gioi_d(&k, &ra.cd, 2)).unwrap().y;
    ra.cd.meta.insert("cao_ghe".into(), format!("{y:?}"));
    let (kq, ld) = lyd(&k, &ra);
    assert_eq!(kq.so_khung_bay, 0, "{kq:?}");
    assert!(!ld.contains(&"khung_bay"), "{ld:?}");
    // đối chứng: không mốc ghế thì 8 khung bị coi là bay
    ra.moc.clear();
    assert_eq!(lyd(&k, &ra).0.so_khung_bay, 8);
}
