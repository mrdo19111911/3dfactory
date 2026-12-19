//! KIỂM ĐỘC LẬP dùng chung `nhom_anh_vl.rs` (tóc thẻ, vải, mắt): ảnh nạp muộn, nhóm 1 theo vị trí vẽ, đổi vật liệu.
mod kiem_chung;
use kiem_chung::*;
use xuong_ve::kieu::*;
use xuong_ve::ngoai_man::{gpu_chung, NgoaiMan};
use xuong_ve::thiet_bi::so_loi_gpu;

const N: u32 = 96;

fn hop() -> (Vec3, Vec3) {
    (Vec3::splat(-0.12), Vec3::splat(0.12))
}

fn den() -> Vec<Den> {
    vec![Den { huong: -Vec3::Z, mau: [1.0; 3], cuong_do: 2.0, bong: false, diem: None, ..Den::default() }]
}

#[test]
fn anh_nap_muon_o_vai_toc_mat_dang_dung_hay_chua() {
    if !co_gpu() {
        return;
    }
    let m = may_cho(hop(), N, N);
    type Mk = fn(&[Option<IdAnh>]) -> VatLieu;
    let cac: [(&str, Mk, AnhRgba8); 3] = [
        ("vải", |i| VatLieu::Vai(VlVai { mau: i[0], mau_goc: [1.0; 3], bong_mo: 0.0, ..VlVai::default() }), anh_phang(4, [255, 0, 0, 255], true)),
        ("tóc", |i| VatLieu::Toc(VlToc { anh_alpha: i[0], ..VlToc::default() }), anh_phang(4, [0, 0, 0, 0], false)),
        ("mắt", |i| VatLieu::Mat(VlMat { mong: i[0], ..VlMat::default() }), anh_phang(4, [255, 0, 0, 255], true)),
    ];
    for (ten, mk, anh) in cac {
        let a2 = anh.clone();
        let mk_dong = move || {
            let mut d = Dong::moi(tam(0.1, true), hop(), mk);
            d.den = den();
            d.anh = vec![a2.clone()];
            d
        };
        let (muon, ngay, dau) = thu_nap_muon(mk_dong, N, N, &m);
        let (n_ngay, _) = lech(&ngay, &dau, 8);
        let (n_muon, _) = lech(&muon, &ngay, 8);
        println!("[nhom_anh] {ten}: nạp ngay đổi {n_ngay} điểm; khung cuối nạp muộn còn lệch bản nạp ngay {n_muon} điểm");
        assert!(n_ngay > 100, "{ten}: đối chứng — ảnh nạp ngay phải có tác dụng");
    }
    assert_eq!(so_loi_gpu(), 0);
}

/// Ứng dụng: hai tấm vải cạnh nhau với ảnh đỏ / xanh; `an` đổi giữa các khung; `doi_toc` đổi vật 0 thành tóc.
struct HaiVai {
    vat: Vec<VatVe>,
    an: [bool; 2],
    toc_o_0: bool,
    ids: Vec<IdAnh>,
    den: Vec<Den>,
}

impl UngDung for HaiVai {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, _dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        if self.vat.is_empty() {
            let (do_, xanh) = (bv.tai_anh(&anh_phang(4, [255, 0, 0, 255], true)), bv.tai_anh(&anh_phang(4, [0, 255, 0, 255], true)));
            self.ids = vec![do_, xanh];
            let (l0, l1) = (bv.tai_luoi(&doi(tam(0.05, true), Vec3::new(-0.06, 0.0, 0.0))), bv.tai_luoi(&doi(tam(0.05, true), Vec3::new(0.06, 0.0, 0.0))));
            self.vat = vec![VatVe { luoi: l0, ..Default::default() }, VatVe { luoi: l1, ..Default::default() }];
        }
        let v = |id| VatLieu::Vai(VlVai { mau: Some(id), mau_goc: [1.0; 3], bong_mo: 0.0, ..VlVai::default() });
        self.vat[0].vat_lieu = if self.toc_o_0 { VatLieu::Toc(VlToc { anh_alpha: Some(self.ids[0]), ..VlToc::default() }) } else { v(self.ids[0]) };
        self.vat[1].vat_lieu = v(self.ids[1]);
        self.vat[0].hien = !self.an[0];
        self.vat[1].hien = !self.an[1];
        Canh { vat: &self.vat, den: &self.den, nen: Nen::Phang([0.0; 3]), hop: hop(), ..Default::default() }
    }
    fn tieu_de(&self) -> String {
        "hai vải".into()
    }
}

#[test]
fn nhom_1_theo_vi_tri_khong_nham_khi_an_hien_va_doi_vat_lieu() {
    if !co_gpu() {
        return;
    }
    let m = may_cho(hop(), 128, 64);
    let mut nm = NgoaiMan::moi(gpu_chung().unwrap());
    nm.tu_don(false);
    let mut u = HaiVai { vat: vec![], an: [false, false], toc_o_0: false, ids: vec![], den: den() };
    let a = nm.ve(&mut u, 128, 64, &m, 0.0).unwrap();
    std::fs::write(std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../kiem/anh_moi/kiem_dot5/nhom_hai_vai.png"), xuong_anh::png::ghi_png(&a).unwrap()).unwrap();
    let (tr, ph) = (diem(&a, 55, 32), diem(&a, 72, 32));
    println!("[nhom_anh] trái {tr:?} phải {ph:?}");
    assert!(tr[0] > 100 && tr[1] < 50 && ph[1] > 100 && ph[0] < 50, "vải trái đỏ / phải xanh");
    // ẩn vật 0: vật 1 (xanh) dồn lên vị trí 0 của danh sách vẽ — vẫn phải xanh, không lấy nhóm đỏ
    u.an = [true, false];
    let b = nm.ve(&mut u, 128, 64, &m, 0.0).unwrap();
    let (tr, ph) = (diem(&b, 55, 32), diem(&b, 72, 32));
    println!("[nhom_anh] ẩn trái: trái {tr:?} phải {ph:?}");
    assert!(tr == [0, 0, 0] && ph[1] > 100 && ph[0] < 50, "sau khi ẩn vật 0, vật 1 đổi màu: {ph:?}");
    // hiện lại, rồi đổi vật 0 thành tóc (ống khác, bố cục nhóm 1 khác): không panic, vật 1 giữ màu
    u.an = [false, false];
    let c = nm.ve(&mut u, 128, 64, &m, 0.0).unwrap();
    assert_eq!(lech(&a, &c, 0).0, 0, "ẩn rồi hiện phải trả lại ảnh cũ");
    u.toc_o_0 = true;
    let d = nm.ve(&mut u, 128, 64, &m, 0.0).unwrap();
    let ph = diem(&d, 72, 32);
    assert!(ph[1] > 100 && ph[0] < 50, "vật 1 đổi màu sau khi vật 0 đổi ống: {ph:?}");
    u.toc_o_0 = false;
    let e = nm.ve(&mut u, 128, 64, &m, 0.0).unwrap();
    assert_eq!(lech(&a, &e, 0).0, 0, "đổi ống đi rồi về phải ra ảnh cũ");
    assert_eq!(so_loi_gpu(), 0);
}
