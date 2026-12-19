//! G-10 R7 lõi `day_mat` ("chia nhỏ rồi nâng") trên da giả: mặt cầu R 90 mm (+ cục nhô / tấm mỏng / mặt đối diện ở bài xuyên).
use xuong_toc::day_mat::{day_mat, nang_mat, Chia, DoMat, CANH_CHIA, NANG_TRAN};
use xuong_toc::kieu::{Quat, TruongKc, Vec3};

const R: f32 = 0.09;
const KHE: f32 = 0.0005;

/// Cầu R, kèm (tuỳ chọn) cục nhô cầu nhỏ: kc = min(cầu, cục) vẫn 1-Lipschitz.
struct Cau(Option<(Vec3, f32)>);

impl TruongKc for Cau {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        let (d, n) = (p.length() - R, p.normalize_or_zero());
        match self.0 {
            Some((c, r)) if (p - c).length() - r < d => ((p - c).length() - r, (p - c).normalize_or_zero()),
            _ => (d, n),
        }
    }
}

/// Cầu + tấm hộp (tâm, nửa kích thước) nhô khỏi cầu: kc = min(cầu, hộp), 1-Lipschitz.
struct Tam(Vec3, Vec3);

impl TruongKc for Tam {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        let (d, n) = (p.length() - R, p.normalize_or_zero());
        let q = (p - self.0).abs() - self.1;
        let h = q.max(Vec3::ZERO).length() + q.max_element().min(0.0);
        if h < d { (h, (p - self.0).normalize_or_zero()) } else { (d, n) }
    }
}

/// Cầu + mặt phẳng da ĐỐI DIỆN (phần trên y = `R + y_mat` là đặc): khe hẹp giữa hai mặt; kc = min(cầu, mặt phẳng).
struct Khe(f32);

impl TruongKc for Khe {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        let (d, n) = (p.length() - R, p.normalize_or_zero());
        let h = R + self.0 - p.y;
        if h < d { (h, -Vec3::Y) } else { (d, n) }
    }
}

struct Nan;
impl TruongKc for Nan {
    fn kc(&self, _: Vec3) -> (f32, Vec3) {
        (f32::NAN, Vec3::NAN)
    }
}

fn bit(v: &[Vec3]) -> Vec<[u32; 3]> {
    v.iter().map(|p| p.to_array().map(f32::to_bits)).collect()
}

/// Tam giác đều cạnh `l`, ba đỉnh ở bán kính `r` quanh hướng `h` (đơn vị), xoay `quay` rad.
fn tam_giac(l: f32, r: f32, h: Vec3, quay: f32) -> Vec<Vec3> {
    let al = (l / (3f32.sqrt() * r)).asin();
    let u = h.cross(Vec3::X).normalize_or(Vec3::Z);
    let v = h.cross(u);
    (0..3).map(|k| {
        let ph = quay + k as f32 * std::f32::consts::TAU / 3.0;
        (h * al.cos() + (u * ph.cos() + v * ph.sin()) * al.sin()) * r
    }).collect()
}

fn luoi_mot() -> (Vec<Vec3>, Vec<[u32; 3]>) {
    (tam_giac(0.040, R + 0.001, Vec3::Y, 0.0), vec![[0, 1, 2]])
}

fn tat_ca(_: Vec3) -> bool {
    true
}

/// Điểm thấp nhất (kc) trên lưới 1 mm của mọi tam giác.
fn thap_nhat(d: &[Vec3], t: &[[u32; 3]], da: &dyn TruongKc) -> f32 {
    let mut thap = f32::INFINITY;
    for tr in t {
        let v = tr.map(|i| d[i as usize]);
        let n = ((v[0].distance(v[1]).max(v[1].distance(v[2])).max(v[2].distance(v[0])) / 0.001).ceil() as usize).max(1);
        for i in 0..=n {
            for j in 0..=n - i {
                thap = thap.min(da.kc((v[0] * i as f32 + v[1] * j as f32 + v[2] * (n - i - j) as f32) / n as f32).0);
            }
        }
    }
    thap
}

fn canh_max(d: &[Vec3], t: &[[u32; 3]]) -> f32 {
    t.iter().flat_map(|tr| (0..3).map(move |k| (tr[k], tr[(k + 1) % 3]))).map(|(a, b)| d[a as usize].distance(d[b as usize])).fold(0.0, f32::max)
}

/// Không chia: `cha` rỗng, `tam` nguyên.
fn khong_chia(c: &Chia, t: &[[u32; 3]]) -> bool {
    c.cha.is_empty() && c.tam == t
}

#[test]
fn mat_vong_chia_roi_nang_du_khe_va_goi_lai_khong_doi() {
    let (d0, t) = luoi_mot();
    assert!(Cau(None).kc((d0[0] + d0[1] + d0[2]) / 3.0).0 < -0.0015, "đề: trọng tâm phải dưới da");
    let mut d = d0.clone();
    let (c, so) = day_mat(&mut d, &t, &Cau(None), KHE, &tat_ca);
    println!("{so:?}, {} tam giác", c.tam.len());
    assert_eq!((so.so_tam_xet, so.so_tam_thieu, so.so_tam_chia, so.so_tam_bo, so.so_tam_vuot), (1, 1, 1, 0, 0), "{so:?}");
    assert!(so.so_dinh_them == c.cha.len() && d.len() == d0.len() + c.cha.len() && c.goc.iter().all(|&g| g == 0), "{so:?}");
    assert!(canh_max(&d, &c.tam) <= CANH_CHIA * 1.2, "cạnh sau chia {:.4}", canh_max(&d, &c.tam));
    assert!(so.thieu_dau > 0.002 && so.nang_max <= NANG_TRAN && so.thieu_con <= 1e-5 && so.so_dinh_nang > 0, "{so:?}");
    assert_eq!(bit(&d[..3]), bit(&d0), "ba đỉnh cũ đã đủ khe: giữ nguyên");
    let thap = thap_nhat(&d, &c.tam, &Cau(None));
    assert!(thap >= 0.0002, "điểm thấp nhất cách da {:.3} mm", thap * 1e3);
    // thanh Chân tóc: lưới đã chia, nâng lại không đổi gì
    let truoc = bit(&d);
    let hai = nang_mat(&mut d, &c.tam, &Cau(None), KHE, &tat_ca);
    assert_eq!((hai.so_dinh_nang, hai.so_tam_chia, hai.so_dinh_them), (0, 0, 0), "{hai:?}");
    assert_eq!(truoc, bit(&d));
}

#[test]
fn bo_qua_nho_xa_va_xet_sai_trung_bit() {
    // cạnh 5 mm < 8 mm, nằm sâu dưới da
    let (mut nho, t) = (tam_giac(0.005, R - 0.01, Vec3::Y, 0.0), vec![[0u32, 1, 2]]);
    let g = bit(&nho);
    let (c, so) = day_mat(&mut nho, &t, &Cau(None), KHE, &tat_ca);
    assert_eq!((so.so_tam_xet, bit(&nho), khong_chia(&c, &t)), (0, g, true));
    // ở xa da (kc − L ≥ khe)
    let (mut xa, t) = (tam_giac(0.040, R + 0.060, Vec3::Y, 0.0), vec![[0u32, 1, 2]]);
    let g = bit(&xa);
    let (c, so) = day_mat(&mut xa, &t, &Cau(None), KHE, &tat_ca);
    assert_eq!((so.so_tam_xet, bit(&xa), khong_chia(&c, &t)), (0, g, true));
    // xet = false
    let (mut d, t) = luoi_mot();
    let g = bit(&d);
    let (c, so) = day_mat(&mut d, &t, &Cau(None), KHE, &|_| false);
    assert_eq!((so, bit(&d), khong_chia(&c, &t)), (DoMat::default(), g, true));
}

#[test]
fn xuyen_cuc_nho_va_tam_mong_de_nguyen_tung_bit() {
    // cục nhô cầu bán kính 20 mm ngay dưới tam giác: thiếu lớn hơn L²/300 ⇒ xuyên
    let (d0, t) = luoi_mot();
    let tb = (d0[0] + d0[1] + d0[2]) / 3.0;
    let cuc = Cau(Some((tb.normalize() * R, 0.020)));
    let mut d = d0.clone();
    let (c, so) = day_mat(&mut d, &t, &cuc, KHE, &tat_ca);
    println!("cục: {so:?}");
    assert!(so.so_tam_bo >= 1 && so.so_dinh_nang == 0 && khong_chia(&c, &t), "{so:?}");
    assert_eq!(bit(&d), bit(&d0));
    // tấm mỏng dày 6 mm cao 24 mm nhô khỏi cầu ("tai giả"): hq nội suy < 0,7 ⇒ xuyên
    let tam = Tam(Vec3::new(0.0, 0.097, 0.0), Vec3::new(0.025, 0.012, 0.003));
    let mut d = d0.clone();
    let (c, so) = day_mat(&mut d, &t, &tam, KHE, &tat_ca);
    println!("tấm: {so:?}");
    assert!(so.so_tam_thieu >= 1 && so.so_tam_bo >= 1 && so.so_dinh_nang == 0 && khong_chia(&c, &t), "{so:?}");
    assert_eq!(bit(&d), bit(&d0));
}

#[test]
fn tam_giac_rat_to_bi_tran_chan() {
    let (mut d, t) = (tam_giac(0.090, R + 0.001, Vec3::Y, 0.0), vec![[0u32, 1, 2]]);
    let (c, so) = day_mat(&mut d, &t, &Cau(None), KHE, &tat_ca);
    println!("to: {so:?}");
    assert!(so.so_tam_vuot >= 1 && so.so_tam_bo == 0 && so.thieu_dau > NANG_TRAN && so.so_dinh_them > 0, "{so:?}");
    assert!(so.nang_max <= NANG_TRAN + 1e-6 && so.nang_max > 0.007);
    // đỉnh mới cách vị trí trung điểm cha ≤ trần (đi lại cây cha)
    let mut goc = d[..3].to_vec();
    for &[a, b] in &c.cha {
        goc.push((goc[a as usize] + goc[b as usize]) * 0.5);
    }
    assert!(d.iter().zip(&goc).all(|(a, b)| a.distance(*b) <= NANG_TRAN + 1e-6));
}

#[test]
fn duong_may_ban_sao_chia_cung_cho_va_dung_bit() {
    // T1 võng; T2 kề T1 qua cạnh 0–1 bằng hai đỉnh SAO (cùng vị trí, chỉ số khác), nằm ngoài `xet`: T2 bị cắt ở cạnh chung, các cặp trùng bit
    let t1 = tam_giac(0.040, R + 0.001, Vec3::Y, 0.0);
    let c1 = (t1[0] + t1[1] + t1[2]) / 3.0;
    let e = (((t1[0] + t1[1]) / 2.0) * 2.0 - t1[2]).normalize() * (R + 0.001);
    let d0 = vec![t1[0], t1[1], t1[2], t1[0], t1[1], e];
    let t = [[0u32, 1, 2], [3, 4, 5]];
    let mut d = d0.clone();
    let xet = |g: Vec3| g.distance(c1) < 0.015;
    let (c, so) = day_mat(&mut d, &t, &Cau(None), KHE, &xet);
    println!("đường may: {so:?}");
    assert_eq!(so.so_tam_chia, 1, "{so:?}");
    assert_eq!(bit(&d[..6]), bit(&d0), "đỉnh cũ đủ khe: giữ nguyên");
    // mỗi đỉnh mới trên cạnh 3–4 có bản sao trùng bit bên T1
    let ben = |k: usize| { let [a, b] = c.cha[k]; a >= 3 && b <= 5 };
    let moi = |f: &dyn Fn(usize) -> bool| -> Vec<[u32; 3]> { let mut x: Vec<[u32; 3]> = (0..c.cha.len()).filter(|&k| f(k)).map(|k| d[6 + k].to_array().map(f32::to_bits)).collect(); x.sort(); x };
    let sao = moi(&ben);
    assert!(!sao.is_empty(), "T2 phải bị cắt ở cạnh chung");
    let t1_moi = moi(&|k| !ben(k));
    assert!(sao.iter().all(|p| t1_moi.binary_search(p).is_ok()), "đỉnh mới hai phía đường may phải trùng bit");
    assert!(c.tam.iter().zip(&c.goc).any(|(tr, &g)| g == 1 && tr.contains(&5)), "T2 còn đỉnh e");
    assert!(thap_nhat(&d, &c.tam.iter().zip(&c.goc).filter(|x| *x.1 == 0).map(|x| *x.0).collect::<Vec<_>>(), &Cau(None)) >= 0.0002, "bên võng đủ khe");
}

#[test]
fn manh_xuyen_canh_manh_vong_dinh_rieng_khong_doi() {
    // X nằm trên cục nhô (xuyên); V chung đỉnh 0 với X, nằm đối diện (võng)
    let x = tam_giac(0.040, R + 0.001, Vec3::Y, 0.0);
    let q = Quat::from_axis_angle(x[0].normalize(), std::f32::consts::PI);
    let d0 = vec![x[0], x[1], x[2], q * x[1], q * x[2]];
    let tb = (x[0] + x[1] + x[2]) / 3.0;
    let cuc = Cau(Some((tb.normalize() * R, 0.020)));
    let mut d = d0.clone();
    let (c, so) = day_mat(&mut d, &[[0, 1, 2], [0, 3, 4]], &cuc, KHE, &tat_ca);
    println!("xuyên cạnh võng: {so:?}");
    assert!(so.so_tam_bo >= 1 && so.so_tam_chia == 1 && so.so_dinh_nang >= 1, "{so:?}");
    assert_eq!(bit(&d[..5]), bit(&d0), "đỉnh cũ giữ nguyên bit");
    assert!(c.tam.contains(&[0, 1, 2]), "mảnh xuyên không chung cạnh với mảnh võng: giữ nguyên");
}

#[test]
fn khe_hep_hai_mat_da_doi_dien() {
    // mảnh cạnh 40 mm võng ~2 mm dưới da cầu; mặt da đối diện ở y = R + 0,8 mm
    let (d0, t) = luoi_mot();
    let da = Khe(0.0008);
    let mut d = d0.clone();
    let (_, so) = day_mat(&mut d, &t, &da, KHE, &tat_ca);
    println!("khe hẹp: {so:?}");
    assert!(so.so_tam_thieu >= 1, "{so:?}");
    assert!(d.iter().all(|p| da.kc(*p).0 > 0.0), "đỉnh vẫn nằm trong khe");
}

#[test]
fn kc_nan_va_luoi_rong_khong_doi() {
    let (mut d, t) = luoi_mot();
    let g = bit(&d);
    let (c, so) = day_mat(&mut d, &t, &Nan, KHE, &tat_ca);
    assert_eq!((so.so_dinh_nang, bit(&d), khong_chia(&c, &t)), (0, g, true));
    let (c, so) = day_mat(&mut Vec::new(), &[], &Cau(None), KHE, &tat_ca);
    assert_eq!((so, khong_chia(&c, &[])), (DoMat::default(), true));
    // chỉ số tam giác ngoài phạm vi: bỏ qua, không hoảng
    let (mut d, _) = luoi_mot();
    let (_, so) = day_mat(&mut d, &[[0, 1, 99]], &Cau(None), KHE, &tat_ca);
    assert_eq!(so, DoMat::default());
}

/// Cầu R nhưng pháp tuyến trả về bị nghiêng 0,5 (như pháp tuyến nội suy của lưới da: không đúng hướng gradient của kc): nâng MỘT lần
/// theo pháp tuyến ở vị trí vào chỉ tăng kc ≈ cos(nghiêng) × mức nâng, còn thiếu khe; R7 nâng lặp phải bù.
struct Nghieng;

impl TruongKc for Nghieng {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        (p.length() - R, (p.normalize_or_zero() + Vec3::X * 0.5).normalize())
    }
}

#[test]
fn mat_cong_nang_lap_du_khe_va_khong_vuot_tran() {
    let (d0, t) = luoi_mot();
    let mut d = d0.clone();
    let (c, so) = day_mat(&mut d, &t, &Nghieng, KHE, &tat_ca);
    println!("nghieng: {so:?}");
    assert!(so.so_tam_chia == 1 && so.so_dinh_nang > 0 && so.thieu_con <= 1e-5 && so.nang_max <= NANG_TRAN + 1e-6 && so.so_dinh_lop_chan == 0, "{so:?}");
    let thieu = d.iter().map(|p| KHE - Nghieng.kc(*p).0).fold(f32::MIN, f32::max);
    assert!(thieu <= 1e-5, "đỉnh sau nâng thiếu khe {:.4} mm", thieu * 1e3);
    assert_eq!(d.len(), d0.len() + c.cha.len());
}

#[test]
fn nang_lap_khong_vuot_nang_tran_khi_thieu_lon() {
    let (mut d, t) = (tam_giac(0.090, R + 0.001, Vec3::Y, 0.0), vec![[0u32, 1, 2]]);
    let d0 = d.clone();
    let (c, so) = day_mat(&mut d, &t, &Nghieng, KHE, &tat_ca);
    println!("nghieng to: {so:?}");
    assert!(so.so_tam_vuot >= 1 && so.nang_max <= NANG_TRAN + 1e-6 && so.so_dinh_tran_chan > 0 && so.thieu_con <= 5e-5, "{so:?}");
    let mut goc = d0;
    for &[a, b] in &c.cha {
        goc.push((goc[a as usize] + goc[b as usize]) * 0.5);
    }
    // tổng dời mỗi đỉnh mới ≤ trần nâng (lượt sau dời theo pháp tuyến mới, dọc hướng ban đầu vẫn trong trần; ngang chỉ do nghiêng 0,5)
    assert!(d.iter().zip(&goc).all(|(a, b)| a.distance(*b) <= NANG_TRAN * 1.2 + 1e-6));
}
