//! Bảng Công cụ (chặng C2): danh sách, ô gõ, nút Chạy / Huỷ, kết quả, tên AccessKit duy nhất.
use egui::accesskit::Role;
use egui::{Event, Pos2, Rect};
use xuong_bang::chay_thu::{bam, ctx_moi, dau_vao};
use xuong_bang::cong_cu::{BangCongCu, KetQuaCongCuXem, XemCongCu};
use xuong_bang::gia;
use xuong_bang::kieu::*;

struct Nut {
    chu: String,
    vai: Role,
    o: Rect,
    tat: bool,
}

struct Phien {
    ctx: egui::Context,
    k: usize,
    b: BangCongCu,
    nut: Vec<Nut>,
}

impl Phien {
    fn moi() -> Self {
        let ctx = ctx_moi();
        ctx.enable_accesskit();
        Phien { ctx, k: 0, b: BangCongCu::default(), nut: vec![] }
    }

    fn khung(&mut self, xem: &XemCongCu, sk: Vec<Event>) -> Vec<Lenh> {
        let vao = dau_vao(500.0, 800.0, sk, self.k as f64 / 60.0);
        self.k += 1;
        let mut ra = Vec::new();
        let kq = self.ctx.clone().run_ui(vao, |ui| self.b.ve(ui, xem, &mut ra));
        let cay = kq.platform_output.accesskit_update.clone();
        kq.drop_without_applying_deltas();
        self.nut = cay.map_or(vec![], |c| {
            c.nodes
                .iter()
                .filter_map(|(_, n)| {
                    let b = n.bounds()?;
                    let o = Rect::from_min_max(Pos2::new(b.x0 as f32, b.y0 as f32), Pos2::new(b.x1 as f32, b.y1 as f32));
                    Some(Nut { chu: n.label().or(n.value()).unwrap_or("").to_owned(), vai: n.role(), o, tat: n.is_disabled() })
                })
                .collect()
        });
        ra
    }

    fn ve(&mut self, xem: &XemCongCu) {
        self.khung(xem, vec![]);
        self.khung(xem, vec![]);
    }

    fn tim(&self, chu: &str, vai: Role) -> &Nut {
        let d: Vec<&Nut> = self.nut.iter().filter(|n| n.vai == vai && n.chu == chu).collect();
        assert_eq!(d.len(), 1, "{chu:?} phải duy nhất, có {} trong {:?}", d.len(), self.nut.iter().map(|n| &n.chu).collect::<Vec<_>>());
        d[0]
    }

    fn bam(&mut self, xem: &XemCongCu, chu: &str) -> Vec<Lenh> {
        let p = self.tim(chu, Role::Button).o.center();
        let mut k = bam(p);
        k.push(vec![]);
        k.into_iter().flat_map(|sk| self.khung(xem, sk)).collect()
    }

    fn go(&mut self, xem: &XemCongCu, o: &str, chu: &str) {
        let p = self.tim(o, Role::TextInput).o.center();
        let mut k = bam(p);
        k.push(vec![Event::Text(chu.into())]);
        k.push(vec![]);
        for sk in k {
            self.khung(xem, sk);
        }
    }

    fn co_chu(&self, chu: &str) -> bool {
        self.nut.iter().any(|n| n.chu.contains(chu))
    }
}

fn chay(dung: &str, ts: &[(&str, &str)]) -> Vec<Lenh> {
    vec![Lenh::Xem(LenhXem::ChayCongCu { dung: dung.into(), tham_so: ts.iter().map(|&(a, b)| (a.into(), b.into())).collect() })]
}

#[test]
fn danh_sach_rong_co_dong_bao() {
    let (mut p, xem) = (Phien::moi(), XemCongCu::default());
    p.ve(&xem);
    assert!(p.co_chu("Không tìm thấy công cụ nào (thư mục plugins)."));
    assert!(!p.nut.iter().any(|n| n.vai == Role::Button));
}

#[test]
fn lenh_khong_tham_so_va_canh_bao_ra_luoi() {
    let (mut p, xem) = (Phien::moi(), gia::cong_cu());
    p.ve(&xem);
    assert!(p.co_chu("Kết quả sẽ thay nhân vật đang xem, mất lịch sử hoàn tác."));
    assert_eq!(p.bam(&xem, "Chạy lam_min.chay"), chay("lam_min.chay", &[]));
    let mut xem2 = gia::cong_cu();
    xem2.ds[0].ra_luoi = false;
    let mut q = Phien::moi();
    q.ve(&xem2);
    assert!(!q.co_chu("Kết quả sẽ thay"), "không ra lưới thì không có cảnh báo");
}

#[test]
fn mac_dinh_va_bat_buoc() {
    let (mut p, xem) = (Phien::moi(), gia::cong_cu());
    p.ve(&xem);
    assert_eq!(p.bam(&xem, "Chạy do_dac.do"), chay("do_dac.do", &[("don_vi", "cm")]));
    assert!(p.tim("Chạy doi_ten.xuong", Role::Button).tat, "tham số bắt buộc rỗng ⇒ khoá");
    assert!(p.bam(&xem, "Chạy doi_ten.xuong").is_empty());
    p.go(&xem, "doi_ten.xuong bang", "  ");
    assert!(p.tim("Chạy doi_ten.xuong", Role::Button).tat, "chỉ khoảng trắng vẫn khoá");
    p.go(&xem, "doi_ten.xuong bang", "vrm");
    assert!(!p.tim("Chạy doi_ten.xuong", Role::Button).tat);
    assert_eq!(p.bam(&xem, "Chạy doi_ten.xuong"), chay("doi_ten.xuong", &[("bang", "vrm")]));
    // ẩn rồi hiện lại: chữ vẫn còn
    p.nut.clear();
    p.ve(&xem);
    assert_eq!(p.bam(&xem, "Chạy doi_ten.xuong"), chay("doi_ten.xuong", &[("bang", "vrm")]));
}

#[test]
fn dang_chay_co_huy_va_khoa_nut_khac() {
    let mut xem = gia::cong_cu();
    xem.dang_chay = Some("do_dac.do".into());
    let mut p = Phien::moi();
    p.ve(&xem);
    assert!(p.co_chu("Huỷ do_dac.do"));
    assert!(p.tim("Chạy lam_min.chay", Role::Button).tat);
    assert!(p.tim("Chạy doi_ten.xuong", Role::Button).tat);
    assert!(!p.nut.iter().any(|n| n.chu == "Chạy do_dac.do"), "lệnh đang chạy không còn nút Chạy");
    assert_eq!(p.bam(&xem, "Huỷ do_dac.do"), vec![Lenh::Xem(LenhXem::HuyCongCu)]);
}

#[test]
fn ket_qua_loi_va_tep_van_ban() {
    let mut xem = gia::cong_cu();
    xem.ket_qua = Some(KetQuaCongCuXem { dung: "do_dac.do".into(), loi: Some("hỏng rồi".into()), tep: vec!["a.txt".into()], van_ban: "VBAN".into(), giay: 1.25 });
    let mut p = Phien::moi();
    p.ve(&xem);
    assert!(p.co_chu("hỏng rồi") && p.co_chu("do_dac.do — 1.2") && !p.co_chu("VBAN") && !p.co_chu("a.txt"));
    xem.ket_qua = Some(KetQuaCongCuXem { dung: "do_dac.do".into(), loi: None, tep: vec!["C:/x/a.txt".into(), "C:/x/b.glb".into()], van_ban: "xin chào\nthế giới".into(), giay: 3.0 });
    p.ve(&xem);
    assert!(p.co_chu("C:/x/a.txt") && p.co_chu("C:/x/b.glb") && p.co_chu("xin chào") && p.co_chu("3.0 giây"));
}

#[test]
fn ten_accesskit_duy_nhat() {
    let mut xem = gia::cong_cu();
    xem.ds.push(xem.ds[1].clone());
    xem.ds[3].dung = "do_dac.do2".into();
    let mut p = Phien::moi();
    p.ve(&xem);
    for c in &xem.ds {
        p.tim(&format!("Chạy {}", c.dung), Role::Button);
        for (t, _) in &c.tham_so {
            p.tim(&format!("{} {t}", c.dung), Role::TextInput);
        }
    }
}
