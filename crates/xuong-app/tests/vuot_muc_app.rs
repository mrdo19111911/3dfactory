//! Kéo vượt mức: nút Hoàn tác = Ctrl+Z; máy thân tắt kẹp riêng, `ap_thanh` kẹp theo `muc_vuot` × khoảng
//! (trong mức thường: lưới trùng từng bit với máy kẹp cũ). Các test Antonia là `#[ignore]` (nạp npz thật).
mod gd_7_chung;

use gd_7_chung::*;
use std::sync::Arc;
use xuong_app::ghep::than::ap_thanh;
use xuong_app::kieu::*;
use xuong_app::ung_dung::UngDungXuong;
use xuong_bang::ten_viet::muc_vuot;
use xuong_kieu::kieu::{MayHinhNguoi, TuyChonDung, Vec3};
use xuong_nguon::kieu::MayHinh;

#[test]
fn nut_hoan_tac_nhu_ctrl_z_va_het_buoc_thi_khong_lam_gi() {
    let mut u = UngDungXuong::gia(0);
    let mut k = Khung::moi();
    k.on_dinh(&mut u);
    u.dong_bo_xem();
    assert_eq!(u.xem.thong_tin.so_buoc_lui, 0);
    let truoc = u.du_an.clone();
    u.xu_ly(&[Lenh::DatThanh { tang: TangId::Than, ten: "dai_tay".into(), cu: None, moi: Some(1.1) }]);
    u.dong_bo_xem();
    assert_eq!(u.xem.thong_tin.so_buoc_lui, 1);
    assert_ne!(u.du_an, truoc);
    u.xu_ly(&[Lenh::Xem(LenhXem::HoanTac)]);
    assert_eq!(u.du_an, truoc, "bấm Hoàn tác = Ctrl+Z");
    u.dong_bo_xem();
    assert_eq!(u.xem.thong_tin.so_buoc_lui, 0);
    u.xu_ly(&[Lenh::Xem(LenhXem::HoanTac)]);
    assert_eq!(u.du_an, truoc, "hết bước: bấm không làm gì");
}

fn nap() -> Arc<xuong_nguon::kieu::NcmNhanVat> {
    let tep = xuong_app::ghep::goc_du_an().join(r"newcharmorph\du_lieu\antonia_e.npz");
    Arc::new(xuong_nguon::doc_ncm::nap(&tep).expect("nạp Antonia"))
}

fn ngau(s: &mut u64) -> f32 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    (*s >> 40) as f32 / (1u64 << 24) as f32
}

fn bit(l: &[Vec3]) -> Vec<[u32; 3]> {
    l.iter().map(|p| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()]).collect()
}

fn luoi(m: &dyn MayHinhNguoi) -> Vec<Vec3> {
    let mut v = Vec::new();
    m.luoi_nghi(&mut v);
    v
}

fn du_an(ds: &[(&str, f32)]) -> DuAn {
    let mut d = DuAn::default();
    d.than.extend(ds.iter().map(|(k, v)| (k.to_string(), *v)));
    d
}

/// Máy mới (tắt kẹp) + áp dự án qua `ap_thanh`.
fn may_moi(nv: &Arc<xuong_nguon::kieu::NcmNhanVat>, d: &DuAn) -> MayHinh {
    let mut m = MayHinh::moi(nv.clone());
    m.dat_kep(false);
    ap_thanh(&mut m, d);
    m
}

#[test]
#[ignore = "cần Antonia thật"]
fn trong_muc_thuong_luoi_trung_tung_bit_voi_may_kep_cu() {
    let nv = nap();
    let k = MayHinh::moi(nv.clone()).thanh().len();
    let mut s = 0x1234_5678_9ABC_DEF1u64;
    for vong in 0..4 {
        let (mut cu, mut ds) = (MayHinh::moi(nv.clone()), Vec::new());
        for _ in 0..14 {
            let i = (ngau(&mut s) * k as f32) as usize % k;
            let t = cu.thanh()[i].clone();
            if t.nho_nhat.is_finite() && t.lon_nhat.is_finite() {
                ds.push((t.ten.clone(), t.nho_nhat + ngau(&mut s) * (t.lon_nhat - t.nho_nhat)));
            }
        }
        for (ten, v) in &ds {
            let i = cu.thanh().iter().position(|t| &t.ten == ten).unwrap();
            MayHinhNguoi::dat_thanh(&mut cu, i, *v);
        }
        let d = du_an(&ds.iter().map(|(a, b)| (a.as_str(), *b)).collect::<Vec<_>>());
        assert_eq!(bit(&luoi(&cu)), bit(&luoi(&may_moi(&nv, &d))), "vòng {vong}: {ds:?}");
    }
}

#[test]
#[ignore = "cần Antonia thật"]
fn qua_dau_kep_dung_2_lan_giu_muc_kep_o_1_lan_so_lon_khong_hong() {
    let nv = nap();
    let m0 = MayHinh::moi(nv.clone());
    let t = |ten: &str| m0.thanh().iter().find(|t| t.ten == ten).unwrap().clone();
    let (hip, old) = (t("Hip wide"), t("Old"));
    let a = luoi(&may_moi(&nv, &du_an(&[("Hip wide", 2.0 * hip.lon_nhat)])));
    let b = luoi(&may_moi(&nv, &du_an(&[("Hip wide", 1e30)])));
    assert_eq!(bit(&a), bit(&b), "quá 2 lần thì dừng ở 2 lần");
    assert_ne!(bit(&a), bit(&luoi(&may_moi(&nv, &du_an(&[("Hip wide", hip.lon_nhat)])))), "2 lần phải khác 1 lần");
    let c = luoi(&may_moi(&nv, &du_an(&[("Old", old.lon_nhat)])));
    let d = luoi(&may_moi(&nv, &du_an(&[("Old", 1e30), ("Young", -1e30)])));
    let e = luoi(&may_moi(&nv, &du_an(&[("Old", old.lon_nhat), ("Young", t("Young").nho_nhat)])));
    assert_eq!(bit(&c), bit(&luoi(&may_moi(&nv, &du_an(&[("Old", 1e30)])))), "Old giữ ở 1 lần");
    assert_eq!(bit(&d), bit(&e), "Young cũng giữ ở 1 lần");
    let f = luoi(&may_moi(&nv, &du_an(&[("Hip wide", f32::NAN), ("Thin", f32::INFINITY)])));
    assert!(f.iter().all(|p| p.is_finite()), "NaN/vô cực trong tệp không làm hỏng người");
}

#[test]
#[ignore = "cần Antonia thật"]
fn muoi_thanh_chinh_o_2_lan_luoi_va_xuong_huu_han() {
    let nv = nap();
    let chinh = xuong_bang::ten_viet::thanh_chinh();
    assert_eq!(chinh.len(), 10);
    for chieu in [1.0f32, -1.0] {
        let mut ds: Vec<(String, f32)> = Vec::new();
        for k in chinh {
            let ten = xuong_bang::ten_viet::gop(k).map_or_else(|| vec![*k], |g| g.to_vec());
            for n in ten {
                let t = MayHinh::moi(nv.clone()).thanh().iter().find(|t| t.ten == n).unwrap().clone();
                let dau = if chieu > 0.0 { t.lon_nhat } else { t.nho_nhat };
                ds.push((n.to_string(), dau * muc_vuot(k)));
            }
        }
        let d = du_an(&ds.iter().map(|(a, b)| (a.as_str(), *b)).collect::<Vec<_>>());
        let m = may_moi(&nv, &d);
        assert!(luoi(&m).iter().all(|p| p.is_finite()), "lưới chiều {chieu}");
        let n = m.dung_nhan_vat(&TuyChonDung::default()).expect("dựng được nhân vật");
        let k = &n.khung;
        assert!((0..k.so_xuong()).all(|b| k.dau(b).is_finite() && k.duoi(b).is_finite()), "xương chiều {chieu}");
    }
}
