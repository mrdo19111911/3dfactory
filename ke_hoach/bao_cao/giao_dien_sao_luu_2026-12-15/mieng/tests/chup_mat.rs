//! Chụp ẩn cận mặt Antonia (không cửa sổ): `cargo test --release --offline -p xuong-app --test chup_mat -- --ignored`.
//! `MAT_RA` = thư mục ra, `MAT_LOC` = chỉ chụp tên chứa chuỗi. Chỉ vẽ đầu + cổ, hoặc riêng bàn tay.
mod mat_mi_chung;
use mat_mi_chung::*;
use xuong_app::ghep::mat_mi::{BoPhan, BO_PHAN};
use xuong_app::ngoai_hinh::{vat_lieu, MucMau, NgoaiHinh};
use xuong_bang::ngoai_hinh::{DA_SAN, MAT_SAN, MONG_SAN};
use xuong_kieu::kieu::Vec3;
use xuong_ve::kieu::*;

/// Bảng so tán xạ da (tỉ lệ đỏ/lục/lam, bán kính m); ảnh `tx_<i>_*`. 0 = bản cũ.
const TX: [([f32; 3], f32); 8] = [
    ([0.9, 0.3, 0.2], 0.005),
    ([0.9, 0.3, 0.2], 0.0015),
    ([0.9, 0.5, 0.4], 0.003),
    ([0.9, 0.65, 0.55], 0.0025),
    ([0.9, 0.75, 0.68], 0.002),
    ([0.9, 0.9, 0.9], 0.0025),
    ([0.9, 0.7, 0.7], 0.0025),
    ([0.9, 0.75, 0.75], 0.0035),
];

struct Canh1 {
    luoi: Vec<(LuoiVe, VatLieu)>,
    vat: Vec<VatVe>,
    hop: (Vec3, Vec3),
    den: [Den; 1],
}

impl UngDung for Canh1 {
    fn giao_dien(&mut self, _: &egui::Context) {}
    fn tieu_de(&self) -> String {
        "mat".into()
    }
    fn khung(&mut self, _: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        if self.vat.is_empty() {
            self.vat = self.luoi.iter().map(|(l, v)| VatVe { luoi: bv.tai_luoi(l), vat_lieu: v.clone(), hien: true, ma_chon: 0 }).collect();
        }
        Canh { vat: &self.vat, den: &self.den, nen: Nen::default(), san: false, doan: &[], gizmo: None, khung_day: false, lenh_cam: None, hop: self.hop, co_nguoi: 1.0 }
    }
}

/// Một ảnh: tên, nút gạt, màu, (hướng, nghiêng) độ, tâm nhìn, bề cao khung (m).
type Anh1<'a> = (String, &'a [(&'a str, f32)], NgoaiHinh, (f32, f32), Vec3, f32);

#[test]
#[ignore = "chụp ảnh, cần dữ liệu thật + GPU"]
fn chup_can_mat() {
    let ra = std::path::PathBuf::from(std::env::var("MAT_RA").expect("MAT_RA"));
    let loc = std::env::var("MAT_LOC").unwrap_or_default();
    std::fs::create_dir_all(&ra).unwrap();
    let (mut n, p) = nguon();
    let nv = dung(&mut n, &[]);
    println!("hình: {:?}", nv.hinh.iter().map(|h| &h.ten).collect::<Vec<_>>());
    let khop = |t: &str| nv.khung.vrm(t).map(|i| nv.khung.dau(i)).unwrap();
    let mat = |dau: f32| {
        let v: Vec<Vec3> = p.tam[BoPhan::Mat as usize].iter().map(|t| nv.dinh[t[0] as usize]).filter(|v| v.x * dau > 0.0).collect();
        v.iter().sum::<Vec3>() / v.len() as f32
    };
    let (mat1, mat_r) = (mat(1.0), mat(-1.0));
    let giua = (mat1 + mat_r) * 0.5;
    let mieng = giua - Vec3::Y * 0.068;
    let (c, ten_mau) = (NgoaiHinh::default(), ["nau_dam", "nau_hat_de", "xanh_duong", "xanh_la", "xam"]);
    let nham: &[_] = &[("eyeBlinkLeft", 1.0), ("eyeBlinkRight", 1.0)];
    let nua: &[_] = &[("eyeBlinkLeft", 0.5), ("eyeBlinkRight", 0.5)];
    let trai: &[_] = &[("eyeLookOutLeft", 1.0), ("eyeLookInRight", 1.0)];
    let mut ds: Vec<Anh1> = Vec::new();
    for (g, h) in [("truoc", 0.0), ("cheo", 35.0), ("ben", 85.0)] {
        ds.push((format!("mat_mo_{g}"), &[], c, (h, 0.0), giua, 0.13));
        ds.push((format!("mat_nham_{g}"), nham, c, (h, 0.0), giua, 0.13));
        ds.push((format!("mat_nua_{g}"), nua, c, (h, 0.0), giua, 0.13));
        ds.push((format!("mot_mat_{g}"), &[], c, (h, 0.0), mat1, 0.05));
        ds.push((format!("mot_mat_nham_{g}"), nham, c, (h, 0.0), mat1, 0.05));
        ds.push((format!("mat_liec_{g}"), trai, c, (h, 0.0), giua, 0.13));
        ds.push((format!("mat_ca_dau_{g}"), &[], c, (h, 0.0), giua - Vec3::Y * 0.03, 0.34));
    }
    ds.push(("may_gan".into(), &[], c, (15.0, 0.0), mat1 + Vec3::new(0.008, 0.016, 0.0), 0.025));
    for (i, t) in ten_mau.iter().enumerate() {
        ds.push((format!("mau_mat_{t}"), &[], NgoaiHinh { mau_mat: MAT_SAN[i].1, ..c }, (0.0, 0.0), giua, 0.10));
    }
    for m in [0.0, 0.25, 0.5, 0.75, 1.0] {
        ds.push((format!("muc_{:03}", (m * 100.0) as i32), &[], NgoaiHinh { muc: MucMau::deu(m), ..c }, (15.0, 0.0), giua - Vec3::Y * 0.03, 0.26));
    }
    for (i, (_, m)) in DA_SAN.iter().enumerate() {
        ds.push((format!("da_{i}"), &[], NgoaiHinh { mau_da: *m, ..c }, (20.0, 0.0), giua - Vec3::Y * 0.03, 0.26));
    }
    for i in 0..TX.len() {
        ds.push((format!("tx_{i}_mat"), &[], c, (0.0, 0.0), giua - Vec3::Y * 0.03, 0.26));
        ds.push((format!("tx_{i}_gan"), &[], c, (0.0, 0.0), mat_r, 0.06));
        ds.push((format!("tx_{i}_cheo"), &[], c, (35.0, 0.0), giua - Vec3::Y * 0.03, 0.26));
    }
    // Cỡ khung 3D của app 1280×800: cận mặt và toàn thân (ảnh cắt quanh đầu, cùng số mm mỗi điểm ảnh).
    for (g, h) in [("truoc", 0.0), ("cheo", 35.0)] {
        ds.push((format!("xa_mat_{g}"), &[], c, (h, 0.0), giua - Vec3::Y * 0.03, 0.44));
        ds.push((format!("xa_than_{g}"), &[], c, (h, 0.0), giua - Vec3::Y * 0.03, 2.4));
    }
    ds.push(("muc_cu_1612".into(), &[], c, (15.0, 0.0), giua - Vec3::Y * 0.03, 0.26));
    ds.push(("mieng_ha_truoc".into(), &[("jawOpen", 1.0)], c, (0.0, 0.0), mieng, 0.11));
    ds.push(("mieng_ha_cheo".into(), &[("jawOpen", 1.0)], c, (30.0, -0.1), mieng, 0.11));
    ds.push(("mieng_cuoi".into(), &[("jawOpen", 0.25), ("mouthSmileLeft", 0.9), ("mouthSmileRight", 0.9)], c, (0.0, 0.0), mieng, 0.11));
    ds.push(("moi_kin".into(), &[], c, (0.0, 0.0), mieng, 0.09));
    let tay = khop("leftMiddleProximal");
    for (g, h, ng) in [("tren", 60.0, 0.9), ("truoc", 10.0, 0.5)] {
        let do_ = NgoaiHinh { mau_mong: Some(MONG_SAN[1].1), ..c };
        for (t, c) in [("", c), ("_son_do", do_)] {
            ds.push((format!("ban_tay_{g}{t}"), &[], c, (h, ng), tay, 0.15));
        }
    }
    for (ten, nut, mau, (huong, nghieng), tam, cao) in ds.into_iter().filter(|d| d.0.contains(&loc)) {
        let (d, f) = gat(&nv, nut);
        // Chỉ vẽ phần quanh chỗ chụp: đầu + cổ hoặc bàn tay.
        let r = if ten.starts_with("ban_") { 0.16 } else { 0.18 };
        // "muc_cu": thân một lưới, một màu đúng như bản 1612 (để so với mức 0).
        let cu = ten == "muc_cu_1612";
        let bo = if cu { vec![LuoiVe { vi_tri: d, phap: f, uv: None, tam: nv.tam.clone(), dong: false }] } else { p.luoi(d, f) };
        let luoi = bo.into_iter().zip(BO_PHAN).filter_map(|(mut l, b)| {
            let v = std::mem::take(&mut l.vi_tri);
            l.tam.retain(|t| t.iter().all(|&i| v[i as usize].distance(tam) < r));
            l.vi_tri = v;
            let vl = if cu { Some(VatLieu::Da(VlDa::default())) } else { vat_lieu(b, &mau) };
            let tx = ten.strip_prefix("tx_").map(|t| TX[usize::from(t.as_bytes()[0] - b'0')]);
            vl.map(|m| match (m, tx) {
                (VatLieu::Da(v), Some((tan_xa, ban_kinh_tan_xa))) if matches!(b, BoPhan::Da | BoPhan::LongMi | BoPhan::LongMay) => (l, VatLieu::Da(VlDa { tan_xa, ban_kinh_tan_xa, ..v })),
                (m, _) => (l, m),
            })
        });
        let mut q = MayQuay::default();
        let (rong_px, cao_px) = if ten.starts_with("xa_") { (760, 670) } else { (1000, 800) };
        q.ti_le = rong_px as f32 / cao_px as f32;
        q.vua_khung((tam - Vec3::splat(cao * 0.5), tam + Vec3::splat(cao * 0.5)));
        (q.tam, q.huong, q.nghieng) = (tam, f32::to_radians(huong), nghieng);
        q.khoang_cach = cao * 2.0;
        let mut c1 = Canh1 { luoi: luoi.collect(), vat: vec![], hop: (tam - Vec3::splat(r), tam + Vec3::splat(r)), den: [Den::default()] };
        let anh = xuong_ve::ve_ngoai(&mut c1, rong_px, cao_px, &q, 1.0 / 60.0).expect("vẽ");
        std::fs::write(ra.join(format!("{ten}.png")), xuong_anh::png::ghi_png(&anh).unwrap()).unwrap();
    }
}
