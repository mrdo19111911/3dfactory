//! Ô "Chia nhỏ" + popup "Chỉnh chia nhỏ" trên dải Góc nhìn: tắt/bật, lệnh phát ra, hai thanh, dòng số tam giác, không tràn.
mod chung;
use egui::accesskit::Role;
use egui::{Event, Pos2, Rect};
use xuong_bang::chay_thu::{bam, ctx_moi, dau_vao, keo};
use xuong_bang::chia_nho::so_cham;
use xuong_bang::gia;
use xuong_bang::goc_nhin::BangGocNhin;
use xuong_bang::kieu::*;
use xuong_bang::kieu_xem::{ChiaNhoXem, CHIA_NHO_GOC, CHIA_NHO_LUOT};

type Nut = (String, Role, Rect);

struct Phien {
    ctx: egui::Context,
    k: usize,
    rong: f32,
    b: BangGocNhin,
    o: Vec<Nut>,
}

impl Phien {
    fn moi(rong: f32) -> Self {
        let ctx = ctx_moi();
        ctx.enable_accesskit();
        let mut p = Phien { ctx, k: 0, rong, b: BangGocNhin::default(), o: vec![] };
        p.chay(&gia::goc_nhin(), vec![vec![], vec![]]);
        p
    }

    fn chay(&mut self, xem: &XemGocNhin, khung: Vec<Vec<Event>>) -> Vec<Lenh> {
        let mut het = Vec::new();
        for sk in khung {
            let vao = dau_vao(self.rong, 800.0, sk, self.k as f64 / 60.0);
            self.k += 1;
            let mut ra = Vec::new();
            let kq = self.ctx.clone().run_ui(vao, |ui| self.b.ve(ui, xem, &mut ra));
            let cay = kq.platform_output.accesskit_update.clone();
            kq.drop_without_applying_deltas();
            self.o = cay.map_or(vec![], |c| {
                c.nodes.iter().filter_map(|(_, n)| {
                    let b = n.bounds()?;
                    let o = Rect::from_min_max(Pos2::new(b.x0 as f32, b.y0 as f32), Pos2::new(b.x1 as f32, b.y1 as f32));
                    Some((n.label().or(n.value()).unwrap_or("").to_owned(), n.role(), o))
                }).collect()
            });
            het.extend(ra);
        }
        het
    }

    fn o(&self, chu: &str) -> Rect {
        self.o.iter().find(|x| x.0 == chu).unwrap_or_else(|| panic!("không thấy {chu:?}")).2
    }

    fn bam(&mut self, xem: &XemGocNhin, chu: &str) -> Vec<Lenh> {
        let mut k = bam(self.o(chu).center());
        k.extend([vec![], vec![]]);
        self.chay(xem, k)
    }
}

fn bat() -> XemGocNhin {
    XemGocNhin { chia_nho: Some(ChiaNhoXem { goc_do: 15.0, so_luot: 2, so_tam: (70_000, 1_234_567) }), ..gia::goc_nhin() }
}

#[test]
fn tat_co_o_khong_co_nut_chinh() {
    let p = Phien::moi(1280.0);
    assert!(p.o.iter().any(|x| x.0 == "Chia nhỏ" && x.1 == Role::CheckBox));
    assert!(p.o.iter().all(|x| x.0 != "Chỉnh chia nhỏ"), "{:?}", p.o);
}

#[test]
fn bam_o_phat_bat_roi_tat() {
    let mut p = Phien::moi(1280.0);
    assert_eq!(p.bam(&gia::goc_nhin(), "Chia nhỏ"), vec![Lenh::Xem(LenhXem::ChiaNho(true))]);
    let xem = bat();
    p.chay(&xem, vec![vec![], vec![]]);
    assert_eq!(p.bam(&xem, "Chia nhỏ"), vec![Lenh::Xem(LenhXem::ChiaNho(false))]);
}

#[test]
fn bat_co_nut_popup_hai_thanh_va_dong_so() {
    let mut p = Phien::moi(1280.0);
    let xem = bat();
    p.chay(&xem, vec![vec![], vec![]]);
    assert!(p.bam(&xem, "Chỉnh chia nhỏ").is_empty(), "mở popup không phát lệnh");
    for t in ["Ngưỡng góc", "Số lượt"] {
        assert!(p.o.iter().any(|x| x.0 == t && x.1 == Role::Slider), "thiếu thanh {t}: {:?}", p.o);
    }
    assert!(p.o.iter().any(|x| x.0.contains("70.000 → 1.234.567 tam giác")), "{:?}", p.o);
}

#[test]
fn keo_thanh_phat_lenh_trong_khoang() {
    let mut p = Phien::moi(1280.0);
    let xem = bat();
    p.chay(&xem, vec![vec![], vec![]]);
    p.bam(&xem, "Chỉnh chia nhỏ");
    let o = p.o("Ngưỡng góc");
    // đang kéo (chuột còn giữ): không phát lệnh; thả: đúng một lệnh, giá trị trong khoảng và đúng đầu kéo tới
    let (dich, kenh) = (o.right() + 200.0, o.center());
    let mut k = keo(kenh, Pos2::new(dich, kenh.y), 8);
    let thả = k.pop().expect("khung thả");
    let l = p.chay(&xem, k);
    assert!(l.is_empty(), "đang kéo không được phát lệnh: {l:?}");
    let l = p.chay(&xem, vec![thả, vec![], vec![]]);
    assert_eq!(l.len(), 1, "thả tay phát đúng một lệnh: {l:?}");
    let Lenh::Xem(LenhXem::ChiaNhoGoc(v)) = l[0] else { panic!("{l:?}") };
    assert!((CHIA_NHO_GOC.0..=CHIA_NHO_GOC.1).contains(&v));
    assert_eq!(v, CHIA_NHO_GOC.1);
    let o = p.o("Số lượt");
    let mut k = keo(o.center(), Pos2::new(o.right() + 200.0, o.center().y), 8);
    let thả = k.pop().expect("khung thả");
    let l = p.chay(&xem, k);
    assert!(l.is_empty(), "đang kéo không được phát lệnh: {l:?}");
    let l = p.chay(&xem, vec![thả, vec![], vec![]]);
    assert_eq!(l, vec![Lenh::Xem(LenhXem::ChiaNhoLuot(CHIA_NHO_LUOT.1))], "{l:?}");
}

#[test]
fn so_cham_ngan_nghin() {
    assert_eq!([0, 999, 1000, 70_000, 1_234_567].map(so_cham), ["0", "999", "1.000", "70.000", "1.234.567"]);
}

#[test]
fn dai_khong_tran_o_240() {
    for rong in [1280.0, 480.0, 240.0] {
        for xem in [gia::goc_nhin(), bat()] {
            let mut p = Phien::moi(rong);
            p.chay(&xem, vec![vec![], vec![]]);
            let can: &[&str] = if xem.chia_nho.is_some() { &["Chia nhỏ", "Chỉnh chia nhỏ"] } else { &["Chia nhỏ"] };
            for chu in can {
                let x = p.o.iter().find(|x| x.0 == *chu).unwrap_or_else(|| panic!("rộng {rong}: mất ô {chu:?}: {:?}", p.o));
                assert!(x.2.left() >= -0.5 && x.2.right() <= rong + 0.5, "rộng {rong}: {chu} tràn {:?}", x.2);
            }
        }
    }
}
