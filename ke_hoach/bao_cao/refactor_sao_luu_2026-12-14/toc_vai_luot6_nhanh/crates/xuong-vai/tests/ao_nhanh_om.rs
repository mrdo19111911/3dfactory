//! Đường nhanh của app trên dữ liệu giả (nhanh, không `#[ignore]`): `AoNhanh` bật/bước/tắt mô phỏng mảnh Rộng
//! (`bat_mo_phong`/`buoc`/`tat_mo_phong`) và lớp đẩy mảnh Ôm (`om_nhanh::DayOm`, `bat_day_om`/`tat_day_om`),
//! `ghi_de` báo đúng mảnh app phải ghi đè; luật đẩy: hết xuyên vật lạ, không gai (giãn ≤ nón `DOC_DAY`), không
//! đụng phần xa.

use xuong_kieu::kieu::Mat4;
use xuong_vai::ao_nhanh::{AoNhanh, BoRong};
use xuong_vai::chuyen_trong_so::{chuyen_trong_so, da_mot_xuong};
use xuong_vai::gia::{ao_tru, ong, than_tru, vay_non, ThanGia};
use xuong_vai::kieu::{BoDo, Da, Vec3, KHOANG_HO};
use xuong_vai::om_nhanh::{DayOm, DOC_DAY};
use xuong_vai::om_truong::TruongDa;

#[test]
fn ao_nhanh_bat_buoc_tat() {
    let t = than_tru();
    let than = t.mac();
    let mut manh = vec![ao_tru(), vay_non()];
    for m in &mut manh {
        m.da = Some(chuyen_trong_so(m, &than));
    }
    let bo = BoDo { ten: "gia".into(), manh, ..Default::default() };
    let mut ao = AoNhanh::moi(&bo, &than);
    assert!(ao.ghi_de().is_empty());
    let mt = vec![Mat4::IDENTITY; t.khung.xuong.len()];
    assert!(ao.buoc(&mt, 1.0 / 60.0).is_empty(), "tắt hết → không ghi đè gì");

    ao.bat_mo_phong(BoRong::moi(&bo, &than));
    assert_eq!(ao.ghi_de(), vec![1]);
    ao.bat_day_om(DayOm::moi(&bo, &than));
    assert_eq!(ao.ghi_de(), vec![0, 1]);
    for _ in 0..3 {
        let ra: Vec<(usize, Vec<Vec3>)> = ao.buoc(&mt, 1.0 / 60.0).into_iter().map(|(i, d)| (i, d.to_vec())).collect();
        let mut chi: Vec<usize> = ra.iter().map(|x| x.0).collect();
        chi.sort_unstable();
        assert_eq!(chi, ao.ghi_de());
        for (i, d) in &ra {
            assert_eq!(d.len(), bo.manh[*i].dinh.len());
            assert!(d.iter().all(|p| p.is_finite()), "mảnh {i} có đỉnh không hữu hạn");
        }
        // Ôm ở dáng nghỉ: khe tương đối f0 → không đẩy (đi đúng LBS = đỉnh nghỉ).
        let om = &ra.iter().find(|x| x.0 == 0).expect("ôm").1;
        let lech = om.iter().zip(&bo.manh[0].dinh).map(|(a, b)| a.distance(*b)).fold(0.0f32, f32::max);
        assert!(lech < 1e-4, "ôm dáng nghỉ lệch {lech}");
    }
    assert!(ao.tat_day_om().is_some());
    assert_eq!(ao.ghi_de(), vec![1]);
    assert!(ao.tat_mo_phong().is_some());
    assert!(ao.ghi_de().is_empty());
    assert!(ao.buoc(&mt, 1.0 / 60.0).is_empty());
}

/// Thân giả hai ống (pháp tuyến ra): ống nhà r 0,05 (xương 0), ống lạ r 0,03 tâm x = 0,4 (xương 1).
fn than_hai_ong() -> ThanGia {
    let (mut dinh, mut tam) = ong(0.05, 0.05, 0.9, 1.5, 32, 61);
    let (d2, t2) = ong(0.03, 0.03, 1.05, 1.35, 20, 31);
    let n0 = dinh.len() as u32;
    let n1 = d2.len();
    dinh.extend(d2.into_iter().map(|p| p + Vec3::new(0.4, 0.0, 0.0)));
    tam.extend(t2.into_iter().map(|t| t.map(|k| k + n0)));
    let n = dinh.len();
    let da = Da { con_tro: (0..=n as u32).collect(), xuong: (0..n).map(|i| u32::from(i >= n - n1)).collect(), trong_so: vec![1.0; n] };
    ThanGia { dinh, tam, khung: than_tru().khung, da, moc: Vec::new() }
}

#[test]
fn day_om_het_xuyen_khong_gai() {
    // Áo r = 0,105 (y 1,0 → 1,4) quanh ống nhà r = 0,05 (áo không bị kẹp giữa hai vật).
    let ao = ao_tru();
    let da = da_mot_xuong(ao.dinh.len(), 0);
    let t = than_hai_ong();
    let mut d = DayOm::tu_truong(TruongDa::moi(&t.mac()), &[(0, &ao.dinh, &ao.tam, &da)]);
    // Ống lạ (xương 1) dời vào sườn áo: tâm x = 0,13 → mặt ống tới x = 0,10 < 0,105.
    let mt = vec![Mat4::IDENTITY, Mat4::from_translation(Vec3::new(-0.27, 0.0, 0.0)), Mat4::IDENTITY];
    let ra = d.buoc(&mt)[0].1.to_vec();
    assert!(d.so_day > 0);
    let la = |p: Vec3| if (1.05..=1.35).contains(&p.y) { Vec3::new(p.x - 0.13, 0.0, p.z).length() - 0.03 } else { 1.0 };
    let truoc = ao.dinh.iter().map(|&p| la(p)).fold(f32::INFINITY, f32::min);
    let sau = ra.iter().map(|&p| la(p)).fold(f32::INFINITY, f32::min);
    assert!(truoc < -0.004, "dữ liệu giả phải xuyên trước: {truoc}");
    assert!(sau >= 0.0, "còn xuyên {sau}");
    assert!(sau >= KHOANG_HO - 0.003, "khe sau đẩy {sau}");
    // Không gai: giãn cạnh ≤ nón √(1 + DOC²) − 1 (+ sai số cong).
    let mut gian = 0.0f32;
    for t in &ao.tam {
        for k in 0..3 {
            let (a, b) = (t[k] as usize, t[(k + 1) % 3] as usize);
            gian = gian.max(ra[a].distance(ra[b]) / ao.dinh[a].distance(ao.dinh[b]) - 1.0);
        }
    }
    assert!(gian <= (1.0 + DOC_DAY * DOC_DAY).sqrt() - 1.0 + 0.02, "giãn {gian}");
    // Phía xa (x < 0) không đụng; áo vẫn ngoài ống nhà.
    assert!(ra.iter().zip(&ao.dinh).filter(|(_, p)| p.x < 0.0).all(|(a, b)| a.distance(*b) < 1e-6));
    assert!(ra.iter().all(|&p| p.x * p.x + p.z * p.z > 0.05 * 0.05));
}
