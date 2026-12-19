//! Ảnh nạp vào kho SAU khi nhóm gắn của vật liệu đã dựng với cùng id phải được dùng từ khung kế tiếp
//! (`ve_vl`: khoá nhóm gồm thế hệ kho ảnh). Cả 4 vật liệu có ảnh: da, vải, tóc thẻ, mắt. Không GPU → "BỎ QUA".
use xuong_ve::kieu::*;
use xuong_ve::ngoai_man::{gpu_chung, NgoaiMan};
use xuong_ve::thiet_bi::so_loi_gpu;

fn anh(px: [u8; 4], srgb: bool) -> AnhRgba8 {
    AnhRgba8 { rong: 4, cao: 4, dl: px.repeat(16), srgb }
}

/// Tấm vuông 0,2 m mặt +z có uv.
fn tam() -> LuoiVe {
    let p = [(-0.1, -0.1), (0.1, -0.1), (0.1, 0.1), (-0.1, 0.1)].map(|(x, y)| Vec3::new(x, y, 0.0));
    LuoiVe { vi_tri: p.to_vec(), phap: vec![Vec3::Z; 4], uv: Some(vec![Vec2::new(0.0, 1.0), Vec2::new(1.0, 1.0), Vec2::new(1.0, 0.0), Vec2::new(0.0, 0.0)]), tam: vec![[0, 1, 2], [0, 2, 3]], dong: false }
}

/// `nap_o` = khung nạp ảnh (0 = cùng khung tải lưới, trước khi nhóm dựng). Vật liệu tham chiếu id ảnh dự đoán
/// (id kế tiếp sau lưới) ngay từ khung 0.
struct NapMuon {
    vl: fn(Option<IdAnh>) -> VatLieu,
    anh: AnhRgba8,
    nap_o: usize,
    k: usize,
    vat: Vec<VatVe>,
    den: Vec<Den>,
}

impl UngDung for NapMuon {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, _dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        if self.vat.is_empty() {
            let id = bv.tai_luoi(&tam());
            self.vat.push(VatVe { luoi: id, vat_lieu: (self.vl)(Some(id + 1)), hien: true, ma_chon: 1 });
        }
        if self.k == self.nap_o {
            assert_eq!(bv.tai_anh(&self.anh), self.vat[0].luoi + 1, "id ảnh dự đoán sai");
        }
        self.k += 1;
        Canh { vat: &self.vat, den: &self.den, nen: Nen::Phang([0.0; 3]), hop: (Vec3::splat(-0.12), Vec3::splat(0.12)), ..Default::default() }
    }
    fn tieu_de(&self) -> String {
        "ảnh nạp muộn".into()
    }
}

#[test]
fn anh_nap_sau_khi_nhom_da_dung_van_duoc_dung() {
    let Ok(gpu) = gpu_chung().map_err(|e| println!("BỎ QUA: không có GPU ({e})")) else { return };
    let mut m = MayQuay::default();
    m.lenh(LenhCam::Truoc, (Vec3::splat(-0.12), Vec3::splat(0.12)));
    let do_ = [255, 0, 0, 255];
    let cac: [(&str, fn(Option<IdAnh>) -> VatLieu, AnhRgba8); 4] = [
        ("da", |i| VatLieu::Da(VlDa { mau: i, mau_goc: [1.0; 3], ban_kinh_tan_xa: 0.0, ..VlDa::default() }), anh(do_, true)),
        ("vải", |i| VatLieu::Vai(VlVai { mau: i, mau_goc: [1.0; 3], bong_mo: 0.0, ..VlVai::default() }), anh(do_, true)),
        ("tóc", |i| VatLieu::Toc(VlToc { anh_alpha: i, ..VlToc::default() }), anh([0, 0, 0, 0], false)),
        ("mắt", |i| VatLieu::Mat(VlMat { mong: i, ..VlMat::default() }), anh(do_, true)),
    ];
    for (ten, vl, a) in cac {
        let den = vec![Den { huong: -Vec3::Z, mau: [1.0; 3], cuong_do: 2.0, bong: false, diem: None, ..Den::default() }];
        let chay = |nap_o: usize, so_khung: usize| {
            let mut nm = NgoaiMan::moi(gpu);
            nm.tu_don(false);
            let mut u = NapMuon { vl, anh: a.clone(), nap_o, k: 0, vat: vec![], den: den.clone() };
            (0..so_khung).map(|_| nm.ve(&mut u, 64, 64, &m, 0.0).unwrap()).collect::<Vec<_>>()
        };
        let ngay = chay(0, 1).pop().unwrap();
        let muon = chay(2, 4);
        let lech = |x: &AnhRgba8, y: &AnhRgba8| xuong_anh::so::so_anh(x, y, 8).unwrap().so_diem_lech;
        let (doi, con) = (lech(&muon[0], &ngay), lech(&muon[3], &ngay));
        println!("[nap_muon] {ten}: chưa có ảnh lệch bản nạp ngay {doi} điểm; khung sau khi nạp muộn còn lệch {con}");
        assert!(doi > 100, "{ten}: đối chứng — ảnh phải có tác dụng");
        assert_eq!(con, 0, "{ten}: ảnh nạp sau khi nhóm đã dựng không được dùng");
        assert_eq!(lech(&muon[2], &ngay), 0, "{ten}: phải dùng ngay khung nạp");
    }
    assert_eq!(so_loi_gpu(), 0);
}
