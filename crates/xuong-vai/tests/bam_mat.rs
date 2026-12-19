//! Test đơn vị bám mặt thân (`bam_mat`) trên dữ liệu giả (`gia::than_tru`, `gia::ao_tru`, ống tự dựng): dựng lại
//! đúng ở nghỉ, theo đúng phép cứng và phép giãn của thân (vượt ≈ 0), lọc hướng giữ hai đỉnh kề cùng một "chân",
//! đỉnh trùng chung chỗ bám, lặp lại từng bit, loang độ dời đẩy, trọng số mượt.

use xuong_kieu::kieu::{Mat4, Quat};
use xuong_vai::bam_mat::{BamMat, NhoBam, ThamSoBamMat};
use xuong_vai::bam_mat_da::{da_muot, ThamSoDaMuot};
use xuong_vai::bam_mat_day::{day_tron, LoangDay, NhoDayTron};
use xuong_vai::bam_poisson::{BamPoisson, NhoPoisson};
use xuong_vai::giai_lap::{LapLuoi, ThamSoLap};
use xuong_vai::gia::{ao_tru, ong, than_tru};
use xuong_vai::gian_vuot::{do_vuot, ThamSoVuot, ThanNghi};
use xuong_vai::kieu::{Da, Vec3};

fn bam_ao_tru() -> (xuong_vai::gia::ThanGia, xuong_vai::kieu::Manh, BamMat) {
    let (t, a) = (than_tru(), ao_tru());
    let b = BamMat::moi(&a.dinh, &a.tam, &t.mac(), &ThamSoBamMat::default());
    (t, a, b)
}

/// Chạy một khung với mọi xương cùng ma trận `m` (thân biến đổi bằng `m`), không đẩy.
fn mot_khung(t: &xuong_vai::gia::ThanGia, a: &xuong_vai::kieu::Manh, b: &BamMat, m: Mat4) -> (Vec<Vec3>, Vec<Vec3>) {
    let mt = vec![m; t.khung.xuong.len()];
    let than: Vec<Vec3> = t.dinh.iter().map(|&p| m.transform_point3(p)).collect();
    let mut ra = Vec::new();
    b.khung(&a.dinh, &mt, &than, &t.tam, &mut NhoBam::default(), &mut ra, |_| {});
    (than, ra)
}

#[test]
fn nghi_dung_lai_dung_dinh_goc() {
    let (t, a, b) = bam_ao_tru();
    assert!(b.pha.iter().all(|&x| x == 1.0), "áo trụ cách 5 mm phải bám hẳn");
    let (_, ra) = mot_khung(&t, &a, &b, Mat4::IDENTITY);
    let lech = ra.iter().zip(&a.dinh).map(|(x, y)| x.distance(*y)).fold(0.0f32, f32::max);
    assert!(lech < 1e-5, "lệch ở nghỉ {lech}");
}

#[test]
fn theo_phep_cung() {
    let (t, a, b) = bam_ao_tru();
    let m = Mat4::from_rotation_translation(Quat::from_rotation_x(0.4) * Quat::from_rotation_y(-0.7) * Quat::from_rotation_z(0.2), Vec3::new(0.1, -0.2, 0.3));
    let (_, ra) = mot_khung(&t, &a, &b, m);
    let lech = ra.iter().zip(&a.dinh).map(|(x, y)| x.distance(m.transform_point3(*y))).fold(0.0f32, f32::max);
    assert!(lech < 1e-4, "lệch phép cứng {lech}");
}

#[test]
fn gian_theo_than_vuot_gan_khong() {
    let (t, a, b) = bam_ao_tru();
    // Giãn dọc trục 20 %, ép ngang 10 % quanh tâm áo (thân và LBS cùng phép).
    let c = Vec3::new(0.0, 1.2, 0.0);
    let m = Mat4::from_translation(c) * Mat4::from_scale(Vec3::new(0.9, 1.2, 0.9)) * Mat4::from_translation(-c);
    let (than, ra) = mot_khung(&t, &a, &b, m);
    let tn = ThanNghi::moi(&t.dinh, &t.tam);
    let v = do_vuot(&tn, &than, &a.dinh, &ra, &a.tam, &ThamSoVuot { l0_toi_thieu: 1e-3, ..Default::default() });
    assert!(v.vuot_max < 0.01, "vượt max {}", v.vuot_max);
}

#[test]
fn loc_huong_giu_mot_chan() {
    // Hai "chân" ống r 5 cm ở x = ±6 cm (khe 2 cm); áo ống r 5,5 cm quanh chân trái.
    let (mut dinh, mut tam) = ong(0.05, 0.05, 0.0, 0.4, 32, 9);
    let n0 = dinh.len() as u32;
    dinh.iter_mut().for_each(|p| p.x -= 0.06);
    let (d2, t2) = ong(0.05, 0.05, 0.0, 0.4, 32, 9);
    dinh.extend(d2.iter().map(|p| *p + Vec3::new(0.06, 0.0, 0.0)));
    tam.extend(t2.iter().map(|t| t.map(|i| i + n0)));
    let da = Da { con_tro: (0..=dinh.len() as u32).collect(), xuong: vec![0; dinh.len()], trong_so: vec![1.0; dinh.len()] };
    let g = than_tru();
    let than = xuong_vai::kieu::ThanMac { dinh: &dinh, tam: &tam, khung: &g.khung, da: &da, moc: &[] };
    let (mut ao, ao_tam) = ong(0.055, 0.055, 0.05, 0.35, 32, 7);
    ao.iter_mut().for_each(|p| p.x -= 0.06);
    let b = BamMat::moi(&ao, &ao_tam, &than, &ThamSoBamMat::default());
    let so_trai = tam.len() as u32 / 2;
    assert!(b.cho.iter().all(|c| c.tam < so_trai), "đỉnh áo chân trái bám sang chân phải");
}

#[test]
fn dinh_trung_chung_cho_bam_va_lap_lai_bit() {
    let (t, mut a) = (than_tru(), ao_tru());
    // Nhân đôi đỉnh 0 (đường may): tam giác đầu trỏ sang bản sao.
    a.dinh.push(a.dinh[0]);
    let k = a.dinh.len() as u32 - 1;
    a.tam[0] = a.tam[0].map(|i| if i == 0 { k } else { i });
    let ts = ThamSoBamMat::default();
    let b1 = BamMat::moi(&a.dinh, &a.tam, &t.mac(), &ts);
    let b2 = BamMat::moi(&a.dinh, &a.tam, &t.mac(), &ts);
    assert_eq!(b1.cho[0], b1.cho[k as usize]);
    assert_eq!(b1, b2, "dựng lại phải trùng từng bit");
}

#[test]
fn loang_giu_do_doi_va_lan_ra() {
    // Dải 1 chiều 10 đỉnh (tam giác suy biến chỉ để có cạnh): đỉnh 5 bị đẩy 10 mm.
    let tam: Vec<[u32; 3]> = (0..9).map(|i| [i, i + 1, i + 1]).collect();
    let dai: Vec<u32> = (0..10).collect();
    let l = LoangDay::moi(&tam, &dai);
    let truoc = vec![Vec3::ZERO; 10];
    let mut sau = truoc.clone();
    sau[5] = Vec3::new(0.0, 0.01, 0.0);
    l.ap(&truoc, &mut sau, 3, &mut Vec::new(), &mut Vec::new());
    assert!(sau[5].y >= 0.01 - 1e-7, "đỉnh bị đẩy phải giữ độ dời");
    assert!(sau[4].y > 0.0 && sau[6].y > 0.0 && sau[4].y < 0.01, "đỉnh kề phải được nâng một phần");
    assert_eq!(sau[0], Vec3::ZERO, "đỉnh xa hơn số vòng không đổi");
}

#[test]
fn trong_so_muot_chuan_hoa_va_lien_tuc() {
    let t = than_tru();
    let ao: Vec<Vec3> = (0..50).map(|i| Vec3::new(0.15, 0.95 + 0.01 * i as f32, 0.0)).collect();
    let kc: Vec<f32> = ao.iter().map(|_| 0.05).collect();
    let da = da_muot(&ao, &kc, &t.dinh, &t.da, &ThamSoDaMuot::default());
    for i in 0..ao.len() {
        let s: f32 = da.hang(i).1.iter().sum();
        assert!((s - 1.0).abs() < 1e-5, "Σw = {s}");
    }
    let w = |i: usize, x: u32| da.hang(i).0.iter().zip(da.hang(i).1).find(|e| *e.0 == x).map_or(0.0, |e| *e.1);
    for i in 1..ao.len() {
        for x in 0..t.khung.xuong.len() as u32 {
            assert!((w(i, x) - w(i - 1, x)).abs() < 0.1, "trọng số nhảy giữa hai điểm cách 1 cm");
        }
    }
}

#[test]
fn poisson_theo_gian_da_khi_bam_hong() {
    // Đỉnh "bám" đứng yên ở nghỉ (pha 0, như LBS hỏng) còn thân giãn: Poisson theo cạnh phải kéo cạnh áo giãn theo da.
    let (t, a, b) = bam_ao_tru();
    let c = Vec3::new(0.0, 1.2, 0.0);
    let m = Mat4::from_translation(c) * Mat4::from_scale(Vec3::new(0.9, 1.3, 0.9)) * Mat4::from_translation(-c);
    let than: Vec<Vec3> = t.dinh.iter().map(|&p| m.transform_point3(p)).collect();
    let tn = ThanNghi::moi(&t.dinh, &t.tam);
    let p = BamPoisson::moi(&a.dinh, &tn, &b.lap, ThamSoLap { vong_cg: 400, ..Default::default() });
    let ts = ThamSoVuot { l0_toi_thieu: 1e-3, ..Default::default() };
    let truoc = do_vuot(&tn, &than, &a.dinh, &a.dinh, &a.tam, &ts);
    let (mut ra, pha) = (a.dinh.clone(), vec![0.0; a.dinh.len()]);
    p.khung(&than, &t.tam, &a.dinh, &pha, &mut ra, &mut NhoPoisson::default());
    let sau = do_vuot(&tn, &than, &a.dinh, &ra, &a.tam, &ts);
    assert!(truoc.vuot_max > 0.1 && sau.vuot_max < 0.01, "vượt trước {} sau p99 {} max {}", truoc.vuot_max, sau.vuot_p99, sau.vuot_max);
}

#[test]
fn day_tron_giu_do_doi_trai_doc_va_lap_lai_bit() {
    // Dải 60×2 đỉnh cách 1,5 mm: "đẩy" nâng đỉnh x < 15 mm lên y ≥ 30 mm. Đẩy trơn: đỉnh bị đẩy giữ ≥ 30 mm, dốc trải
    // xa (cạnh giãn ít hơn nhiều so với bước nhảy một cạnh), hai lần chạy trùng từng bit.
    let m = 60u32;
    let truoc: Vec<Vec3> = (0..2 * m).map(|i| Vec3::new((i % m) as f32 * 1.5e-3, 0.0, (i / m) as f32 * 1.5e-3)).collect();
    let tam: Vec<[u32; 3]> = (0..m - 1).flat_map(|i| [[i, i + 1, m + i + 1], [i, m + i + 1, m + i]]).collect();
    let lap = LapLuoi::moi(truoc.len(), &tam, None);
    let mut day = |d: &mut [Vec3]| d.iter_mut().filter(|p| p.x < 0.015).for_each(|p| p.y = p.y.max(0.03));
    let chay = |day: &mut dyn FnMut(&mut [Vec3])| {
        let mut ra = truoc.clone();
        let mut nho = NhoDayTron::default();
        for _ in 0..20 {
            ra.copy_from_slice(&truoc);
            day_tron(&lap, &ThamSoLap::default(), &truoc, &mut ra, 3, &mut nho, &mut |d: &mut [Vec3]| day(d));
        }
        ra
    };
    let (r1, r2) = (chay(&mut day), chay(&mut day));
    assert!(r1.iter().zip(&r2).all(|(x, y)| x.to_array().map(f32::to_bits) == y.to_array().map(f32::to_bits)));
    assert!(r1.iter().zip(&truoc).filter(|(_, q)| q.x < 0.015).all(|(p, _)| p.y >= 0.03 - 1e-6), "đỉnh bị đẩy phải giữ độ dời");
    let gian = tam.iter().flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])])
        .map(|(a, b)| r1[a as usize].distance(r1[b as usize]) / truoc[a as usize].distance(truoc[b as usize]) - 1.0).fold(0.0f32, f32::max);
    assert!(gian < 1.0, "giãn cạnh max {gian} (nhảy một cạnh ≈ 19)");
}
