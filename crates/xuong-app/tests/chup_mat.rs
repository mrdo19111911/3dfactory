//! Chụp ẩn cận mặt Antonia (không cửa sổ): `cargo test --release --offline -p xuong-app --test chup_mat -- --ignored`.
//! `MAT_RA` = thư mục ra, `MAT_LOC` = chỉ chụp tên chứa chuỗi. Chỉ vẽ đầu + cổ, hoặc riêng bàn tay. `chup_glb`: như
//! vậy nhưng từ tệp GLB app vừa xuất. `chup_glb_ao`: cả người mặc áo từ tệp GLB đã xuất (`tests/xuat_mau_ao.rs`).
mod mat_mi_chung;
use mat_mi_chung::*;
use std::path::{Path, PathBuf};
use xuong_app::ghep::mat_mi::{BoPhan, PhanMat, BO_PHAN};
use xuong_app::ngoai_hinh::{vat_lieu, MucMau, NgoaiHinh};
use xuong_app::ung_dung::UngDungXuong;
use xuong_kieu::kieu::{NhanVat, NhomLuoi, Vec3};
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

#[derive(Default)]
struct Canh1 {
    luoi: Vec<(LuoiVe, VatLieu)>,
    /// Ảnh của vật liệu; `VlDa::mau`, `VlVai::{mau, phap}` trỏ số thứ tự ở đây rồi đổi thành mã bộ vẽ cấp.
    anh: Vec<AnhRgba8>,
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
            let id: Vec<IdAnh> = self.anh.iter().map(|a| bv.tai_anh(a)).collect();
            for (_, v) in &mut self.luoi {
                let tro = match v {
                    VatLieu::Da(v) => [v.mau.as_mut(), None],
                    VatLieu::Vai(v) => [v.mau.as_mut(), v.phap.as_mut()],
                    _ => [None, None],
                };
                tro.into_iter().flatten().for_each(|i| *i = id[*i as usize]);
            }
            self.vat = self.luoi.iter().map(|(l, v)| VatVe { luoi: bv.tai_luoi(l), vat_lieu: v.clone(), hien: true, ma_chon: 0 }).collect();
        }
        Canh { vat: &self.vat, den: &self.den, moi_truong: 0.0, nen: Nen::default(), san: false, doan: &[], gizmo: None, khung_day: false, lenh_cam: None, hop: self.hop, co_nguoi: 1.0 }
    }
}

/// Một ảnh: tên, nút gạt, màu, (hướng, nghiêng) độ, tâm nhìn, bề cao khung (m).
type Anh1<'a> = (String, &'a [(&'a str, f32)], NgoaiHinh, (f32, f32), Vec3, f32);

/// Thư mục ra + chuỗi lọc tên.
fn moi_truong() -> (PathBuf, String) {
    let ra = PathBuf::from(std::env::var("MAT_RA").expect("MAT_RA"));
    std::fs::create_dir_all(&ra).unwrap();
    (ra, std::env::var("MAT_LOC").unwrap_or_default())
}

/// Vẽ ẩn `c1` nhìn vào `tam` theo (hướng độ, nghiêng), khung cao `cao` m, ghi `tep`.
fn chup(c1: &mut Canh1, tep: &Path, (huong, nghieng): (f32, f32), tam: Vec3, cao: f32, (rong_px, cao_px): (u32, u32)) {
    let mut q = MayQuay::default();
    q.ti_le = rong_px as f32 / cao_px as f32;
    q.vua_khung((tam - Vec3::splat(cao * 0.5), tam + Vec3::splat(cao * 0.5)));
    (q.tam, q.huong, q.nghieng, q.khoang_cach) = (tam, f32::to_radians(huong), nghieng, cao * 2.0);
    c1.hop = (tam - Vec3::splat(cao.max(0.36) * 0.5), tam + Vec3::splat(cao.max(0.36) * 0.5));
    let anh = xuong_ve::ve_ngoai(c1, rong_px, cao_px, &q, 1.0 / 60.0).expect("vẽ");
    std::fs::write(tep, xuong_anh::png::ghi_png(&anh).unwrap()).unwrap();
}

/// Nhóm `g` của nhân vật đọc từ GLB, chỉ các tam giác có đủ ba đỉnh thoả `lay`; pháp tuyến và uv đúng như tệp ghi.
fn cat(nv: &NhanVat, dinh: &[Vec3], g: &NhomLuoi, lay: impl Fn(Vec3) -> bool) -> LuoiVe {
    let t = nv.tam[g.tam.start as usize..g.tam.end as usize].iter().filter(|t| t.iter().all(|&i| lay(dinh[i as usize])));
    let i: Vec<usize> = t.flatten().map(|&i| i as usize).collect();
    let chon = |v: &[Vec3]| i.iter().map(|&i| v[i]).collect::<Vec<_>>();
    LuoiVe { vi_tri: chon(dinh), phap: chon(nv.phap.as_ref().unwrap()), uv: Some(i.iter().map(|&i| nv.uv.as_ref().unwrap()[i]).collect()), tam: (0..i.len() as u32 / 3).map(|t| [t * 3, t * 3 + 1, t * 3 + 2]).collect(), dong: false }
}

/// Tâm mắt trái, mắt phải (+x, −x).
fn tam_mat(p: &PhanMat, nv: &NhanVat) -> [Vec3; 2] {
    [1.0, -1.0].map(|dau| {
        let v: Vec<Vec3> = p.tam[BoPhan::Mat as usize].iter().map(|t| nv.dinh[t[0] as usize]).filter(|v| v.x * dau > 0.0).collect();
        v.iter().sum::<Vec3>() / v.len() as f32
    })
}

/// Các cảnh miệng: mức há 0,25 / 0,5 / 1 thẳng và chéo, cười hở răng, môi khép.
const MIENG: [(&str, &[(&str, f32)], (f32, f32)); 8] = [
    ("mieng_ha_truoc", &[("jawOpen", 1.0)], (0.0, 0.0)),
    ("mieng_ha_cheo", &[("jawOpen", 1.0)], (30.0, -0.1)),
    ("mieng_ha_050_truoc", &[("jawOpen", 0.5)], (0.0, 0.0)),
    ("mieng_ha_050_cheo", &[("jawOpen", 0.5)], (30.0, -0.1)),
    ("mieng_ha_025_truoc", &[("jawOpen", 0.25)], (0.0, 0.0)),
    ("mieng_ha_025_cheo", &[("jawOpen", 0.25)], (30.0, -0.1)),
    ("mieng_cuoi", &[("jawOpen", 0.25), ("mouthSmileLeft", 0.9), ("mouthSmileRight", 0.9)], (0.0, 0.0)),
    ("moi_kin", &[], (0.0, 0.0)),
];

/// Xuất Antonia bằng đúng đường của app ra `MAT_RA/antonia.{glb,vrm}`, đọc GLB lại, vẽ bằng lưới, uv, ảnh, màu, nút gạt
/// CỦA TỆP (tán xạ da lấy của app vì GLB không chứa). Ảnh `glb_*` cùng góc với ảnh cùng tên của `chup_can_mat`.
#[test]
#[ignore = "chụp ảnh, cần dữ liệu thật + GPU"]
fn chup_glb() {
    let (ra, loc) = moi_truong();
    let (n, p) = nguon();
    let mut u = UngDungXuong::moi_ghep(n, None);
    assert!(u.cho_tinh_xong(std::time::Duration::from_secs(300)), "{:?}", u.nhat_ky.xem());
    for duoi in ["vrm", "glb"] {
        u.xuat_tep(&ra.join(format!("antonia.{duoi}"))).unwrap_or_else(|e| panic!("{e:?}"));
    }
    let d = xuong_glb::kieu::doc_tep(&ra.join("antonia.glb")).unwrap();
    let [trai, phai] = tam_mat(&p, &u.nhan_vat_hien_tai().unwrap());
    let (mieng, Some(VatLieu::Da(da))) = ((trai + phai) * 0.5 - Vec3::Y * 0.068, vat_lieu(BoPhan::Da, &NgoaiHinh::default())) else { panic!("da") };
    let anh: Vec<AnhRgba8> = d.anh.iter().map(|a| AnhRgba8 { srgb: true, ..xuong_anh::png::ra_rgba8(a).unwrap() }).collect();
    let mut ds: Vec<(String, &[(&str, f32)], (f32, f32), Vec3, f32)> = MIENG.iter().map(|m| (m.0.to_string(), m.1, m.2, mieng, if m.1.is_empty() { 0.09 } else { 0.11 })).collect();
    for (g, h) in [("truoc", 0.0), ("cheo", 35.0), ("ben", 85.0)] {
        ds.push((format!("mot_mat_{g}"), &[], (h, 0.0), trai, 0.05));
        ds.push((format!("mat_mo_{g}"), &[], (h, 0.0), (trai + phai) * 0.5, 0.13));
    }
    ds.push(("may_gan".into(), &[], (15.0, 0.0), trai + Vec3::new(0.008, 0.016, 0.0), 0.025));
    ds.push(("mat_nham_truoc".into(), &[("eyeBlinkLeft", 1.0), ("eyeBlinkRight", 1.0)], (0.0, 0.0), (trai + phai) * 0.5, 0.13));
    for (ten, nut, goc, tam, cao) in ds.into_iter().filter(|d| d.0.contains(&loc)) {
        let (nv, dinh) = (&d.nhan_vat, gat(&d.nhan_vat, nut).0);
        let luoi = nv.nhom.iter().map(|g| {
            let l = cat(nv, &dinh, g, |p| p.distance(tam) < 0.18); // chỉ phần quanh chỗ chụp
            let v = &d.vat_lieu[g.vat_lieu as usize];
            (l, VatLieu::Da(VlDa { mau: v.anh_mau, mau_goc: [v.mau_goc[0], v.mau_goc[1], v.mau_goc[2]], nham: v.nham, vung_2: None, vung_3: None, ..da.clone() }))
        });
        let mut c1 = Canh1 { luoi: luoi.filter(|l| !l.0.tam.is_empty()).collect(), anh: anh.clone(), den: [Den::default()], ..Canh1::default() };
        chup(&mut c1, &ra.join(format!("glb_{ten}.png")), goc, tam, cao, (1000, 800));
    }
}

/// Đọc `GLB_AO/{bo_cong_so,do_chien}.glb`, vẽ cả người trước/bên/sau bằng màu + ảnh CỦA TỆP ra `MAT_RA/glb_<bộ>_<góc>.png`.
#[test]
#[ignore = "chụp ảnh, cần tệp GLB đã xuất + GPU"]
fn chup_glb_ao() {
    let (ra, loc) = moi_truong();
    let vao = PathBuf::from(std::env::var("GLB_AO").expect("GLB_AO"));
    let Some(VatLieu::Da(da)) = vat_lieu(BoPhan::Da, &NgoaiHinh::default()) else { panic!("da") };
    for bo in ["bo_cong_so", "do_chien"].into_iter().filter(|b| b.contains(&loc)) {
        let d = xuong_glb::kieu::doc_tep(&vao.join(format!("{bo}.glb"))).unwrap();
        let nv = &d.nhan_vat;
        let phap = |i: usize| d.vat_lieu.iter().any(|v| v.anh_phap == Some(i as u32));
        let anh: Vec<AnhRgba8> = d.anh.iter().enumerate().map(|(i, a)| AnhRgba8 { srgb: !phap(i), ..xuong_anh::png::ra_rgba8(a).unwrap() }).collect();
        // GLB không ghi loại nhóm: áo là các nhóm từ đồ lót ("vai", luôn mặc) trở đi
        let ao = nv.nhom.iter().position(|g| d.vat_lieu[g.vat_lieu as usize].ten == "vai").expect("đồ lót");
        let luoi = nv.nhom.iter().enumerate().map(|(i, g)| {
            let v = &d.vat_lieu[g.vat_lieu as usize];
            let mau_goc = [v.mau_goc[0], v.mau_goc[1], v.mau_goc[2]];
            let vl = if i >= ao {
                VatLieu::Vai(VlVai { mau: v.anh_mau, mau_goc, phap: v.anh_phap, ..VlVai::default() })
            } else {
                VatLieu::Da(VlDa { mau: v.anh_mau, mau_goc, nham: v.nham, vung_2: None, vung_3: None, ..da.clone() })
            };
            println!("{bo}: {} {} tam, màu {mau_goc:.2?}, ảnh {:?}, pháp {:?}", v.ten, g.tam.len(), v.anh_mau, v.anh_phap);
            (cat(nv, &nv.dinh, g, |_| true), vl)
        });
        let luoi: Vec<_> = luoi.collect();
        for (goc, huong) in [("1truoc", 0.0), ("2ben", 90.0), ("3sau", 180.0)] {
            let mut c1 = Canh1 { luoi: luoi.clone(), anh: anh.clone(), den: [Den::default()], ..Canh1::default() };
            chup(&mut c1, &ra.join(format!("glb_{bo}_{goc}.png")), (huong, 0.0), Vec3::Y * 0.86, 1.85, (1000, 1000));
        }
    }
}

#[test]
#[ignore = "chụp ảnh, cần dữ liệu thật + GPU"]
fn chup_can_mat() {
    let (ra, loc) = moi_truong();
    let (mut n, p) = nguon();
    let nv = dung(&mut n, &[]);
    println!("hình: {:?}", nv.hinh.iter().map(|h| &h.ten).collect::<Vec<_>>());
    let khop = |t: &str| nv.khung.vrm(t).map(|i| nv.khung.dau(i)).unwrap();
    let [mat1, mat_r] = tam_mat(&p, &nv);
    let giua = (mat1 + mat_r) * 0.5;
    let mieng = giua - Vec3::Y * 0.068;
    let (c, ten_mau) = (NgoaiHinh::default(), ["nau_dam", "nau_hat_de", "xanh_duong", "xanh_la", "xam"]);
    let bang = xuong_app::goi::mau::TrangThai::nhung().chup; // tám bảng màu của gói nhúng `mau/<mã>`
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
        ds.push((format!("mau_mat_{t}"), &[], NgoaiHinh { mau_mat: bang.mat[i].1, ..c }, (0.0, 0.0), giua, 0.10));
    }
    for m in [0.0, 0.25, 0.5, 0.75, 1.0] {
        ds.push((format!("muc_{:03}", (m * 100.0) as i32), &[], NgoaiHinh { muc: MucMau::deu(m), ..c }, (15.0, 0.0), giua - Vec3::Y * 0.03, 0.26));
    }
    for (i, (_, m)) in bang.da.iter().enumerate() {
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
    ds.extend(MIENG.iter().map(|m| (m.0.to_string(), m.1, c, m.2, mieng, if m.1.is_empty() { 0.09 } else { 0.11 })));
    let tay = khop("leftMiddleProximal");
    for (g, h, ng) in [("tren", 60.0, 0.9), ("truoc", 10.0, 0.5)] {
        let do_ = NgoaiHinh { mau_mong: Some(bang.mong[1].1), ..c };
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
        let mut c1 = Canh1 { luoi: luoi.collect(), den: [Den::default()], ..Canh1::default() };
        chup(&mut c1, &ra.join(format!("{ten}.png")), (huong, nghieng), tam, cao, if ten.starts_with("xa_") { (760, 670) } else { (1000, 800) });
    }
}
