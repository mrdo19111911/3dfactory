//! Thanh "Chân tóc" trong bảng Tóc (GIAO_DIEN_CHAN_TOC.md C-2, C-3, C-6 f): tìm được theo tên truy cập, kéo tới hai biên
//! ra đúng −20 / +40 (mm nguyên), cả lần kéo bọc `BatDauKeo … KetThucKeo`, mờ khi không đội tóc, "Đặt lại chân tóc" về 0.
use egui::accesskit::Role;
use egui::{Event, Pos2, Rect};
use xuong_bang::chay_thu::{bam, ctx_moi, dau_vao, keo};
use xuong_bang::chon_toc::BangChonToc;
use xuong_bang::kieu::*;

struct Phien {
    ctx: egui::Context,
    k: usize,
    xem: XemChonToc,
    b: BangChonToc,
    /// (nhãn, vai trò, ô, bị mờ) của cây AccessKit khung vừa rồi.
    o: Vec<(String, Role, Rect, bool)>,
}

impl Phien {
    fn moi(nang: f32, co_toc: bool) -> Self {
        let ctx = ctx_moi();
        ctx.enable_accesskit();
        let mut xem = xuong_bang::gia::chon_toc();
        xem.nang_mm = nang;
        if !co_toc {
            xem.dang_chon = None;
        }
        let mut p = Phien { ctx, k: 0, xem, b: BangChonToc::default(), o: vec![] };
        p.chay(vec![vec![], vec![]]);
        p
    }

    /// Chạy các khung; lệnh `DatNangToc` được "app" áp ngay vào `xem` như app thật.
    fn chay(&mut self, khung: Vec<Vec<Event>>) -> Vec<Lenh> {
        let mut het = Vec::new();
        for sk in khung {
            let vao = dau_vao(500.0, 1400.0, sk, self.k as f64 / 60.0);
            self.k += 1;
            let mut ra = Vec::new();
            let xem = self.xem.clone();
            let kq = self.ctx.clone().run_ui(vao, |ui| self.b.ve(ui, &xem, &mut ra));
            let cay = kq.platform_output.accesskit_update.clone();
            kq.drop_without_applying_deltas();
            self.o = cay.map_or(vec![], |c| {
                c.nodes.iter().filter_map(|(_, n)| {
                    let b = n.bounds()?;
                    let o = Rect::from_min_max(Pos2::new(b.x0 as f32, b.y0 as f32), Pos2::new(b.x1 as f32, b.y1 as f32));
                    Some((n.label().or(n.value()).unwrap_or("").to_owned(), n.role(), o, n.is_disabled()))
                }).collect()
            });
            for l in &ra {
                if let Lenh::DatNangToc { moi, .. } = l {
                    self.xem.nang_mm = *moi;
                }
            }
            het.extend(ra);
        }
        het
    }

    fn nut(&self, chu: &str) -> (String, Role, Rect, bool) {
        self.o.iter().find(|x| x.0 == chu).cloned().unwrap_or_else(|| panic!("không thấy {chu:?}: {:?}", self.o))
    }
}

fn nang(l: &[Lenh]) -> Vec<f32> {
    l.iter().filter_map(|c| if let Lenh::DatNangToc { moi, .. } = c { Some(*moi) } else { None }).collect()
}

#[test]
fn tim_duoc_thanh_chan_toc_trong_cay_truy_cap() {
    let p = Phien::moi(0.0, true);
    let (_, vai, _, mo) = p.nut("Chân tóc");
    assert_eq!(vai, Role::Slider);
    assert!(!mo, "có tóc thì thanh phải bật");
    assert!(p.nut("Đặt lại chân tóc").3, "đang 0 thì nút đặt lại mờ");
}

#[test]
fn f_keo_toi_hai_bien_ra_dung_40_va_tru_20_mot_lan_keo() {
    let mut p = Phien::moi(0.0, true);
    let o = p.nut("Chân tóc").2;
    let l = p.chay(keo(o.center(), Pos2::new(o.right() + 300.0, o.center().y), 10));
    let l2 = p.chay(vec![vec![], vec![]]);
    assert_eq!(nang(&l).last(), Some(&40.0), "{l:?}");
    assert!(nang(&l).iter().all(|v| v.fract() == 0.0 && TOC_NANG_KHOANG.contains(v)), "bước 1 mm: {l:?}");
    assert_eq!(l.first(), Some(&Lenh::BatDauKeo), "{l:?}");
    assert_eq!(l.iter().chain(&l2).filter(|c| **c == Lenh::KetThucKeo).count(), 1, "một lần kéo = một bước");
    let o = p.nut("Chân tóc").2;
    let l = p.chay(keo(o.center(), Pos2::new(o.left() - 300.0, o.center().y), 10));
    assert_eq!(nang(&l).last(), Some(&-20.0), "{l:?}");
    // cu của lệnh = giá trị đang hiện
    assert!(l.iter().any(|c| matches!(c, Lenh::DatNangToc { cu, .. } if *cu == 40.0)), "{l:?}");
}

#[test]
fn dat_lai_ve_0_va_mo_khi_khong_co_toc() {
    let mut p = Phien::moi(12.0, true);
    assert!(!p.nut("Đặt lại chân tóc").3);
    let d = p.nut("Đặt lại chân tóc").2.center();
    let mut k = bam(d);
    k.push(vec![]);
    assert_eq!(p.chay(k), vec![Lenh::DatNangToc { cu: 12.0, moi: 0.0 }]);
    // không đội tóc: thanh mờ, kéo không phát gì
    let mut p = Phien::moi(0.0, false);
    assert!(p.nut("Chân tóc").3, "không tóc thì thanh mờ");
    let o = p.nut("Chân tóc").2;
    assert!(p.chay(keo(o.center(), Pos2::new(o.right() + 300.0, o.center().y), 6)).is_empty());
}
