//! Màu tóc ở bước Tóc: ô màu sẵn và "Màu gốc" phát đúng một `DatNgoaiHinh`; kéo "Đậm nhạt" = một lần kéo, tối đa 1.
use egui::accesskit::Role;
use egui::{Event, Key, Modifiers, Pos2, Rect};
use xuong_bang::chay_thu::{bam, ctx_moi, dau_vao, keo, phim};
use xuong_bang::chon_toc::BangChonToc;
use xuong_bang::kieu::*;
use xuong_bang::mau_rgb::{doc_hex, hex};
use xuong_bang::ngoai_hinh::{MucMau, OMau, TOC_MAC_DINH};

/// 6 màu tóc sẵn (bảng giả = gói nhúng `mau/toc`).
fn toc_san() -> Vec<OMau> {
    xuong_bang::gia::bang_mau().toc
}

struct Phien {
    ctx: egui::Context,
    k: usize,
    n: NgoaiHinh,
    b: BangChonToc,
    o: Vec<(String, Role, Rect)>,
}

impl Phien {
    fn moi() -> Self {
        let ctx = ctx_moi();
        ctx.enable_accesskit();
        let mut p = Phien { ctx, k: 0, n: NgoaiHinh::default(), b: BangChonToc::default(), o: vec![] };
        p.chay(vec![vec![], vec![]]);
        p
    }

    fn chay(&mut self, khung: Vec<Vec<Event>>) -> Vec<Lenh> {
        let mut het = Vec::new();
        for sk in khung {
            let vao = dau_vao(400.0, 600.0, sk, self.k as f64 / 60.0);
            self.k += 1;
            let mut ra = Vec::new();
            let kq = self.ctx.clone().run_ui(vao, |ui| self.b.ve_mau(ui, &self.n, &toc_san(), &mut ra));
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

    fn tim(&self, chu: &str) -> Rect {
        self.o.iter().find(|x| x.0 == chu).unwrap_or_else(|| panic!("không thấy {chu:?} trong {:?}", self.o)).2
    }

    fn bam(&mut self, chu: &str) -> Vec<Lenh> {
        let mut k = bam(self.tim(chu).center());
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

#[test]
fn o_mau_phat_dung_mau_va_ve_mau_goc() {
    let mut p = Phien::moi();
    for (ten, c) in toc_san() {
        let l = p.bam(&format!("Màu tóc: {ten}"));
        assert_eq!(l, vec![Lenh::DatNgoaiHinh(NgoaiHinh { mau_toc: Some(c), ..NgoaiHinh::default() })], "{ten}");
    }
    p.bam("Màu gốc");
    assert_eq!(p.n, NgoaiHinh::default());
}

#[test]
fn keo_dam_nhat_la_mot_lan_keo_va_khong_qua_1() {
    let mut p = Phien::moi();
    let o = p.o.iter().find(|x| x.1 == Role::Slider).expect("thanh đậm nhạt").2;
    let mut k = keo(o.center(), Pos2::new(o.right() + 40.0, o.center().y), 8);
    k.push(vec![]);
    let l = p.chay(k);
    assert_eq!((&l[0], &l[l.len() - 1]), (&Lenh::BatDauKeo, &Lenh::KetThucKeo), "{l:?}");
    assert!(l[1..l.len() - 1].iter().all(|x| matches!(x, Lenh::DatNgoaiHinh(_))), "{l:?}");
    let chuan = NgoaiHinh::default();
    assert_eq!(p.n, NgoaiHinh { muc: MucMau { toc: 1.0, ..chuan.muc }, ..chuan }, "chỉ mức tóc đổi");
}

#[test]
fn thanh_r_tu_chon_doi_dung_mau_toc_mot_lan_keo() {
    let mut p = Phien::moi();
    p.bam("Tự chọn…");
    let o = p.o.iter().find(|x| x.0 == "R" && x.1 == Role::Slider).expect("thanh R").2;
    let mut k = keo(o.center(), Pos2::new(o.right() + 40.0, o.center().y), 8);
    k.push(vec![]);
    let l = p.chay(k);
    assert_eq!((&l[0], &l[l.len() - 1]), (&Lenh::BatDauKeo, &Lenh::KetThucKeo), "{l:?}");
    assert!(l[1..l.len() - 1].iter().all(|x| matches!(x, Lenh::DatNgoaiHinh(_))), "{l:?}");
    let g = TOC_MAC_DINH;
    assert_eq!(g, toc_san()[1].1);
    assert_eq!(p.n, NgoaiHinh { mau_toc: Some([1.0, g[1], g[2]]), ..NgoaiHinh::default() }, "chỉ kênh R của màu tóc đổi, tới 255");
}

#[test]
fn go_hex_tu_chon_doi_dung_mau_toc_sai_dinh_dang_thi_khong() {
    let mut p = Phien::moi();
    p.bam("Tự chọn…");
    let moi = NgoaiHinh { mau_toc: doc_hex("#96145A"), ..NgoaiHinh::default() };
    assert_eq!(p.go_hex("#96145A"), vec![Lenh::DatNgoaiHinh(moi)]);
    assert_eq!((p.n, hex(p.n.mau_toc.unwrap())), (moi, "#96145A".to_owned()));
    for sai in ["#12345", "xin chao"] {
        assert!(p.go_hex(sai).is_empty(), "{sai}");
        assert_eq!(p.n, moi, "{sai}");
    }
}
