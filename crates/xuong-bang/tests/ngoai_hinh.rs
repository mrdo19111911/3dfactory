//! Phần "Màu sắc": mỗi bộ phận một thanh 0..1 + ô màu; kéo một thanh hay "Tất cả" = một lần kéo `DatNgoaiHinh`; ô màu
//! sẵn và ô "Lông mi" phát đúng ngoại hình mới; "Về màu mặc định" trả về gốc.
use egui::accesskit::Role;
use egui::{Event, Key, Modifiers, Pos2, Rect};
use xuong_bang::chay_thu::{bam, ctx_moi, dau_vao, keo, phim};
use xuong_bang::kieu::*;
use xuong_bang::mau_rgb::{doc_hex, hex, sang_u8};
use xuong_bang::ngoai_hinh::{BangMau, MucMau, NgoaiHinh};
use xuong_bang::ngoai_hinh_bang;
use xuong_bang::thanh_keo::TheoDoiKeo;
use xuong_bang::vung_da::{chieu_da, lab, trong_vung_da};

struct Phien {
    ctx: egui::Context,
    k: usize,
    n: NgoaiHinh,
    mo: bool,
    keo: TheoDoiKeo,
    /// Tám bảng màu giả (= gói nhúng `mau/<mã>`).
    bang: BangMau,
    /// (chữ, vai, ô) của khung gần nhất.
    o: Vec<(String, Role, Rect)>,
}

impl Phien {
    fn moi() -> Self {
        let ctx = ctx_moi();
        ctx.enable_accesskit();
        let mut p = Phien { ctx, k: 0, n: NgoaiHinh::default(), mo: true, keo: TheoDoiKeo::default(), bang: xuong_bang::gia::bang_mau(), o: vec![] };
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
            let kq = self.ctx.clone().run_ui(vao, |ui| ngoai_hinh_bang::ve(ui, &self.n, &self.bang, &mut self.mo, &mut self.keo, &mut ra));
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

    /// Bấm vào ô hex, chọn hết, gõ `chu`, Enter.
    fn go_hex(&mut self, chu: &str) -> Vec<Lenh> {
        let o = self.o.iter().find(|x| x.1 == Role::TextInput).unwrap_or_else(|| panic!("không thấy ô hex trong {:?}", self.o)).2;
        let het = Modifiers { ctrl: true, command: true, ..Modifiers::NONE };
        let chon = Event::Key { key: Key::A, physical_key: None, pressed: true, repeat: false, modifiers: het };
        let mut k = bam(o.center());
        k.extend([vec![chon], vec![Event::Text(chu.into())], vec![phim(Key::Enter, true)], vec![phim(Key::Enter, false)], vec![]]);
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
    let nguc = p.bang.nguc[1].clone();
    p.bam(&nguc.0);
    assert_eq!(p.n.mau_nguc, Some(nguc.1));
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
    let mat = p.bang.mat[2].clone();
    p.bam(&mat.0);
    assert_eq!(p.n, NgoaiHinh { mau_mat: mat.1, ..NgoaiHinh::default() });
    let mut p = Phien::moi();
    p.bam("Chọn màu: Môi");
    let moi = p.bang.moi[0].clone();
    p.bam(&moi.0);
    assert_eq!(p.n.mau_moi, Some(moi.1));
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
fn keo_thanh_r_cua_da_di_het_vung_da_va_ve_dung_mau_cu() {
    let mut p = Phien::moi();
    p.bam("Chọn màu: Da");
    let cu = p.n.mau_da;
    mot_lan(&p.keo_het("R"));
    // thanh đi từng nấc 1/255 nên dừng cách mép vùng (L* 24, 81) tối đa một nấc (~0,4 L*)
    let m = p.n.mau_da;
    assert!(trong_vung_da(m) && lab(m)[0] > 80.5, "R cao nhất phải tới da sáng nhất: {} Lab {:?}", hex(m), lab(m));
    assert_eq!(p.n, NgoaiHinh { mau_da: m, ..NgoaiHinh::default() });
    // Kéo hết sang trái rồi, vẫn giữ chuột, quay về chỗ cũ: một lần kéo, màu về đúng từng bit.
    p.bam("Về màu mặc định");
    p.bam("Chọn màu: Da");
    let o = p.tim("R", Some(Role::Slider));
    let y = o.center().y;
    let cho = Pos2::new(o.left() + 6.0 + (o.width() - 12.0) * sang_u8(cu)[0] as f32 / 255.0, y);
    let trai = Pos2::new(o.left() - 20.0, y);
    let (mut di, ve) = (keo(cho, trai, 8), keo(trai, cho, 8));
    di.pop();
    let mut l = p.chay(di);
    let m = p.n.mau_da;
    assert!(trong_vung_da(m) && lab(m)[0] < 24.5, "R thấp nhất phải tới da tối nhất: {} Lab {:?}", hex(m), lab(m));
    l.extend(p.chay(ve.into_iter().skip(2).chain([vec![]]).collect()));
    mot_lan(&l);
    assert_eq!(p.n.mau_da, cu);
}

#[test]
fn go_hex_da_ngoai_vung_thi_dua_ve_mau_gan_nhat_va_bao() {
    const BAO: &str = "Đã đưa về màu da người thật gần nhất";
    let mut p = Phien::moi();
    p.bam("Chọn màu: Da");
    let co_bao = |p: &Phien| p.o.iter().any(|x| x.0 == BAO);
    // trong vùng: đúng màu đã gõ, không báo
    let l = p.go_hex("#BF9379");
    assert_eq!(l, vec![Lenh::DatNgoaiHinh(NgoaiHinh { mau_da: doc_hex("#BF9379").unwrap(), ..NgoaiHinh::default() })]);
    assert!(!co_bao(&p));
    // ngoài vùng (xanh lá)
    p.go_hex("00ff00");
    let m = p.n.mau_da;
    assert_eq!(m, chieu_da(doc_hex("#00FF00").unwrap()));
    assert!(trong_vung_da(m) && co_bao(&p), "{} {:?}", hex(m), p.o);
    // sai định dạng: không lệnh, không đổi màu, ô hiện lại mã đang dùng
    for sai in ["#12345", "xin chao"] {
        assert!(p.go_hex(sai).is_empty(), "{sai}");
        assert_eq!(p.n.mau_da, m);
        assert!(p.o.iter().any(|x| x.1 == Role::TextInput && x.0 == hex(m)), "{sai}: {:?}", p.o);
    }
}

/// D28: hàng "Màu tóc" lấy bảng `toc`; hàng lông mày vẫn lấy bảng `may`.
#[test]
fn mau_toc_dung_bang_toc_long_may_van_bang_may() {
    let mut p = Phien::moi();
    p.bam("Chọn màu: Màu tóc");
    p.bam("Bạch kim");
    assert_eq!(p.n.mau_toc, Some(p.bang.toc.iter().find(|x| x.0 == "Bạch kim").unwrap().1));
    let mut q = Phien::moi();
    q.bam("Chọn màu: Lông mày, lông mi");
    q.bam("Vàng sẫm");
    assert_eq!(q.n.mau_long_may, p.bang.may.iter().find(|x| x.0 == "Vàng sẫm").unwrap().1);
}
