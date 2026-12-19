//! Hỏi rồi mới thay nhân vật (`ke_hoach/bao_cao/dot_1812d/GIAO_DIEN_THAY_NHAN_VAT.md` T-7): công cụ GIẢ (python) chép
//! tệp vào sang tệp ra nhưng BỎ xương / bảng gắn da / nút gạt / chuyển động (như hullyeah), nhân vật nguồn = nhân vật A
//! giả có xương. Kiểm: không tự thay; Giữ; Thay + sinh lại xương (xương, tóc, đi bộ, Thông tin; Hoàn tác giữ thanh);
//! Thay không sinh ⇒ lưới tĩnh + nút Sinh lại xương; lần chạy hai thất bại ⇒ tệp ra cũ còn; Thông tin khác 0.
use std::path::{Path, PathBuf};
use std::time::Duration;
use xuong_app::cong_cu::CongCu;
use xuong_app::gia_ghep::MayNguoiCoDinh;
use xuong_app::kieu::{Lenh, LenhXem};
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::thay_nhan_vat::{HOAN_TAC_TRA_LAI, KHONG_XUONG, MAT_THANH};
use xuong_app::ung_dung::UngDungXuong;

const HAN: Duration = Duration::from_secs(180);
const KHOA: &str = "thu/thu/x";

/// Bỏ skins / JOINTS / WEIGHTS / targets / animations khỏi GLB; có tệp `hong` cạnh script ⇒ ghi dở rồi thoát mã 3.
const BO_XUONG: &str = r#"import json, os, struct, sys
vao, ra = sys.argv[1], sys.argv[2]
if os.path.exists(os.path.join(os.path.dirname(os.path.abspath(__file__)), "hong")):
    open(ra, "wb").write(b"do dang"); sys.stderr.write("hong co y"); sys.exit(3)
d = open(vao, "rb").read()
n = struct.unpack_from("<I", d, 12)[0]
j = json.loads(d[20:20 + n]); rest = d[20 + n:]
j.pop("skins", None); j.pop("animations", None)
for nd in j.get("nodes", []):
    nd.pop("skin", None); nd.pop("weights", None)
for m in j.get("meshes", []):
    m.pop("weights", None); (m.get("extras") or {}).pop("targetNames", None)
    for p in m["primitives"]:
        p.pop("targets", None)
        for k in [k for k in p["attributes"] if k.startswith(("JOINTS_", "WEIGHTS_"))]:
            del p["attributes"][k]
s = json.dumps(j, separators=(",", ":")).encode(); s += b" " * ((4 - len(s) % 4) % 4)
open(ra, "wb").write(struct.pack("<III", 0x46546C67, 2, 20 + len(s) + len(rest)) + struct.pack("<II", len(s), 0x4E4F534A) + s + rest)
"#;

struct Nhap(PathBuf);
impl Drop for Nhap {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Thư mục tạm: script + plugin `thu` lệnh `bo` (vào glb, ra lưới glb).
fn nhap(ten: &str) -> Nhap {
    let d = std::env::temp_dir().join(format!("xuong thay nv {}_{ten}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(d.join("plugins/thu")).unwrap();
    std::fs::write(d.join("bo_xuong.py"), BO_XUONG).unwrap();
    let ma = format!(r#"import runpy; runpy.run_path(r"{}", run_name="__main__")"#, d.join("bo_xuong.py").display());
    let toml = format!(
        "ten = \"thu\"\nchuong_trinh = \"python\"\nqua_gio_giay = 120\n[moi_truong]\nPYTHONIOENCODING = \"utf-8\"\n[[lenh]]\nten = \"bo\"\nmo_ta = \"bỏ xương\"\ndoi_so = [\"-c\", '{ma}', \"${{vao.nguoi}}\", \"${{ra.luoi}}\"]\nvao = [{{ ten = \"nguoi\", loai = \"glb\" }}]\nra = [{{ ten = \"luoi\", loai = \"glb\" }}]\n"
    );
    std::fs::write(d.join("plugins/thu/plugin.toml"), toml).unwrap();
    Nhap(d)
}

/// App nhân vật A giả (có xương + da), thanh `KHOA` = 0,7 (một bước hoàn tác).
fn app(d: &Path) -> UngDungXuong {
    let n = NguonGhep::gia_voi(Box::new(MayNguoiCoDinh(xuong_vrm::gia::nhan_vat_a())), "giả: nhân vật A");
    let mut u = UngDungXuong::moi_ghep(n, None);
    u.cong_cu = CongCu::mo_tai(&d.join("plugins"), d.join("ra"));
    assert!(u.cho_tinh_xong(HAN), "{:?}", u.nhat_ky.xem());
    u.xu_ly(&[Lenh::DatThamSo { khoa: KHOA.into(), cu: None, moi: Some(0.7) }]);
    u.cho_cong_cu_xong(HAN);
    u
}

/// Chạy `thu.bo` tới khi xong; trả thẻ kết quả (None = không có thẻ).
fn chay(u: &mut UngDungXuong) -> Option<xuong_bang::kieu::TheThayXem> {
    u.xu_ly_xem(&LenhXem::ChayCongCu { dung: "thu.bo".into(), tham_so: vec![] });
    assert!(u.cho_cong_cu_xong(HAN));
    u.xem.cong_cu.ket_qua.as_ref().and_then(|k| k.the.clone())
}

fn thay(u: &mut UngDungXuong, sinh_xuong: bool) {
    u.xu_ly_xem(&LenhXem::ThayNhanVat { sinh_xuong });
    assert!(u.cho_thay_xong(HAN));
    assert!(u.cho_tinh_xong(HAN), "{:?}", u.nhat_ky.xem());
    u.dong_bo_xem();
}

fn thanh(u: &UngDungXuong) -> Option<f32> {
    u.du_an.tham_so.get(KHOA).copied()
}

/// (1) không tự thay; (2) Giữ; Thông tin của nhân vật cũ còn nguyên.
#[test]
fn ket_qua_cho_quyet_va_giu() {
    let d = nhap("giu");
    let mut u = app(&d.0);
    let (g0, tep0) = (u.do_thi.the_he(), u.xem.thong_tin.tep.clone());
    let t = chay(&mut u).expect("có thẻ chờ quyết");
    assert!(t.so_lieu.starts_with("thu_bo_luoi.glb: ") && t.so_lieu.ends_with(", 0 xương"), "{t:?}");
    for c in [MAT_THANH, KHONG_XUONG, HOAN_TAC_TRA_LAI] {
        assert!(t.chu_thich.iter().any(|x| x == c), "thiếu {c:?}: {t:?}");
    }
    assert!(t.chu_thich.iter().any(|x| x.starts_with("Kết quả không còn: nút biểu cảm")), "{t:?}");
    assert_eq!(t.sinh_xuong, Some(true), "ô Sinh lại xương bật sẵn");
    assert_eq!((u.do_thi.the_he(), thanh(&u), u.lich_su.so_buoc_lui()), (g0, Some(0.7), 1), "không tự thay");
    u.xu_ly_xem(&LenhXem::GiuNhanVat);
    u.dong_bo_xem();
    assert!(u.xem.cong_cu.ket_qua.as_ref().is_some_and(|k| k.the.is_none()));
    assert!(u.xem.thong_tin.trang_thai.contains("Đã giữ nhân vật"), "{}", u.xem.thong_tin.trang_thai);
    assert_eq!((u.xem.thong_tin.tep.clone(), thanh(&u)), (tep0, Some(0.7)));
    assert!(d.0.join("ra/thu_bo_luoi.glb").is_file() && !d.0.join("ra/thu_bo_luoi_tam.glb").exists(), "tệp ra tên cuối, không còn tệp tạm");
}

/// (3) Thay + sinh lại xương ⇒ có xương, tóc đội được, đi bộ không lỗi, Thông tin đúng; Hoàn tác ⇒ thanh đúng giá trị.
#[test]
fn thay_co_sinh_xuong_roi_hoan_tac() {
    let d = nhap("sinh");
    let mut u = app(&d.0);
    let n0 = u.nhat_ky.so_loi();
    chay(&mut u).expect("thẻ");
    thay(&mut u, true);
    assert_eq!(u.nhat_ky.so_loi(), n0, "{:?}", u.nhat_ky.xem());
    let tt = &u.xem.thong_tin;
    assert!(tt.so_xuong > 0 && tt.so_dinh > 0 && tt.so_tam > 0, "{tt:?}");
    assert!(tt.tep.contains("thu_bo_luoi.glb") && thanh(&u).is_none(), "{}", tt.tep);
    let nv = u.nhan_vat_hien_tai().expect("nhân vật").clone();
    assert!(xuong_app::ghep::toc_that::hop_dau(&nv).is_ok(), "đầu nhận tóc được");
    let kieu: Vec<String> = u.xem.chon_toc.kieu.iter().map(|k| k.id.clone()).collect();
    let doi_duoc = kieu.iter().take(4).any(|id| {
        let n = u.nhat_ky.so_loi();
        u.xu_ly(&[Lenh::ChonToc { cu: u.du_an.toc.clone(), moi: Some(id.clone()) }]);
        u.cho_tinh_xong(HAN) && u.nhat_ky.so_loi() == n
    });
    assert!(doi_duoc, "không đội được kiểu tóc nào trong {kieu:?}: {:?}", u.nhat_ky.xem());
    if let Some(c) = u.xem.chuyen_dong.clip.first().map(|c| c.ten.clone()) {
        let n = u.nhat_ky.so_loi();
        u.xu_ly(&[Lenh::ChonClip { cu: None, moi: Some(c.clone()) }, Lenh::DatGiay(0.5)]);
        assert!(u.cho_tinh_xong(HAN) && u.nhat_ky.so_loi() == n, "clip {c}: {:?}", u.nhat_ky.xem());
    }
    while u.lich_su.so_buoc_lui() > 0 {
        assert!(u.hoan_tac());
    }
    assert!(u.hoan_tac(), "lịch sử về đầu ⇒ trả nhân vật cũ");
    assert!(u.cho_tinh_xong(HAN), "{:?}", u.nhat_ky.xem());
    u.dong_bo_xem();
    assert_eq!((thanh(&u), u.lich_su.so_buoc_lui()), (Some(0.7), 1), "thanh + lịch sử cũ về đúng");
    assert!(!u.xem.thong_tin.tep.contains("thu_bo_luoi"), "{}", u.xem.thong_tin.tep);
}

/// (4) Thay không sinh ⇒ lưới tĩnh (chú thích + nút Sinh lại xương, tóc báo không có xương); bấm Sinh lại xương ⇒ có xương.
/// (6) Thông tin khác 0 với lưới không xương.
#[test]
fn thay_khong_sinh_roi_sinh_lai_xuong() {
    let d = nhap("tinh");
    let mut u = app(&d.0);
    chay(&mut u).expect("thẻ");
    thay(&mut u, false);
    let tt = u.xem.thong_tin.clone();
    assert!(tt.so_dinh > 0 && tt.so_tam > 0 && tt.so_xuong == 0, "{tt:?}");
    assert_eq!(tt.so_buoc_lui, 1, "nút Hoàn tác sáng");
    let lt = u.xem.tao_than.luoi_tinh.expect("bảng Dáng người: lưới tĩnh");
    assert_eq!((lt.co_nhan_vat_cu, lt.sinh_xuong), (true, Some(true)));
    if let Some(id) = u.xem.chon_toc.kieu.first().map(|k| k.id.clone()) {
        u.xu_ly(&[Lenh::ChonToc { cu: None, moi: Some(id) }]);
        u.cho_tinh_xong(HAN);
        let loi = format!("{:?}", u.nhat_ky.xem());
        assert!(loi.contains("không có xương"), "{loi}");
    }
    u.xu_ly_xem(&LenhXem::SinhLaiXuong);
    assert!(u.cho_thay_xong(HAN) && u.cho_tinh_xong(HAN));
    u.dong_bo_xem();
    assert!(u.xem.thong_tin.so_xuong > 0, "{:?}", u.xem.thong_tin);
    assert_eq!(u.xem.thong_tin.so_buoc_lui, 1, "ngăn nhân vật cũ vẫn còn");
    u.xu_ly_xem(&LenhXem::QuayLaiNhanVatCu);
    assert!(u.cho_tinh_xong(HAN));
    assert_eq!(thanh(&u), Some(0.7));
}

/// (5) Lần chạy hai thất bại ⇒ tệp ra cũ còn nguyên, tệp tạm dở bị dọn, không có thẻ.
#[test]
fn that_bai_lan_hai_giu_tep_ra_cu() {
    let d = nhap("hong");
    let mut u = app(&d.0);
    chay(&mut u).expect("thẻ");
    let ra = d.0.join("ra/thu_bo_luoi.glb");
    let cu = std::fs::read(&ra).expect("tệp ra lần một");
    std::fs::write(d.0.join("hong"), "").unwrap();
    assert!(chay(&mut u).is_none(), "thất bại ⇒ không có thẻ");
    assert!(u.xem.cong_cu.ket_qua.as_ref().is_some_and(|k| k.loi.as_deref().is_some_and(|t| t.contains("hong co y"))));
    assert_eq!(std::fs::read(&ra).ok(), Some(cu), "tệp ra cũ còn nguyên");
    assert!(!d.0.join("ra/thu_bo_luoi_tam.glb").exists(), "tệp tạm dở đã dọn");
}
