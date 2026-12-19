//! Xuất GLB/VRM mang đúng màu + ảnh vải gốc của từng mảnh áo (`ghep::xuat_ao`). Dữ liệu giả như `xuat_toc.rs`.
//! `#[ignore]`: hai bộ áo thật trên Antonia, ghi tệp ra `XUAT_RA`, in số MB và thời gian.
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};
use xuong_app::ghep::mau_ao::MauAo;
use xuong_app::gia_ghep::MayNguoiCoDinh;
use xuong_app::kieu::{Lenh, LuoiVe, TangId};
use xuong_app::kieu_ghep::NguonGhep;
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::kieu::DangXuat;
use xuong_kieu::kieu::{Anh, AnhRgba8, Da, MoTaVatLieu, Vec2, Vec3};
use xuong_vai::kieu::{BoDo, Manh};

const HAN: Duration = Duration::from_secs(300);
/// Màu áo của tệp khi không có màu vải (như trước).
const MAU_CU: [f32; 4] = [0.25, 0.35, 0.60, 1.0];

fn png(p: [u8; 4]) -> Vec<u8> {
    xuong_anh::png::ghi_png(&AnhRgba8 { rong: 2, cao: 2, dl: p.repeat(4), srgb: true }).unwrap()
}

/// 3 mảnh, mỗi mảnh một tam giác: đỏ trơn (chỗ pháp tuyến trỏ nhầm ảnh 2); ảnh màu + pháp tuyến thật; cùng ảnh màu, chỗ
/// pháp tuyến trỏ nhầm chính ảnh màu.
fn bo_gia() -> BoDo {
    let manh = |x: f32, v: u32| Manh {
        dinh: [Vec3::ZERO, Vec3::X, Vec3::Y].map(|p| p * 0.1 + Vec3::new(x, 1.0, 0.2)).to_vec(),
        tam: vec![[0, 1, 2]],
        uv: vec![Vec2::new(x, 0.5); 3],
        vat_lieu: Some(v),
        ..Default::default()
    };
    let vl = |ten: &str, mau: [f32; 3], anh_mau, anh_phap| MoTaVatLieu { ten: ten.into(), mau_goc: [mau[0], mau[1], mau[2], 1.0], anh_mau, anh_phap, ..Default::default() };
    let anh = [[200, 40, 30, 255], [128, 128, 250, 255], [10, 10, 10, 255]].map(|p| Anh::Ma { byte: png(p), mime: "image/png".into() });
    BoDo {
        manh: vec![manh(0.0, 0), manh(0.2, 1), manh(0.4, 2)],
        vat_lieu: vec![vl("do_tron", [0.8, 0.1, 0.1], None, Some(2)), vl("vay", [1.0; 3], Some(0), Some(1)), vl("ao", [0.5; 3], Some(0), Some(0))],
        anh: anh.to_vec().into(),
        ..Default::default()
    }
}

fn gop<'a>(manh: impl Iterator<Item = &'a Manh>) -> LuoiVe {
    let mut l = LuoiVe { uv: Some(Vec::new()), ..Default::default() };
    for m in manh {
        let dau = l.vi_tri.len() as u32;
        l.tam.extend(m.tam.iter().map(|t| t.map(|i| i + dau)));
        l.vi_tri.extend_from_slice(&m.dinh);
        l.uv.as_mut().unwrap().extend_from_slice(&m.uv);
    }
    l.phap = vec![Vec3::Z; l.vi_tri.len()];
    l
}

/// App giả mặc đồ lót xanh + bộ giả.
fn app(ten: &str) -> UngDungXuong {
    let mut u = UngDungXuong::moi_ghep(NguonGhep::gia_voi(Box::new(MayNguoiCoDinh(xuong_vrm::gia::nhan_vat_a())), "giả"), None);
    let tm = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("xuat_mau_ao_{ten}"));
    let _ = std::fs::remove_dir_all(&tm); // chỗ cố định trong target: lần sau ghi đè lần trước, không để rác ở TEMP
    u.thu_muc_xuat = Some(tm);
    assert!(u.cho_tinh_xong(HAN), "{:?}", u.nhat_ky.xem());
    let (bo, nv) = (Arc::new(bo_gia()), Arc::new(u.nhan_vat_hien_tai().unwrap().clone()));
    let k = u.kho.entry(TangId::Vai).or_default();
    k.luoi = vec![gop(bo.manh[..1].iter()), gop(bo.manh.iter())];
    let da = |n: usize| Some(Da { con_tro: (0..=n as u32).collect(), xuong: vec![0; n], trong_so: vec![1.0; n] });
    k.du_lieu.da_luoi = Some(Arc::new(k.luoi.iter().map(|l| da(l.vi_tri.len())).collect()));
    k.du_lieu.mau_ao = vec![None, Some(Arc::new(MauAo::tu_bo(&bo)))];
    k.du_lieu.ao_bo = Some((Arc::new(vec![None, Some(bo)]), Arc::default(), nv));
    k.du_lieu.do_lot = Some([0.1, 0.2, 0.7]);
    u
}

/// (vật liệu, số tam giác) của các nhóm áo trong tệp: mọi nhóm sau nhóm thân; và các ảnh của tệp.
fn doc(p: &Path, u: &UngDungXuong) -> (Vec<(MoTaVatLieu, u32)>, Vec<Anh>) {
    let d = xuong_glb::kieu::doc_tep(p).unwrap();
    let than = u.nhan_vat_hien_tai().unwrap().nhom_hieu_luc().len();
    (d.nhan_vat.nhom[than..].iter().map(|g| (d.vat_lieu[g.vat_lieu as usize].clone(), g.tam.end - g.tam.start)).collect(), d.anh)
}

#[test]
fn moi_manh_dung_mau_va_anh_goc_ghi_mot_lan() {
    let mut u = app("mau");
    for dang in [DangXuat::Glb, DangXuat::Vrm] {
        let p = u.xuat_dang(dang).unwrap();
        let (vl, anh) = doc(&p, &u);
        let mau: Vec<_> = vl.iter().map(|(v, n)| (v.mau_goc, *n)).collect();
        assert_eq!(mau, [([0.1, 0.2, 0.7, 1.0], 1), ([0.8, 0.1, 0.1, 1.0], 1), ([1.0; 4], 1), ([0.5, 0.5, 0.5, 1.0], 1)], "đồ lót, rồi 3 mảnh");
        assert!(vl.iter().all(|(v, _)| v.hai_mat && v.kim_loai == 0.0), "vải hai mặt, không kim loại như trong app");
        let goc = |i: Option<u32>| i.map(|i| anh[i as usize].clone());
        let bo = bo_gia().anh;
        assert_eq!(anh.len(), 2, "ảnh màu dùng hai mảnh ghi một lần, ảnh không dùng (pháp tuyến giả) không ghi");
        assert_eq!(vl.iter().map(|v| goc(v.0.anh_mau)).collect::<Vec<_>>(), [None, None, Some(bo[0].clone()), Some(bo[0].clone())], "đúng byte PNG gốc");
        assert_eq!(vl.iter().map(|v| goc(v.0.anh_phap)).collect::<Vec<_>>(), [None, None, Some(bo[1].clone()), None]);
        let loi: Vec<_> = xuong_kiem_vrm::chay::kiem_byte(&std::fs::read(&p).unwrap()).into_iter().filter(|l| l.muc == xuong_kiem_vrm::kieu::Muc::Loi).collect();
        assert!(dang == DangXuat::Glb || loi.is_empty(), "{loi:?}");
    }
}

#[test]
fn mau_khong_khop_luoi_thi_mau_cu_va_luu_y() {
    let mut u = app("lech");
    u.kho.get_mut(&TangId::Vai).unwrap().luoi[1].tam.pop();
    u.xuat_nen.bat = true;
    u.bam_xuat(DangXuat::Glb);
    assert!(u.cho_xuat_nen_xong(HAN));
    let tb = u.thong_bao_xuat.clone().unwrap_or_default();
    assert!(tb.starts_with("đã xuất") && tb.contains("Lưu ý") && tb.contains("màu vải"), "{tb}");
    let (vl, anh) = doc(&u.xuat_dang(DangXuat::Glb).unwrap(), &u);
    assert_eq!(vl.iter().map(|(v, n)| (v.mau_goc, *n)).collect::<Vec<_>>(), [([0.1, 0.2, 0.7, 1.0], 1), (MAU_CU, 2)]);
    assert!(anh.is_empty());
}

/// Ghi `XUAT_RA/{do_chien,bo_cong_so}.{glb,vrm}` bằng đúng đường nút xuất; in MB + thời gian (trung vị 7 lượt, sau 1 lượt mồi).
#[test]
#[ignore = "cần Antonia + quan_ao thật"]
fn hai_bo_that() {
    let ra = PathBuf::from(std::env::var("XUAT_RA").expect("XUAT_RA"));
    std::fs::create_dir_all(&ra).unwrap();
    let nguon = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&xuong_app::ghep::goc_du_an())).expect("nạp Antonia");
    let mut u = UngDungXuong::moi_ghep(nguon, None);
    assert!(u.cho_tinh_xong(HAN), "{:?}", u.nhat_ky.xem());
    let t = Instant::now();
    while !xuong_app::ghep::mat_nguon::co_mat_moi() && t.elapsed() < HAN {
        std::thread::sleep(Duration::from_millis(50)); // luồng nền tính 52 hình mặt chiếm CPU: chờ xong rồi mới đo
    }
    for id in ["do_chien", "bo_cong_so"] {
        u.xu_ly(&[Lenh::MacDo { id: id.into(), mac: true }]);
        assert!(u.cho_tinh_xong(HAN), "{:?}", u.nhat_ky.xem());
        for duoi in ["glb", "vrm"] {
            let tep = ra.join(format!("{id}.{duoi}"));
            let mut ms: Vec<f64> = (0..8).map(|_| { let t = Instant::now(); u.xuat_tep(&tep).unwrap_or_else(|e| panic!("{e:?}")); t.elapsed().as_secs_f64() * 1e3 }).collect();
            ms.remove(0);
            ms.sort_by(f64::total_cmp);
            println!("{id}.{duoi}: {:.2} MB, {:.0} ms ({:.0}–{:.0})", std::fs::metadata(&tep).unwrap().len() as f64 / 1e6, ms[3], ms[0], ms[6]);
        }
        // nút xuất chạy nền: phần còn lại trên luồng giao diện (gộp lưới, chuẩn bị ảnh) là lúc app đứng hình
        let tm = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("xuat_mau_ao_hai_bo");
        let _ = std::fs::remove_dir_all(&tm);
        (u.xuat_nen.bat, u.thu_muc_xuat) = (true, Some(tm));
        let mut ms: Vec<f64> = (0..5).map(|_| { let t = Instant::now(); u.bam_xuat(DangXuat::Glb); let ms = t.elapsed().as_secs_f64() * 1e3; assert!(u.cho_xuat_nen_xong(HAN)); ms }).collect();
        ms.sort_by(f64::total_cmp);
        println!("{id}: bấm nút xuất đứng hình {:.0} ms ({:.0}–{:.0})", ms[2], ms[0], ms[4]);
        u.xu_ly(&[Lenh::MacDo { id: id.into(), mac: false }]);
    }
}
