//! Tách tam giác và cỡ người / cài đặt vải (đợt 1812d, sửa sót B). Ngưỡng cạnh tính bằng mm THẬT: tệp xuất phóng người
//! (`phong_deu`) TRƯỚC phép chia nên so trên kích thước thật; hiển thị và xem trước thấy đỉnh chưa phóng nên chia ngưỡng
//! cho `co_nguoi` (`tach::tham_so_tach_co`). Dấu nghỉ phải gồm `cai_dat` (hình áo / da đổi mà id lưới không đổi).
//! Dữ liệu giả (ống cánh tay + khung VRM như `chia_nho_xuat.rs`), không GPU.
use std::time::Duration;
use xuong_app::chia_nho_canh::CHIA_NHO_YEN_KHUNG;
use xuong_app::gia_ghep::MayNguoiCoDinh;
use xuong_app::kieu::{Lenh, LenhXem};
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::tach::{tham_so_tach, tham_so_tach_co};
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::kieu::{DangXuat, NguongTach};
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::UngDung;

fn nv_ong() -> xuong_kieu::kieu::NhanVat {
    let mut u = UngDungXuong::moi_ghep(NguonGhep::gia(), None);
    assert!(u.cho_tinh_xong(Duration::from_secs(60)), "{:?}", u.nhat_ky.xem());
    let mut nv = u.nhan_vat_hien_tai().unwrap().clone();
    nv.khung = xuong_vrm::gia::nhan_vat_a().khung;
    nv.hinh.clear();
    nv
}

struct May {
    u: UngDungXuong,
    ctx: egui::Context,
    bv: BoVeGia,
    gio: f64,
}

impl May {
    fn moi(ten: &str) -> May {
        let tm = std::env::temp_dir().join(format!("tach_co_nguoi_{}_{ten}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tm);
        let mut u = UngDungXuong::moi_ghep(NguonGhep::gia_voi(Box::new(MayNguoiCoDinh(nv_ong())), "giả: ống + khung VRM"), None);
        u.thu_muc_xuat = Some(tm);
        assert!(u.cho_tinh_xong(Duration::from_secs(60)), "{:?}", u.nhat_ky.xem());
        May { u, ctx: xuong_bang::chay_thu::ctx_moi(), bv: BoVeGia::default(), gio: 0.0 }
    }
    fn khung(&mut self, n: u32) {
        for _ in 0..n {
            self.gio += 1.0 / 60.0;
            let vao = xuong_bang::chay_thu::dau_vao(1280.0, 800.0, Vec::new(), self.gio);
            self.ctx.run_pass(vao, |c| self.u.giao_dien(c)).drop_without_applying_deltas();
            let _ = self.u.khung(1.0 / 60.0, &mut self.bv);
        }
    }
    fn lenh(&mut self, l: Lenh) {
        self.u.xu_ly(&[l]);
        assert!(self.u.cho_tinh_xong(Duration::from_secs(60)), "{:?}", self.u.nhat_ky.xem());
        self.khung(CHIA_NHO_YEN_KHUNG + 4);
    }
    fn co_nguoi(&mut self, moi: f32) {
        self.lenh(Lenh::DatCoNguoi { cu: self.u.du_an.co_nguoi, moi });
    }
    fn tach(&mut self, n: Option<NguongTach>) {
        self.lenh(Lenh::DatTach { cu: self.u.du_an.tach, moi: n });
    }
    fn xem_truoc(&mut self, n: NguongTach) -> usize {
        self.lenh(Lenh::Xem(LenhXem::TachNhap(Some(n))));
        let k = self.u.xem.goc_nhin.tach.so_vuot.expect("đang xem trước");
        self.lenh(Lenh::Xem(LenhXem::TachNhap(None)));
        k
    }
}

fn ng(canh_mm: f32, goc_do: f32) -> NguongTach {
    NguongTach { canh_mm, goc_do }
}

/// "chia nhỏ: A → B tam giác" của thông báo xuất → B.
fn tam_xuat(m: &mut May) -> usize {
    m.u.xuat_dang(DangXuat::Glb).unwrap_or_else(|e| panic!("{e:?}"));
    let tb = m.u.thong_bao_xuat.clone().unwrap();
    let t = tb.split("chia nhỏ: ").nth(1).unwrap_or_else(|| panic!("thiếu 'chia nhỏ': {tb}"));
    t.split_once(" → ").unwrap().1.split(' ').next().unwrap().replace('.', "").parse().unwrap()
}

#[test]
fn tham_so_theo_co_nguoi() {
    let n = ng(5.0, 15.0);
    assert_eq!(tham_so_tach(n), tham_so_tach_co(n, 1.0));
    assert_eq!(tham_so_tach_co(n, 1.25).canh_nho_nhat, tham_so_tach(n).canh_nho_nhat / 1.25);
    assert_eq!(tham_so_tach_co(n, 0.0), tham_so_tach(n), "cỡ vô nghĩa → 1");
    assert_eq!(tham_so_tach_co(n, f32::NAN), tham_so_tach(n));
}

/// Cùng ngưỡng, cùng cỡ người: số tam giác sau tách ở HIỂN THỊ (`canh.chia`) == trong TỆP XUẤT.
#[test]
fn hien_thi_khop_tep_xuat_theo_co_nguoi() {
    let n = ng(2.0, 5.0);
    let mut cac = Vec::new();
    for co in [1.0f32, 1.25] {
        let mut m = May::moi(&format!("hien{co}"));
        m.co_nguoi(co);
        m.tach(Some(n));
        let (goc, hien) = m.u.canh.chia.so_tam();
        assert!(hien > goc, "co {co}: phải tách được ({goc} → {hien})");
        assert_eq!(hien, tam_xuat(&mut m), "co {co}: hiển thị == tệp xuất");
        cac.push(hien);
    }
    println!("tam giác sau tách: cỡ 1.0 → {}, cỡ 1.25 → {}", cac[0], cac[1]);
    assert!(cac[1] >= cac[0], "người to hơn (cạnh thật dài hơn) không thể ít tam giác hơn");
}

/// Xem trước: ngưỡng X mm ở cỡ c == ngưỡng X / c mm ở cỡ 1.
#[test]
fn xem_truoc_theo_co_nguoi() {
    let mut m = May::moi("xem");
    let a = m.xem_truoc(ng(4.0, 2.0));
    m.co_nguoi(1.25);
    let b = m.xem_truoc(ng(5.0, 2.0));
    assert_eq!(a, b, "5 mm ở cỡ 1.25 == 4 mm ở cỡ 1");
    let c = m.xem_truoc(ng(4.0, 2.0));
    assert!(c <= a || a == 0, "cỡ 1.25 đo cạnh thật to hơn, 4 mm không thể bị vượt ít hơn: {a} vs {c}");
}

/// Đổi cài đặt vải lập lại bảng đúng một lần rồi yên. (Giả không phân biệt "tải lại vì hình Vai mới" với "lập lại vì dấu
/// nghỉ đổi": phần băm từng trường được kiểm ở test đơn vị `chia_nho_dau::tests::i_dau_nghi`.)
#[test]
fn cai_dat_vai_lap_lai_mot_lan() {
    let mut m = May::moi("lap");
    m.tach(Some(ng(5.0, 15.0)));
    m.khung(CHIA_NHO_YEN_KHUNG * 3);
    let t0 = m.bv.so_tai_luoi;
    m.khung(CHIA_NHO_YEN_KHUNG * 3);
    assert_eq!(m.bv.so_tai_luoi, t0, "khung yên: không lập lại");
    m.lenh(Lenh::BatMoPhongVai(!m.u.du_an.cai_dat.mo_phong_vai));
    m.khung(CHIA_NHO_YEN_KHUNG * 3);
    let t1 = m.bv.so_tai_luoi;
    assert!(t1 > t0, "đổi mô phỏng vải → bảng lập lại");
    m.khung(CHIA_NHO_YEN_KHUNG * 3);
    assert_eq!(m.bv.so_tai_luoi, t1, "chỉ một lần");
}
