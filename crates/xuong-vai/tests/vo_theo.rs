//! VỎ ĐI THEO (`vo_theo`, VAI-3.6 vòng 3) trên thân giả: váy nón (vỏ có ghim) + một vỏ rời nhỏ cạnh vải + một vỏ
//! rời sát thân. Kiểm: vỏ rời không vào proxy mô phỏng (trừ 3 đỉnh neo mỗi tam giác thân sao), tư thế nghỉ dựng
//! lại đúng mọi đỉnh đẹp, proxy dịch cứng thì vỏ theo vải dịch đúng như thế, đỉnh neo không có ràng buộc kéo.

use xuong_kieu::kieu::Vec3;
use xuong_vai::gia::{self, ong};
use xuong_vai::kieu::{LoaiManh, Manh, ThamSoVai, ThanMac};
use xuong_vai::proxy::ap_proxy;
use xuong_vai::vai_rong::thu_khoi_tao_voi;

/// Tam giác nhỏ quanh `c` (cạnh ~1 cm) thêm vào lưới.
fn them_tam(dinh: &mut Vec<Vec3>, tam: &mut Vec<[u32; 3]>, c: Vec3) {
    let g = dinh.len() as u32;
    dinh.extend([c, c + Vec3::new(0.01, 0.0, 0.0), c + Vec3::new(0.0, 0.01, 0.0)]);
    tam.push([g, g + 1, g + 2]);
}

#[test]
fn vo_roi_di_theo_khong_mo_phong() {
    let t = gia::than_tru();
    let than = ThanMac { dinh: &t.dinh, tam: &t.tam, khung: &t.khung, da: &t.da, moc: &t.moc };
    let (mut dinh, mut tam) = ong(0.25, gia::R_THAN + 0.005, 0.6, 1.0, 24, 8);
    let n_vay = dinh.len();
    // Vỏ rời cạnh mép dưới váy (xa thân), và vỏ rời cách thân 2 cm (> ngưỡng ghim), trên eo (xa vải).
    them_tam(&mut dinh, &mut tam, Vec3::new(0.0, 0.58, 0.26));
    them_tam(&mut dinh, &mut tam, Vec3::new(gia::R_THAN + 0.02, 1.3, 0.0));
    let m = Manh { ten: "vay".into(), dinh: dinh.clone(), tam, loai: LoaiManh::Rong, ..Default::default() };
    let (mp, _) = thu_khoi_tao_voi(&m, &than, &ThamSoVai::default(), 0.2, 0.0).expect("khởi tạo");
    // Proxy = váy + 3 đỉnh neo mỗi tam giác thân được sao (vỏ gần thân); vỏ cạnh vải không thêm đỉnh.
    let them = mp.vai.x.len() - n_vay;
    assert!(them >= 3 && them % 3 == 0 && them <= 9, "số đỉnh neo {them}");
    let neo: Vec<u32> = (n_vay as u32..mp.vai.x.len() as u32).collect();
    assert!(neo.iter().all(|i| mp.ghim.dinh.contains(i)), "đỉnh neo phải được ghim");
    assert!(mp.keo.iter().all(|k| !neo.contains(&k.a) && !neo.contains(&k.b)), "đỉnh neo không có ràng buộc kéo");
    assert!(mp.ghim.dinh.windows(2).all(|w| w[0] < w[1]), "ghim tăng dần");
    let dep = ap_proxy(&mp.proxy, &mp.proxy.dinh);
    let lech = dep.iter().zip(&dinh).map(|(a, b)| a.distance(*b)).fold(0.0f32, f32::max);
    assert!(lech < 1e-5, "dựng lại nghỉ lệch {lech}");
    // Dịch cứng cả proxy: mọi đỉnh đẹp dịch đúng như thế.
    let d = Vec3::new(0.03, -0.02, 0.01);
    let x: Vec<Vec3> = mp.proxy.dinh.iter().map(|p| *p + d).collect();
    let dep2 = ap_proxy(&mp.proxy, &x);
    let lech2 = dep2.iter().zip(&dinh).map(|(a, b)| (*a - *b - d).length()).fold(0.0f32, f32::max);
    assert!(lech2 < 1e-5, "dịch cứng lệch {lech2}");
}

/// `day_dep`: thân dời 2 cm sang +x (váy đứng yên) → lưới hiển thị cắm vào thân; sau đẩy mọi đỉnh cách thân
/// ≥ KHE_DEP − dung sai, đỉnh xa thân giữ nguyên bit.
#[test]
fn day_dep_day_luoi_hien_thi_ra_khoi_than() {
    use xuong_va_cham::kc_luoi::KcLuoi;
    use xuong_vai::day_dep::{DayDep, KHE_DEP};
    use xuong_vai::kieu::TruongKc;
    let t = gia::than_tru();
    let than = ThanMac { dinh: &t.dinh, tam: &t.tam, khung: &t.khung, da: &t.da, moc: &t.moc };
    let (dinh, tam) = ong(0.25, gia::R_THAN + 0.005, 0.6, 1.0, 24, 8);
    let m = Manh { ten: "vay".into(), dinh, tam, loai: LoaiManh::Rong, ..Default::default() };
    let (mp, _) = thu_khoi_tao_voi(&m, &than, &ThamSoVai::default(), 0.2, 0.0).expect("khởi tạo");
    let mut day = DayDep::moi(&mp, &t.dinh, &t.tam).expect("dựng đẩy");
    let doi: Vec<Vec3> = t.dinh.iter().map(|p| *p + Vec3::new(0.02, 0.0, 0.0)).collect();
    let kc = KcLuoi::moi(&doi, &t.tam);
    let truoc = ap_proxy(&mp.proxy, &mp.vai.x);
    assert!(truoc.iter().any(|p| kc.kc(*p).0 < -0.005), "ca thử phải có đỉnh xuyên");
    let (sau, _) = day.dinh(&mp, &doi, &t.tam);
    let min = sau.iter().map(|p| kc.kc(*p).0).fold(f32::INFINITY, f32::min);
    assert!(min >= KHE_DEP - 1e-4, "sau đẩy còn kc {min}");
    let giu = truoc.iter().zip(&sau).filter(|(a, _)| kc.kc(**a).0 > 0.05).all(|(a, b)| a.to_array() == b.to_array());
    assert!(giu, "đỉnh xa thân phải giữ nguyên bit");
}
