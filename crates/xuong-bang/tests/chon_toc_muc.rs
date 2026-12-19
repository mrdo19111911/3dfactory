//! Bảng Tóc chia hai mục (P-5): "Kiểu tóc" (nút "Không tóc", lưới ô cuộn, ghi công) và "Điều chỉnh" ("Chân tóc", "Màu tóc").
//! 67 ô mà thanh "Chân tóc" vẫn nằm trong tầm nhìn; đóng "Kiểu tóc" thì lưới không vẽ, "Điều chỉnh" vẫn dùng được.
use egui::accesskit::Role;
use egui::{Event, Pos2, Rect};
use xuong_bang::chay_thu::{bam, ctx_moi, dau_vao, keo};
use xuong_bang::chon_toc::{BangChonToc, CAO_LUOI, GOI_Y_CHAN_TOC};
use xuong_bang::kieu::*;

struct Phien {
    ctx: egui::Context,
    k: usize,
    xem: XemChonToc,
    b: BangChonToc,
    man: (f32, f32),
    o: Vec<(String, Role, Rect)>,
}

fn xem_67() -> XemChonToc {
    let kieu = (0..67).map(|k| KieuTocXem { id: format!("toc_{k}"), ten: format!("Tóc {k} — Tác giả"), anh_nho: None }).collect();
    XemChonToc { kieu, dang_chon: Some("toc_1".into()), tham_so: Vec::new(), nang_mm: 0.0 }
}

impl Phien {
    fn moi(rong: f32, cao: f32) -> Self {
        let ctx = ctx_moi();
        ctx.enable_accesskit();
        let mut p = Phien { ctx, k: 0, xem: xem_67(), b: BangChonToc::default(), man: (rong, cao), o: vec![] };
        p.chay(vec![vec![], vec![]]);
        p
    }

    /// Vẽ như thẻ Tóc của bố cục: `ve_kieu` rồi `ve_dieu_chinh` (có hàng màu).
    fn chay(&mut self, khung: Vec<Vec<Event>>) -> Vec<Lenh> {
        let mut het = Vec::new();
        for sk in khung {
            let vao = dau_vao(self.man.0, self.man.1, sk, self.k as f64 / 60.0);
            self.k += 1;
            let mut ra = Vec::new();
            let (xem, n) = (self.xem.clone(), NgoaiHinh::default());
            let kq = self.ctx.clone().run_ui(vao, |ui| {
                self.b.ve_kieu(ui, &xem, &mut ra);
                self.b.ve_dieu_chinh(ui, &xem, Some((&n, &[])), &mut ra);
            });
            let cay = kq.platform_output.accesskit_update.clone();
            kq.drop_without_applying_deltas();
            self.o = cay.map_or(vec![], |c| {
                c.nodes.iter().filter_map(|(_, n)| {
                    let b = n.bounds()?;
                    let o = Rect::from_min_max(Pos2::new(b.x0 as f32, b.y0 as f32), Pos2::new(b.x1 as f32, b.y1 as f32));
                    Some((n.label().or(n.value()).unwrap_or("").to_owned(), n.role(), o))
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

    fn o(&self, chu: &str) -> Rect {
        self.o.iter().find(|x| x.0 == chu).map(|x| x.2).unwrap_or_else(|| panic!("không thấy {chu:?}: {:?}", self.o.iter().map(|x| &x.0).collect::<Vec<_>>()))
    }
}

fn nang(l: &[Lenh]) -> Vec<f32> {
    l.iter().filter_map(|c| if let Lenh::DatNangToc { moi, .. } = c { Some(*moi) } else { None }).collect()
}

#[test]
fn a_b_hai_muc_dung_thu_tu_va_dieu_chinh_o_duoi_kieu_tren_man() {
    for (r, c) in [(1280.0, 800.0), (500.0, 800.0), (300.0, 700.0)] {
        let p = Phien::moi(r, c);
        let (kieu, dieu) = (p.o("Kiểu tóc"), p.o("Điều chỉnh"));
        assert!(kieu.top() < dieu.top(), "Kiểu tóc phải trên Điều chỉnh: {kieu:?} {dieu:?}");
        let man = Rect::from_min_max(Pos2::ZERO, Pos2::new(r, c));
        let thanh = p.o("Chân tóc");
        assert!(man.contains_rect(thanh), "{r}x{c}: thanh Chân tóc ngoài tầm nhìn: {thanh:?}");
        assert!(man.contains_rect(p.o("Đặt lại chân tóc")) && man.contains_rect(p.o("Màu gốc")), "{r}x{c}");
        assert!(thanh.top() > dieu.top());
        // lưới ô bị chặn chiều cao: từ ô đầu tới thanh không quá CAO_LUOI + phần nút / tiêu đề
        assert!(thanh.top() - kieu.bottom() < CAO_LUOI + 120.0, "{r}x{c}: {kieu:?} {thanh:?}");
        assert_eq!(p.b.o.len(), 67);
    }
}

#[test]
fn c_dong_kieu_toc_thi_luoi_khong_ve_dieu_chinh_van_dung_duoc() {
    let mut p = Phien::moi(500.0, 800.0);
    let mut k = bam(p.o("Kiểu tóc").center());
    k.push(vec![]);
    assert!(p.chay(k).is_empty(), "đóng mục không phát lệnh");
    p.chay(vec![vec![]; 12]); // chờ hết hiệu ứng đóng
    assert!(p.b.o.iter().all(|o| *o == Rect::NOTHING), "lưới không vẽ khi mục đóng");
    assert!(p.b.vi_tri.lay("Bỏ tóc").is_none());
    let o = p.o("Chân tóc");
    let l = p.chay(keo(o.center(), Pos2::new(o.right() + 300.0, o.center().y), 10));
    assert_eq!(nang(&l).last(), Some(&40.0), "{l:?}");
}

#[test]
fn d_keo_chan_toc_va_bam_o_van_phat_dung_lenh() {
    let mut p = Phien::moi(500.0, 800.0);
    let o = p.o("Chân tóc");
    let l = p.chay(keo(o.center(), Pos2::new(o.right() + 300.0, o.center().y), 10));
    assert_eq!(nang(&l).last(), Some(&40.0), "{l:?}");
    assert_eq!(l.first(), Some(&Lenh::BatDauKeo));
    let c = p.b.o[3];
    let mut k = bam(c.center());
    k.push(vec![]);
    assert_eq!(p.chay(k), vec![Lenh::ChonToc { cu: Some("toc_1".into()), moi: Some("toc_3".into()) }]);
}

#[test]
fn chu_thich_chan_toc_la_hang_co_ten() {
    assert!(GOI_Y_CHAN_TOC.contains("0 = mặc định") && GOI_Y_CHAN_TOC.contains("5 cm"));
}
