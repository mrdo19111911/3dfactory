//! G-10 lõi `day_mat` ("nâng mảnh to") trên da giả: mặt cầu R 90 mm (+ một cục nhô nhỏ ở bài xuyên vật nhô).
use xuong_toc::day_mat::{day_mat, DoMat, NANG_TRAN};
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

#[test]
fn mat_vong_duoc_nang_den_khe_va_goi_hai_lan_khong_nang() {
    let (mut d, t) = luoi_mot();
    let tb = (d[0] + d[1] + d[2]) / 3.0;
    assert!(Cau(None).kc(tb).0 < -0.0015, "đề: trọng tâm phải dưới da");
    let so = day_mat(&mut d, &t, &Cau(None), KHE, &tat_ca);
    println!("{so:?}");
    assert_eq!((so.so_tam_xet, so.so_tam_thieu, so.so_tam_vuot, so.so_dinh_nang), (1, 1, 0, 3));
    assert!(so.thieu_dau > 0.002 && so.nang_max <= NANG_TRAN && so.thieu_con <= 1e-5 && so.so_tam_bo == 0, "{so:?}");
    // lưới 2 mm trên mặt (n = 20)
    let n = 20;
    let mut thap = f32::INFINITY;
    for i in 0..=n {
        for j in 0..=n - i {
            let p = (d[0] * i as f32 + d[1] * j as f32 + d[2] * (n - i - j) as f32) / n as f32;
            thap = thap.min(Cau(None).kc(p).0);
        }
    }
    assert!(thap >= 0.0002, "điểm thấp nhất cách da {:.3} mm", thap * 1e3);
    let truoc = bit(&d);
    let hai = day_mat(&mut d, &t, &Cau(None), KHE, &tat_ca);
    assert_eq!((hai.so_dinh_nang, hai.so_tam_thieu, hai.so_luot), (0, 0, 0));
    assert_eq!(truoc, bit(&d));
}

#[test]
fn bo_qua_nho_xa_va_xet_sai_trung_bit() {
    // cạnh 5 mm < 8 mm, nằm sâu dưới da
    let (mut nho, t) = (tam_giac(0.005, R - 0.01, Vec3::Y, 0.0), vec![[0u32, 1, 2]]);
    let g = bit(&nho);
    let so = day_mat(&mut nho, &t, &Cau(None), KHE, &tat_ca);
    assert_eq!((so.so_tam_xet, bit(&nho)), (0, g));
    // ở xa da (kc − L ≥ khe)
    let (mut xa, t) = (tam_giac(0.040, R + 0.060, Vec3::Y, 0.0), vec![[0u32, 1, 2]]);
    let g = bit(&xa);
    let so = day_mat(&mut xa, &t, &Cau(None), KHE, &tat_ca);
    assert_eq!((so.so_tam_xet, bit(&xa)), (0, g));
    // xet = false
    let (mut d, t) = luoi_mot();
    let g = bit(&d);
    let so = day_mat(&mut d, &t, &Cau(None), KHE, &|_| false);
    assert_eq!((so, bit(&d)), (DoMat::default(), g));
}

#[test]
fn dinh_chung_lay_muc_lon_nhat_khong_cong() {
    // hai tam giác chung đỉnh 0: B (cạnh 40 mm, thiếu nhiều) và A (cạnh 20 mm, thiếu ít hơn)
    let b = tam_giac(0.040, R + 0.001, Vec3::Y, 0.0);
    let dir = |p: Vec3| p.normalize();
    let a1 = dir(b[0] + (b[0] - b[1]).normalize() * 0.020) * (R + 0.0005);
    let a2 = dir(b[0] + (b[0] - b[2]).normalize() * 0.022) * (R + 0.0005);
    let ghep = vec![b[0], b[1], b[2], a1, a2];
    let dich = |d: &[Vec3], t: &[[u32; 3]]| {
        let mut v = d.to_vec();
        let so = day_mat(&mut v, t, &Cau(None), KHE, &tat_ca);
        (v, so)
    };
    let (vb, sb) = dich(&ghep, &[[0, 1, 2]]);
    let (va, sa) = dich(&ghep, &[[0, 3, 4]]);
    let (vc, sc) = dich(&ghep, &[[0, 1, 2], [0, 3, 4]]);
    let (db, da, dc) = (vb[0].distance(ghep[0]), va[0].distance(ghep[0]), vc[0].distance(ghep[0]));
    println!("B {db:.5} ({sb:?}) A {da:.5} ({sa:?}) cả hai {dc:.5} ({sc:?})");
    assert!(db > 0.001 && da > 0.0 && db > da, "đề: B thiếu nhiều hơn A");
    assert!(dc >= db - 1e-6 && dc < db + 0.5 * da, "đỉnh chung = mức lớn nhất, không cộng: {dc} vs {db} + {da}");
}

#[test]
fn xuyen_cuc_nho_va_tam_mong_de_nguyen_tung_bit() {
    // cục nhô cầu bán kính 20 mm ngay dưới tam giác: thiếu lớn hơn L²/300 ⇒ xuyên
    let (d0, t) = luoi_mot();
    let tb = (d0[0] + d0[1] + d0[2]) / 3.0;
    let cuc = Cau(Some((tb.normalize() * R, 0.020)));
    let mut d = d0.clone();
    let so = day_mat(&mut d, &t, &cuc, KHE, &tat_ca);
    println!("cục: {so:?}");
    assert!(so.so_tam_bo >= 1 && so.so_dinh_nang == 0, "{so:?}");
    assert_eq!(bit(&d), bit(&d0));
    // tấm mỏng dày 6 mm cao 24 mm nhô khỏi cầu ("tai giả"): thiếu nhỏ, nhưng mẫu gần da nằm trên tấm mỏng có hướng da lệch pháp tuyến đỉnh ⇒ hq nội suy < 0,7 (luật lượt 6: loại ở pha 1 vì hq, không phải vì nâng thử)
    let tam = Tam(Vec3::new(0.0, 0.097, 0.0), Vec3::new(0.025, 0.012, 0.003));
    let mut d = d0.clone();
    let so = day_mat(&mut d, &t, &tam, KHE, &tat_ca);
    println!("tấm: {so:?}");
    assert!(so.so_tam_thieu >= 1 && so.so_tam_bo >= 1 && so.so_dinh_nang == 0, "{so:?}");
    assert_eq!(bit(&d), bit(&d0));
}

#[test]
fn tam_giac_rat_to_bi_tran_chan() {
    let (mut d, t) = (tam_giac(0.090, R + 0.001, Vec3::Y, 0.0), vec![[0u32, 1, 2]]);
    let g = d.clone();
    let so = day_mat(&mut d, &t, &Cau(None), KHE, &tat_ca);
    println!("to: {so:?}");
    assert!(so.so_tam_vuot >= 1 && so.so_tam_bo == 0 && so.thieu_dau > NANG_TRAN, "{so:?}");
    assert!(so.nang_max <= NANG_TRAN + 1e-6 && so.nang_max > 0.007);
    for (a, b) in d.iter().zip(&g) {
        assert!(a.distance(*b) <= NANG_TRAN + 1e-6);
    }
}

/// Da phẳng y = 0 (kc = y, hướng +Y): hq = 1 ở mọi nơi, nên mảnh võng chỉ còn thiếu khi mức cần nâng vượt trần.
struct Phang;

impl TruongKc for Phang {
    fn kc(&self, p: Vec3) -> (f32, Vec3) {
        (p.y, Vec3::Y)
    }
}

#[test]
fn dinh_chung_cham_tran_manh_vua_van_thieu_tinh_bi_tran_chan() {
    // B: tam giác đều 90 mm chìm 10 mm dưới da phẳng (cần nâng ~10,5 mm > trần 8 mm); V: tam giác đều 60 mm chung đỉnh 0 với B, chìm 8 mm.
    // Sau khi mọi đỉnh nâng 8 mm V vẫn chìm ⇒ phải được tính "bị trần chặn" (so_tam_vuot == 2), KHÔNG vào `thieu_con`.
    let y = -0.010;
    let d0 = vec![
        Vec3::new(0.0, y, 0.0), Vec3::new(0.09, y, 0.0), Vec3::new(0.045, y, 0.078),
        Vec3::new(-0.06, -0.008, 0.0), Vec3::new(-0.03, -0.008, -0.052),
    ];
    let mut d = d0.clone();
    let so = day_mat(&mut d, &[[0, 1, 2], [0, 3, 4]], &Phang, KHE, &tat_ca);
    println!("chung (phẳng): {so:?}");
    assert_eq!((so.so_tam_xet, so.so_tam_bo, so.so_tam_vuot), (2, 0, 2), "{so:?}");
    assert!(so.thieu_con <= 1e-5 && so.nang_max <= NANG_TRAN + 1e-6 && so.nang_max > 0.007, "{so:?}");
    // V thật sự còn thiếu sau khi nâng (đo độc lập): điểm cách đỉnh 0 một phần sáu cạnh
    let p = d[0] * (5.0 / 6.0) + d[3] / 6.0;
    assert!(Phang.kc(p).0 < KHE - 0.001, "đề: mảnh V phải còn chìm, kc {:.3} mm", Phang.kc(p).0 * 1e3);
}

#[test]
fn duong_may_ban_sao_dinh_trung_vi_tri_cung_nang_va_dung_bit() {
    // T1 võng; T2 kề nhau qua cạnh 0–1 bằng hai đỉnh SAO (cùng vị trí, chỉ số khác) nhưng nằm ngoài `xet`: các cặp phải vẫn trùng bit
    let t1 = tam_giac(0.040, R + 0.001, Vec3::Y, 0.0);
    let c1 = (t1[0] + t1[1] + t1[2]) / 3.0;
    let e = (((t1[0] + t1[1]) / 2.0) * 2.0 - t1[2]).normalize() * (R + 0.001);
    let d0 = vec![t1[0], t1[1], t1[2], t1[0], t1[1], e];
    let mut d = d0.clone();
    let xet = |g: Vec3| g.distance(c1) < 0.015;
    let so = day_mat(&mut d, &[[0, 1, 2], [3, 4, 5]], &Cau(None), KHE, &xet);
    println!("đường may: {so:?}");
    assert_eq!((so.so_tam_xet, so.so_dinh_nang), (1, 5), "{so:?}");
    assert!(d[0].distance(d0[0]) > 0.0);
    assert_eq!((bit(&d[3..5]), bit(&d[5..])), (bit(&d[0..2]), bit(&d0[5..])), "bản sao phải trùng bit, đỉnh e giữ nguyên");
    let n = 20;
    let thap = (0..=n).flat_map(|i| (0..=n - i).map(move |j| (i, j))).map(|(i, j)| (d[0] * i as f32 + d[1] * j as f32 + d[2] * (n - i - j) as f32) / n as f32).map(|p| Cau(None).kc(p).0).fold(f32::INFINITY, f32::min);
    assert!(thap >= 0.0002, "bên võng đủ khe: thấp nhất {:.3} mm", thap * 1e3);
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
    let so = day_mat(&mut d, &[[0, 1, 2], [0, 3, 4]], &cuc, KHE, &tat_ca);
    println!("xuyên cạnh võng: {so:?}");
    assert!(so.so_tam_bo >= 1 && so.so_dinh_nang >= 2, "{so:?}");
    assert_eq!(bit(&d[1..3]), bit(&d0[1..3]), "đỉnh riêng của mảnh xuyên phải giữ nguyên bit");
    assert!(d[3].distance(d0[3]) > 0.0 && d[4].distance(d0[4]) > 0.0, "mảnh võng phải được nâng");
}

#[test]
fn khe_hep_hai_mat_da_doi_dien_manh_thanh_xuyen_hoac_bi_chan() {
    // mảnh cạnh 40 mm võng ~2 mm dưới da cầu; mặt da đối diện ở y = R + 0,8 mm: nâng đủ khe thì ruột mảnh đụng mặt đối diện
    let (d0, t) = luoi_mot();
    let da = Khe(0.0008);
    let mut d = d0.clone();
    let so = day_mat(&mut d, &t, &da, KHE, &tat_ca);
    println!("khe hẹp: {so:?}");
    assert!(so.so_tam_thieu >= 1 && so.so_tam_bo + so.so_tam_vuot >= 1 && so.thieu_con <= 1e-5, "{so:?}");
    assert!(d.iter().all(|p| da.kc(*p).0 > 0.0), "đỉnh vẫn nằm trong khe");
}

#[test]
fn kc_nan_va_luoi_rong_khong_doi() {
    let (mut d, t) = luoi_mot();
    let g = bit(&d);
    let so = day_mat(&mut d, &t, &Nan, KHE, &tat_ca);
    assert_eq!((so.so_dinh_nang, bit(&d)), (0, g));
    let so = day_mat(&mut [], &[], &Cau(None), KHE, &tat_ca);
    assert_eq!(so, DoMat::default());
    // chỉ số tam giác ngoài phạm vi: bỏ qua, không hoảng
    let (mut d, _) = luoi_mot();
    let so = day_mat(&mut d, &[[0, 1, 99]], &Cau(None), KHE, &tat_ca);
    assert_eq!(so, DoMat::default());
}
