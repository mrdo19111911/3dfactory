//! Phần "Màu sắc": mỗi bộ phận một thanh 0..1 + ô màu; kéo một thanh hay "Tất cả" = một lần kéo `DatNgoaiHinh`; ô màu
//! sẵn và ô "Lông mi" phát đúng ngoại hình mới; "Về màu mặc định" trả về gốc.
use egui::accesskit::Role;
use egui::{Event, Pos2, Rect};
use xuong_bang::chay_thu::{bam, ctx_moi, dau_vao, keo};
use xuong_bang::kieu::*;
use xuong_bang::ngoai_hinh::{MucMau, NgoaiHinh, MAT_SAN};
use xuong_bang::ngoai_hinh_bang;
use xuong_bang::thanh_keo::TheoDoiKeo;

struct Phien {
    ctx: egui::Context,
    k: usize,
    n: NgoaiHinh,
    mo: bool,
    keo: TheoDoiKeo,
    /// (chữ, vai, ô) của khung gần nhất.
    o: Vec<(String, Role, Rect)>,
}

impl Phien {
    fn moi() -> Self {
        let ctx = ctx_moi();
        ctx.enable_accesskit();
        let mut p = Phien { ctx, k: 0, n: NgoaiHinh::default(), mo: true, keo: TheoDoiKeo::default(), o: vec![] };
        p.chay(vec![vec![], vec![]]);
        p
    }

    /// Chạy các khung; lệnh phát ra được áp ngay như app.
    fn chay(&mut self, khung: Vec<Vec<Event>>) -> Vec<Lenh> {
        let mut het = Vec::new();
        for sk in khung {
            let vao = dau_vao(600.0, 900.0, sk, self.k as f64 / 60.0);
            self.k += 1;
            let mut ra = Vec::new();
            self.keo.dau_khung();
            let kq = self.ctx.clone().run_ui(vao, |ui| ngoai_hinh_bang::ve(ui, &self.n, &mut self.mo, &mut self.keo, &mut ra));
            self.keo.cuoi_khung(&mut ra);
            let cay = kq.platform_output.accesskit_update.clone();
            kq.drop_without_applying_deltas();
            self.o = cay.map_or(vec![], |c| {
                let mot = |n: &egui::accesskit::Node| {
                    let b = n.bounds()?;
                    let o = Rect::from_min_max(Pos2::new(b.x0 as f32, b.y0 as f32), Pos2::new(b.x1 as f32, b.y1 as f32));
                    Some((n.label().or(n.value()).unwrap_or("").to_owned(), n.role(), o))
                };
                c.nodes.iter().filter_map(|(_, n)| mot(n)).collect()
            });
            for l in &ra {
                if let Lenh::DatNgoaiHinh(m) = l {
                    self.n = *m;
                }
            }
            het.extend(ra);
        }
        het
    }

    fn tim(&self, chu: &str, vai: Option<Role>) -> Rect {
        let hop = |x: &&(String, Role, Rect)| x.0 == chu && vai.is_none_or(|v| v == x.1);
        self.o.iter().find(hop).unwrap_or_else(|| panic!("không thấy {chu:?} trong {:?}", self.o)).2
    }

    fn bam(&mut self, chu: &str) -> Vec<Lenh> {
        let mut k = bam(self.tim(chu, None).center());
        k.extend([vec![], vec![]]);
        self.chay(k)
    }

    /// Kéo thanh `ten` tới đầu phải.
    fn keo_het(&mut self, ten: &str) -> Vec<Lenh> {
        let o = self.tim(ten, Some(Role::Slider));
        let mut k = keo(o.center(), Pos2::new(o.right() + 40.0, o.center().y), 8);
        k.push(vec![]);
        self.chay(k)
    }
}

/// Đúng một lần kéo: BatDauKeo, các `DatNgoaiHinh`, KetThucKeo.
fn mot_lan(l: &[Lenh]) {
    assert!(l.len() >= 3, "{l:?}");
    assert_eq!((&l[0], &l[l.len() - 1]), (&Lenh::BatDauKeo, &Lenh::KetThucKeo), "{l:?}");
    assert!(l[1..l.len() - 1].iter().all(|x| matches!(x, Lenh::DatNgoaiHinh(_))), "{l:?}");
}

#[test]
fn moi_thanh_doi_dung_muc_cua_no_va_tat_ca_dat_chung() {
    let doc: [(&str, fn(&MucMau) -> f32); 7] = [
        ("Da", |m| m.da),
        ("Môi", |m| m.moi),
        ("Mắt", |m| m.mat),
        ("Lông mày, lông mi", |m| m.may),
        ("Răng, lưỡi", |m| m.mieng),
        ("Móng", |m| m.mong),
        ("Màu tóc", |m| m.toc),
    ];
    for (i, (ten, _)) in doc.iter().enumerate() {
        let mut p = Phien::moi();
        mot_lan(&p.keo_het(ten));
        for (j, (t, f)) in doc.iter().enumerate() {
            assert_eq!(f(&p.n.muc), if i == j { 1.0 } else { 0.5 }, "kéo {ten:?}, đọc {t:?}");
        }
    }
    let mut p = Phien::moi();
    mot_lan(&p.keo_het("Tất cả"));
    assert_eq!(p.n.muc, MucMau::deu(1.0), "kéo quá đầu phải không vượt 1");
}

#[test]
fn nguc_mac_dinh_tat_keo_thanh_va_tick_long_mu() {
    let mut p = Phien::moi();
    assert_eq!((p.n.muc.nguc, p.n.long_mu, p.n.mau_nguc), (0.0, false, None));
    mot_lan(&p.keo_het("Ngực"));
    assert_eq!((p.n.muc.nguc, p.n.muc.da, p.n.muc.moi), (1.0, 0.5, 0.5));
    p.bam("Chọn màu: Ngực");
    p.bam(xuong_bang::ngoai_hinh::NGUC_SAN[1].0);
    assert_eq!(p.n.mau_nguc, Some(xuong_bang::ngoai_hinh::NGUC_SAN[1].1));
    // "Tất cả" không đụng tới quầng ngực
    let mut q = Phien::moi();
    mot_lan(&q.keo_het("Tất cả"));
    assert_eq!(q.n.muc.nguc, 0.0);
    let mut r = Phien::moi();
    let l = r.bam("Lông vùng kín");
    assert!(r.n.long_mu && l == vec![Lenh::DatNgoaiHinh(r.n)], "{l:?}");
    r.bam("Về màu mặc định");
    assert_eq!(r.n, NgoaiHinh::default());
    let da = [0.52, 0.29, 0.19];
    let c = xuong_bang::ngoai_hinh::nguc_theo_da(da);
    assert!(c.iter().zip(da).all(|(x, d)| *x < d) && c[0] / c[1] > da[0] / da[1], "{c:?}");
}

#[test]
fn mau_san_long_mi_va_ve_mac_dinh() {
    let mut p = Phien::moi();
    assert!(p.bam("Chọn màu: Mắt").is_empty());
    p.bam(MAT_SAN[2].0);
    assert_eq!(p.n, NgoaiHinh { mau_mat: MAT_SAN[2].1, ..NgoaiHinh::default() });
    let mut p = Phien::moi();
    p.bam("Chọn màu: Môi");
    p.bam(xuong_bang::ngoai_hinh::MOI_SAN[0].0);
    assert_eq!(p.n.mau_moi, Some(xuong_bang::ngoai_hinh::MOI_SAN[0].1));
    p.bam("Theo màu da");
    assert_eq!(p.n.mau_moi, None);
    let mut p = Phien::moi();
    p.bam("Lông mi");
    assert!(!p.n.long_mi);
    p.bam("Về màu mặc định");
    assert_eq!(p.n, NgoaiHinh::default());
    // gập lại → không còn thanh
    p.bam("–  Màu sắc");
    assert!(p.o.iter().all(|x| x.1 != Role::Slider) && !p.mo);
}

#[test]
fn thanh_g_cua_da_dung_o_mep_vung_da_nguoi_that() {
    use xuong_bang::mau_rgb::{lab, sang_u8, trong_vung_da};
    let mut p = Phien::moi();
    p.bam("Chọn màu: Da");
    let cu = p.n.mau_da;
    mot_lan(&p.keo_het("G"));
    let m = p.n.mau_da;
    assert!(trong_vung_da(m), "Lab {:?}", lab(m));
    let (s0, s1) = (sang_u8(cu), sang_u8(m));
    assert!(s1[1] > s0[1] && s1[1] < 255, "G phải tăng rồi dừng ở mép vùng: {s0:?} → {s1:?}");
    assert_eq!((m[0], m[2]), (cu[0], cu[2]), "R, B giữ nguyên");
    assert_eq!(p.n, NgoaiHinh { mau_da: m, ..NgoaiHinh::default() });
}
