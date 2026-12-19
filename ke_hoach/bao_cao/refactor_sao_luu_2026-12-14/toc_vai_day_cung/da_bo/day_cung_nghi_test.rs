//! `day_cung_nghi`: hộp cứng cắm vào cầu giả → hết xuyên; mảnh không xuyên → không bị dời.

use xuong_vai::day_cung_nghi::day_cung_nghi;
use xuong_vai::kieu::{BoDo, LoaiManh, Manh, TruongKc, Vec3};

struct Cau(f32);
impl TruongKc for Cau {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        (p.length() - self.0, if p.length() > 1e-9 { p.normalize() } else { Vec3::Y })
    }
}

/// Lưới 5×5×5 đỉnh của hộp cạnh 0,1 tâm `tam`.
fn hop(ten: &str, tam: Vec3, loai: LoaiManh) -> Manh {
    let dinh = (0..125).map(|i| tam + Vec3::new((i % 5) as f32, (i / 5 % 5) as f32, (i / 25) as f32) * 0.025 - Vec3::splat(0.05)).collect();
    Manh { ten: ten.into(), dinh, loai, ..Default::default() }
}

#[test]
fn hop_cam_vao_cau_het_xuyen() {
    let kc = Cau(0.2);
    let mut bo = BoDo { manh: vec![hop("mu", Vec3::new(0.0, 0.22, 0.0), LoaiManh::Cung), hop("ao", Vec3::new(0.0, 0.22, 0.0), LoaiManh::Om)], ..Default::default() };
    let ao0 = bo.manh[1].dinh.clone();
    let r = day_cung_nghi(&mut bo, &kc);
    assert_eq!(r.len(), 1);
    assert!(r[0].truoc > 0 && r[0].sau == 0, "{r:?}");
    assert!(bo.manh[0].dinh.iter().all(|p| kc.kc(*p).0 >= 0.0));
    assert_eq!(bo.manh[1].dinh, ao0, "mảnh không phải Cứng giữ nguyên");
}

#[test]
fn manh_khong_xuyen_khong_bi_doi() {
    let mut bo = BoDo { manh: vec![hop("mu", Vec3::new(0.0, 0.4, 0.0), LoaiManh::Cung)], ..Default::default() };
    let cu = bo.manh[0].dinh.clone();
    assert!(day_cung_nghi(&mut bo, &Cau(0.2)).is_empty());
    assert_eq!(bo.manh[0].dinh, cu);
}

#[test]
fn vo_cau_nho_hon_than_duoc_no_het_xuyen() {
    // Vỏ cầu bán kính 0,19 bao quanh gốc, thân là cầu 0,2: mọi đỉnh xuyên, tịnh tiến không giải được → nở.
    let kc = Cau(0.2);
    let dinh: Vec<Vec3> = (0..200).map(|i| {
        let (a, b) = (i as f32 * 2.399963, (i as f32 / 100.0 - 1.0).clamp(-1.0, 1.0).acos());
        Vec3::new(b.sin() * a.cos(), b.cos(), b.sin() * a.sin()) * 0.19
    }).collect();
    let mut bo = BoDo { manh: vec![Manh { ten: "mu".into(), dinh, loai: LoaiManh::Cung, ..Default::default() }], ..Default::default() };
    let r = day_cung_nghi(&mut bo, &kc);
    assert!(r[0].truoc == 200 && r[0].sau == 0 && r[0].he_no > 1.05, "{r:?}");
    assert!(bo.manh[0].dinh.iter().all(|p| kc.kc(*p).0 >= 0.0));
}
