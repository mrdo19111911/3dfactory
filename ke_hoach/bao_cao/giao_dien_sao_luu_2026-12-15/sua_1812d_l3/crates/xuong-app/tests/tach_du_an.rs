//! Phép Tách là MỘT BƯỚC SỬA CỦA DỰ ÁN (hợp đồng `ke_hoach/bao_cao/dot_1812d/GIAO_DIEN_TACH.md` T-4, T-7 a–f):
//! đặt / trùng / không hợp lệ / hoàn tác + làm lại / lưu rồi mở lại / tệp mặc định trùng byte / xuất theo dự án.
//! Dữ liệu giả (`NguonGhep::gia`: ống cánh tay 300 đỉnh). Không cần GPU.
use std::path::PathBuf;
use std::time::Duration;
use xuong_app::ghep::xuat::{xuat_byte_voi_chia, xuat_byte_voi};
use xuong_app::kieu::{DuAn, Lenh, NguongTach, TangId};
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::tach::tham_so_tach;
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::kieu::DangXuat;
use xuong_ve::gia::BoVeGia;
use xuong_ve::kieu::UngDung;

/// Ngưỡng nhỏ nhất của hai thanh: chắc chắn tách được ống tròn của dữ liệu giả.
const NHO: NguongTach = NguongTach { canh_mm: 1.0, goc_do: 2.0 };

struct Khung {
    ctx: egui::Context,
    bv: BoVeGia,
    gio: f64,
}

impl Khung {
    fn moi() -> Self {
        Khung { ctx: xuong_bang::chay_thu::ctx_moi(), bv: BoVeGia::default(), gio: 0.0 }
    }
    fn chay(&mut self, u: &mut UngDungXuong) {
        self.gio += 1.0 / 60.0;
        let vao = xuong_bang::chay_thu::dau_vao(1280.0, 800.0, Vec::new(), self.gio);
        self.ctx.run_pass(vao, |c| u.giao_dien(c)).drop_without_applying_deltas();
        let _ = u.khung(1.0 / 60.0, &mut self.bv);
    }
    /// Chờ thợ nền xong rồi chạy vài khung cho `dong_bo` + lập bảng.
    fn on_dinh(&mut self, u: &mut UngDungXuong) {
        assert!(u.cho_tinh_xong(Duration::from_secs(30)), "{:?}", u.nhat_ky.xem());
        for _ in 0..4 {
            self.chay(u);
        }
    }
}

fn mo() -> (UngDungXuong, Khung) {
    let mut u = UngDungXuong::moi_ghep(NguonGhep::gia(), None);
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    (u, k)
}

fn dat(moi: Option<NguongTach>, cu: Option<NguongTach>) -> Lenh {
    Lenh::DatTach { cu, moi }
}

#[test]
fn a_mac_dinh_khong_tach_va_tep_khong_co_khoa() {
    let (u, _) = mo();
    assert_eq!(u.du_an.tach, None);
    assert!(!u.canh.chia.bat);
    let json = xuong_app::tep::sang_json(&DuAn::default()).unwrap();
    assert!(!json.contains("tach"), "None thì không ghi khoá:\n{json}");
}

#[test]
fn b_dat_hoan_tac_lam_lai_dung_mot_buoc() {
    let (mut u, mut k) = mo();
    let buoc0 = u.lich_su.so_buoc_lui();
    let so_luoi0 = k.bv.luoi.len();
    u.xu_ly(&[dat(Some(NHO), None)]);
    assert_eq!(u.du_an.tach, Some(NHO));
    assert_eq!(u.lich_su.so_buoc_lui(), buoc0 + 1, "một lần bấm = một bước hoàn tác");
    k.on_dinh(&mut u);
    assert!(u.canh.chia.bat);
    let (a, b) = u.canh.chia.so_tam();
    assert!(b > a, "tách thật: {a} → {b}");
    assert!(k.bv.luoi.len() > so_luoi0, "có lưới con");
    let bo_truoc = k.bv.so_bo;
    assert_eq!(u.canh.chia.ts.goc_do, tham_so_tach(NHO).goc_do);
    // hoàn tác
    assert!(u.hoan_tac());
    assert_eq!(u.du_an.tach, None);
    k.on_dinh(&mut u);
    assert!(!u.canh.chia.bat && u.canh.chia.so_tam().1 == u.canh.chia.so_tam().0, "hết lưới con: {:?}", u.canh.chia.so_tam());
    assert!(k.bv.so_bo > bo_truoc, "lưới con phải được trả qua `bo` của bộ vẽ ({} → {})", bo_truoc, k.bv.so_bo);
    assert_eq!(k.bv.luoi.len(), so_luoi0, "còn đúng số lưới của cảnh không tách");
    // làm lại
    assert!(u.lam_lai());
    assert_eq!(u.du_an.tach, Some(NHO));
    k.on_dinh(&mut u);
    assert_eq!(u.canh.chia.so_tam(), (a, b), "làm lại → như cũ");
    // đổi sang ngưỡng khác rồi "Bỏ tách": hoàn tác từng bước
    let khac = NguongTach { canh_mm: 2.0, goc_do: 5.0 };
    u.xu_ly(&[dat(Some(khac), Some(NHO))]);
    u.xu_ly(&[dat(None, Some(khac))]);
    assert_eq!(u.du_an.tach, None);
    assert!(u.hoan_tac() && u.du_an.tach == Some(khac));
    assert!(u.hoan_tac() && u.du_an.tach == Some(NHO));
    assert!(k.bv.loi.is_empty(), "{:?}", k.bv.loi);
}

#[test]
fn c_trung_hoac_khong_hop_le_thi_khong_doi_gi() {
    let (mut u, _) = mo();
    u.xu_ly(&[dat(Some(NHO), None)]);
    let buoc = u.lich_su.so_buoc_lui();
    let truoc = u.du_an.clone();
    let xau = [
        NguongTach { canh_mm: f32::NAN, goc_do: 15.0 },
        NguongTach { canh_mm: 5.0, goc_do: f32::INFINITY },
        NguongTach { canh_mm: 0.5, goc_do: 15.0 },
        NguongTach { canh_mm: 5.0, goc_do: 90.0 },
        NguongTach { canh_mm: 51.0, goc_do: 15.0 },
    ];
    for n in xau {
        assert!(!n.hop_le());
        u.xu_ly(&[dat(Some(n), Some(NHO))]);
    }
    u.xu_ly(&[dat(Some(NHO), Some(NHO))]); // trùng
    assert_eq!((u.du_an.clone(), u.lich_su.so_buoc_lui()), (truoc, buoc));
    // không hợp lệ trên dự án CHƯA tách cũng không đổi
    let (mut u2, _) = mo();
    u2.xu_ly(&[dat(Some(xau[0]), None)]);
    assert_eq!((u2.du_an.tach, u2.lich_su.so_buoc_lui()), (None, 0));
}

#[test]
fn lenh_dat_tach_vao_lich_su_va_khong_lam_ban_tang() {
    assert!(xuong_app::lenh::sua_du_an(&dat(Some(NHO), None)));
    assert!(xuong_app::tang::tang_goc(&dat(Some(NHO), None)).is_empty());
    let mut d = DuAn::default();
    let dao = xuong_app::lenh::ap(&mut d, &dat(Some(NHO), None));
    assert_eq!(dao, dat(None, Some(NHO)), "lệnh đảo mang giá trị cũ thật");
    let _ = TangId::Da;
}

#[test]
fn d_luu_roi_mo_lai_va_tep_cu() {
    let mut d = DuAn { tach: Some(NguongTach { canh_mm: 5.0, goc_do: 15.0 }), ..DuAn::default() };
    let json = xuong_app::tep::sang_json(&d).unwrap();
    assert!(json.contains("\"tach\"") && json.contains("canh_mm") && json.contains("goc_do"), "{json}");
    assert_eq!(xuong_app::tep::tu_json(&json).unwrap().tach, d.tach);
    assert_eq!(xuong_app::tep::tu_json(&json).unwrap().phien_ban, 1);
    // qua tệp thật
    let p = std::env::temp_dir().join(format!("tach_du_an_{}.xuong.json", std::process::id()));
    xuong_app::tep::luu(&d, &p).unwrap();
    assert_eq!(xuong_app::tep::mo(&p).unwrap(), d);
    let _ = std::fs::remove_file(&p);
    // tệp cũ không khoá → None; không hợp lệ → None, vẫn mở được
    d.tach = None;
    let cu = xuong_app::tep::sang_json(&d).unwrap();
    assert_eq!(xuong_app::tep::tu_json(&cu).unwrap().tach, None);
    let hong = json.replace("15.0", "999.0");
    assert_ne!(hong, json);
    assert_eq!(xuong_app::tep::tu_json(&hong).unwrap().tach, None);
}

#[test]
fn d_mo_lai_van_dang_tach() {
    let (mut u, mut k) = mo();
    u.xu_ly(&[dat(Some(NHO), None)]);
    let p: PathBuf = std::env::temp_dir().join(format!("tach_du_an_mo_{}.xuong.json", std::process::id()));
    u.luu(&p).unwrap();
    let (mut u2, mut k2) = mo();
    assert_eq!(u2.du_an.tach, None);
    u2.mo(&p).unwrap();
    k2.on_dinh(&mut u2);
    assert_eq!(u2.du_an.tach, Some(NHO));
    assert!(u2.canh.chia.bat && u2.canh.chia.so_tam().1 > u2.canh.chia.so_tam().0);
    let _ = std::fs::remove_file(&p);
    k.on_dinh(&mut u);
}

/// Đếm tam giác trong GLB / VRM (tổng accessor indices / 3).
fn so_tam_glb(b: &[u8]) -> usize {
    let n = u32::from_le_bytes(b[12..16].try_into().unwrap()) as usize;
    let j: serde_json::Value = serde_json::from_slice(&b[20..20 + n]).unwrap();
    let prim = j["meshes"].as_array().unwrap().iter().flat_map(|m| m["primitives"].as_array().unwrap().clone());
    prim.map(|p| j["accessors"][p["indices"].as_u64().unwrap() as usize]["count"].as_u64().unwrap() as usize / 3).sum()
}

#[test]
fn e_xuat_theo_du_an() {
    let tm = std::env::temp_dir().join(format!("tach_du_an_xuat_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tm);
    let mut u = UngDungXuong::moi_ghep(NguonGhep::gia(), None);
    u.thu_muc_xuat = Some(tm.clone());
    assert!(u.cho_tinh_xong(Duration::from_secs(60)), "{:?}", u.nhat_ky.xem());
    // None: mốc byte cũ (xem chia_nho_xuat.rs) và không có chữ "chia nhỏ"
    let goc = std::fs::read(u.xuat_dang(DangXuat::Glb).unwrap()).unwrap();
    assert!(!u.thong_bao_xuat.as_deref().unwrap().contains("chia nhỏ:"));
    let tam_goc = so_tam_glb(&goc);
    // Some, KHÔNG chạy khung nào (cảnh chưa kịp đồng bộ): vẫn xuất theo dự án
    u.xu_ly(&[dat(Some(NHO), None)]);
    let tach = std::fs::read(u.xuat_dang(DangXuat::Glb).unwrap()).unwrap();
    let tb = u.thong_bao_xuat.clone().unwrap();
    let tk = xuat_byte_voi_chia("glb", u.nhan_vat_hien_tai().unwrap(), &[], None, 0, Some(&tham_so_tach(NHO))).unwrap().1.unwrap();
    assert!(tk.tam.1 > tk.tam.0 && tk.tam.0 == tam_goc, "{:?} gốc {tam_goc}", tk.tam);
    assert_eq!(so_tam_glb(&tach), tk.tam.1, "tệp đọc lại khớp thống kê");
    let (a, b) = (xuong_bang::chia_nho::so_cham(tk.tam.0), xuong_bang::chia_nho::so_cham(tk.tam.1));
    assert!(tb.contains(&format!("chia nhỏ: {a} → {b} tam giác")), "{tb}");
    // hoàn tác → None: byte trùng bản gốc
    assert!(u.hoan_tac());
    assert_eq!(std::fs::read(u.xuat_dang(DangXuat::Glb).unwrap()).unwrap(), xuat_byte_voi("glb", u.nhan_vat_hien_tai().unwrap(), &[], None, 0).unwrap().byte);
    let _ = std::fs::remove_dir_all(&tm);
}

#[test]
fn f_doi_dang_sau_khi_tach_van_tach() {
    let (mut u, mut k) = mo();
    u.xu_ly(&[dat(Some(NHO), None)]);
    k.on_dinh(&mut u);
    let (a0, b0) = u.canh.chia.so_tam();
    let tai0 = k.bv.so_tai_luoi;
    u.xu_ly(&[Lenh::DatThanh { tang: TangId::Than, ten: "phinh".into(), cu: None, moi: Some(1.0) }]);
    k.on_dinh(&mut u);
    for _ in 0..40 {
        k.chay(&mut u); // yên đủ khung để bảng lập lại theo hình mới
    }
    let (a, b) = u.canh.chia.so_tam();
    assert!(u.canh.chia.bat && b > a, "{a} → {b}");
    // "phinh" làm ống mập ra ở một đoạn: số đo cạnh đổi thật ⇒ bảng phải lập lại ⇒ số tam giác sau tách đổi.
    // Nếu bảng cũ bị giữ (không tách lại theo hình mới) thì (a, b) y hệt lúc đầu và test trượt.
    assert_eq!(a, a0, "tam giác gốc không đổi");
    assert_ne!(b, b0, "đổi dáng làm số đo đổi nhưng số tam giác sau tách vẫn {b0}: bảng không được lập lại");
    assert!(k.bv.so_tai_luoi > tai0, "lưới con phải được dựng lại theo bảng mới");
    assert!(k.bv.loi.is_empty(), "{:?}", k.bv.loi);
}
