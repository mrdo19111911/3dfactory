//! Hai bộ đồ may sẵn thật trên Antonia thật (`#[ignore]`): kéo thanh thì áo, giày và thân đổi cùng khung; mặc, cởi, đổi
//! bộ trả lại đủ da + móng; GLB/VRM có đế chạm y = 0, không còn da/móng ẩn, không lỗi VRM. Tệp xuất ở `CARGO_TARGET_TMPDIR/do_may`.
mod do_may_chung;
use do_may_chung::*;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use xuong_app::ghep::mat_mi::PhanMat;
use xuong_app::kieu::{DoLot, Lenh, TangId};
use xuong_app::ung_dung::UngDungXuong;
use xuong_ve::kieu::UngDung;

const BO: [&str; 2] = ["bo_cong_so", "do_chien"];

fn app() -> (UngDungXuong, Arc<PhanMat>) {
    let goc = xuong_app::ghep::goc_du_an();
    let n = xuong_app::ghep::nguon_tu_tep(&xuong_nguon::doc_ncm::tep_mac_dinh(&goc)).expect("nạp Antonia");
    let p = n.phan_mat.clone().expect("phải chia được bộ phận");
    let mut u = UngDungXuong::moi_ghep(n, None);
    xong(&mut u);
    (u, p)
}

fn xong(u: &mut UngDungXuong) {
    assert!(u.cho_tinh_xong(Duration::from_secs(600)), "{:?}", u.nhat_ky.xem());
}

/// Thanh gộp "Chân dài" của bảng.
fn chan_dai(u: &mut UngDungXuong, x: f32) {
    u.xu_ly(&["MR dai dui L", "MR dai dui R", "MR dai cang chan L", "MR dai cang chan R"].map(|t| Lenh::DatThanh { tang: TangId::Than, ten: t.into(), cu: None, moi: Some(x) }));
}

/// Mặc/cởi rồi chạy khung tới khi áo lên cảnh (ảnh vải nhả dần). Ở MỌI khung: da và móng trên cảnh phải khớp áo trên cảnh.
fn mac(u: &mut UngDungXuong, p: &PhanMat, bv: &mut GhiLai, doi: &[(&str, bool)]) {
    let cu = [0, 5].map(|i| if bv.luoi.is_empty() { Vec::new() } else { bv.vat(&u.canh, i).1.clone() });
    u.xu_ly(&doi.iter().map(|&(id, mac)| Lenh::MacDo { id: id.into(), mac }).collect::<Vec<_>>());
    for _ in 0..4000 {
        drop(u.khung(1.0 / 60.0, bv));
        let moi = p.tam_con(u.kho[&TangId::Vai].du_lieu.che_da.as_ref().map(|c| &c.da_an[..])).map(|t| t.1);
        let nay = [0, 5].map(|i| bv.vat(&u.canh, i).1.clone());
        assert!(nay == cu || nay == moi || cu[0].is_empty(), "da và móng phải đổi cùng một khung, đúng theo một bộ");
        if !u.dang_tinh() && !u.canh.cho_anh() && nay == moi && u.kho[&TangId::Vai].luoi.is_empty() == (u.canh.canh().vat.len() == 9) {
            return;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    panic!("áo không lên cảnh: {:?}", u.nhat_ky.xem());
}

#[test]
#[ignore = "cần Antonia thật"]
fn mac_coi_doi_bo_tra_du_da_va_mong() {
    let ((mut u, p), mut bv) = (app(), GhiLai::default());
    u.xu_ly(&[Lenh::DatDoLot(DoLot { mac: false, ..u.du_an.do_lot.clone() })]);
    let du = p.tam_con(None).map(|t| t.1.len());
    let dem = |u: &UngDungXuong, bv: &GhiLai| [0, 5].map(|i| bv.vat(&u.canh, i).1.len());
    mac(&mut u, &p, &mut bv, &[]);
    assert_eq!(dem(&u, &bv), du);
    for (buoc, mong_it) in [(&[("bo_cong_so", true)][..], false), (&[("bo_cong_so", false), ("do_chien", true)], true), (&[("bo_cong_so", true)], true)] {
        mac(&mut u, &p, &mut bv, buoc);
        let n = dem(&u, &bv);
        println!("{:?}: da {} / {}, móng {} / {}", u.du_an.do_mac, n[0], du[0], n[1], du[1]);
        assert!(n[0] < du[0] && (n[1] < du[1] || !mong_it));
    }
    mac(&mut u, &p, &mut bv, &[("bo_cong_so", false), ("do_chien", false)]);
    assert_eq!((dem(&u, &bv), u.canh.canh().vat.len()), (du, 9), "cởi hết: đủ da, móng; không sót áo");
}

#[test]
#[ignore = "cần Antonia thật"]
fn keo_thanh_ao_giay_than_cung_khung() {
    for bo in BO {
        let ((mut u, p), mut bv) = (app(), GhiLai::default());
        mac(&mut u, &p, &mut bv, &[(bo, true)]);
        let vai = |u: &UngDungXuong| u.canh.canh().vat.len() - 9;
        let so = vai(&u);
        u.xu_ly(&[Lenh::BatDauKeo]);
        // thân + mọi lưới áo (áo nửa trên có thể đứng yên khi chân dài ra, nên xét cả bộ)
        let chup = |u: &UngDungXuong, bv: &GhiLai| {
            let v = |i: usize| bv.vat(&u.canh, i).0.clone();
            (v(0), (9..9 + so).map(v).collect::<Vec<_>>())
        };
        let (mut doi, mut cu) = (0, chup(&u, &bv));
        for k in 0..150 {
            chan_dai(&mut u, k as f32 / 150.0);
            drop(u.khung(1.0 / 60.0, &mut bv));
            assert_eq!(vai(&u), so, "{bo}: áo không được biến mất khi kéo");
            let nay = chup(&u, &bv);
            assert_eq!(nay.0 != cu.0, nay.1 != cu.1, "{bo} khung {k}: thân và áo không đổi cùng khung");
            doi += (nay.0 != cu.0) as usize;
            cu = nay;
            std::thread::sleep(Duration::from_millis(4));
        }
        u.xu_ly(&[Lenh::KetThucKeo]);
        println!("{bo}: {doi} dáng trong 150 khung");
        assert!(doi > 5);
    }
}

#[test]
#[ignore = "cần Antonia thật"]
fn xuat_glb_vrm_de_cham_san_khong_con_da_an() {
    let ra = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("do_may");
    std::fs::create_dir_all(&ra).unwrap();
    let (mut u, p) = app();
    for (bo, khac) in [(BO[0], BO[1]), (BO[1], BO[0])] {
        u.xu_ly(&[Lenh::MacDo { id: khac.into(), mac: false }, Lenh::MacDo { id: bo.into(), mac: true }]);
        for (dang, x) in [("goc", 0.0), ("chan_dai", 1.0)] {
            chan_dai(&mut u, x);
            xong(&mut u);
            let che = u.kho[&TangId::Vai].du_lieu.che_da.clone().expect("đồ may");
            let con = p.tam_con(Some(&che.da_an)).map(|t| t.1.len());
            for duoi in ["glb", "vrm"] {
                let tep = ra.join(format!("{bo}_{dang}.{duoi}"));
                u.xuat_tep(&tep).unwrap();
                let d = xuong_glb::kieu::doc_tep(&tep).unwrap();
                let san = d.nhan_vat.dinh.iter().map(|q| q.y).fold(f32::MAX, f32::min);
                let tam = |ten: &str| d.nhan_vat.nhom.iter().filter(|g| d.vat_lieu[g.vat_lieu as usize].ten == ten).map(|g| (g.tam.end - g.tam.start) as usize).sum::<usize>();
                println!("{bo} {dang} {duoi}: đáy y = {:.2} mm, da {} tam giác, móng {}", san * 1000.0, tam("da"), tam("mong"));
                assert!(san.abs() < 1e-3, "{bo} {dang}: đáy ở {san}");
                assert_eq!([tam("da"), tam("mong")], con, "{bo} {dang} {duoi}");
                let loi: Vec<_> = xuong_kiem_vrm::chay::kiem_byte(&std::fs::read(&tep).unwrap()).into_iter().filter(|l| l.muc == xuong_kiem_vrm::kieu::Muc::Loi).collect();
                assert!(duoi == "glb" || loi.is_empty(), "{loi:?}");
            }
        }
    }
}
