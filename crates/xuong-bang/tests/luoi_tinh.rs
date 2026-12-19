//! T-2 / T-4 (`GIAO_DIEN_THAY_NHAN_VAT.md`): bảng Dáng người khi nhân vật đang xem là lưới tĩnh — lời giải thích thay
//! cho "Không có thanh nào.", nút Sinh lại xương (bật / mờ + dòng giải thích), nút Quay lại nhân vật cũ.
use egui::accesskit::Role;
use egui::{Event, Pos2, Rect};
use xuong_bang::chay_thu::{bam, ctx_moi, dau_vao};
use xuong_bang::kieu::*;
use xuong_bang::tao_than::BangTaoThan;
use xuong_bang::tao_than_tinh::{CHU_LUOI_TINH, KHONG_CO_GOC, NUT_QUAY_LAI, NUT_SINH_XUONG};

struct Nut {
    chu: String,
    vai: Role,
    o: Rect,
    tat: bool,
}

struct Phien {
    ctx: egui::Context,
    k: usize,
    b: BangTaoThan,
    nut: Vec<Nut>,
}

impl Phien {
    fn moi() -> Self {
        let ctx = ctx_moi();
        ctx.enable_accesskit();
        Phien { ctx, k: 0, b: BangTaoThan::default(), nut: vec![] }
    }

    fn khung(&mut self, xem: &XemTaoThan, sk: Vec<Event>) -> Vec<Lenh> {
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

    fn ve(&mut self, xem: &XemTaoThan) {
        self.khung(xem, vec![]);
        self.khung(xem, vec![]);
    }

    fn tim(&self, chu: &str) -> &Nut {
        let d: Vec<&Nut> = self.nut.iter().filter(|n| n.vai == Role::Button && n.chu == chu).collect();
        assert_eq!(d.len(), 1, "{chu:?} phải duy nhất");
        d[0]
    }

    fn co_chu(&self, chu: &str) -> bool {
        self.nut.iter().any(|n| n.chu.contains(chu))
    }

    fn bam(&mut self, xem: &XemTaoThan, chu: &str) -> Vec<Lenh> {
        let mut k = bam(self.tim(chu).o.center());
        k.push(vec![]);
        k.into_iter().flat_map(|sk| self.khung(xem, sk)).collect()
    }
}

#[test]
fn luoi_tinh_co_loi_giai_thich_va_nut() {
    let mut p = Phien::moi();
    // không phải lưới tĩnh: giữ nguyên chữ cũ (ảnh chuẩn / cổng GD-8.1 không đổi)
    p.ve(&XemTaoThan::default());
    assert!(p.co_chu("Không có thanh nào.") && !p.co_chu(CHU_LUOI_TINH));
    // lưới tĩnh, có nhân vật gốc để chép, còn nhân vật cũ
    let xem = XemTaoThan { luoi_tinh: Some(LuoiTinhXem { co_nhan_vat_cu: true, sinh_xuong: Some(true) }), ..Default::default() };
    p.ve(&xem);
    assert!(p.co_chu(CHU_LUOI_TINH) && !p.co_chu("Không có thanh nào.") && !p.co_chu(KHONG_CO_GOC));
    assert!(!p.tim(NUT_SINH_XUONG).tat);
    assert_eq!(p.bam(&xem, NUT_SINH_XUONG), vec![Lenh::Xem(LenhXem::SinhLaiXuong)]);
    assert_eq!(p.bam(&xem, NUT_QUAY_LAI), vec![Lenh::Xem(LenhXem::QuayLaiNhanVatCu)]);
    // tệp GLB mở thẳng: không có nhân vật gốc ⇒ nút mờ + lời giải thích, không có Quay lại
    let xem = XemTaoThan { luoi_tinh: Some(LuoiTinhXem { co_nhan_vat_cu: false, sinh_xuong: Some(false) }), ..Default::default() };
    p.ve(&xem);
    assert!(p.tim(NUT_SINH_XUONG).tat && p.co_chu(KHONG_CO_GOC) && !p.co_chu(NUT_QUAY_LAI));
    assert!(p.bam(&xem, NUT_SINH_XUONG).is_empty());
    // đã có xương: không hiện nút Sinh lại xương
    let xem = XemTaoThan { luoi_tinh: Some(LuoiTinhXem { co_nhan_vat_cu: true, sinh_xuong: None }), ..Default::default() };
    p.ve(&xem);
    assert!(p.co_chu(CHU_LUOI_TINH) && !p.co_chu(NUT_SINH_XUONG) && p.co_chu(NUT_QUAY_LAI));
}
