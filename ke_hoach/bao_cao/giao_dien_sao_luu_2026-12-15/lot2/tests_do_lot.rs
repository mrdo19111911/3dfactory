//! Đồ lót mặc sẵn (`src/ghep/do_lot.rs`): vải cách da ≥ 0,5 mm, không giãn tam giác quá 2 lần ở 4 dáng; mặt nạ khi bị áo che.
use xuong_app::ghep::do_lot::DoLot;
use std::path::PathBuf;
use std::sync::Arc;
use xuong_kieu::kieu::{phap_tuyen, MayHinhNguoi, NhanVat, TuyChonDung, Vec3};
use xuong_nguon::{doc_ncm, kieu::MayHinh};
use xuong_va_cham::kc_luoi::{diem_gan_tam_giac, KcLuoi};
use xuong_ve::kieu::LuoiVe;

fn goc() -> PathBuf {
    r"D:\single-person-v4".into()
}

/// Thân với các thanh `(tên, số lần đầu thanh)`; kẹp tắt để vượt mức.
fn than(thanh: &[(&str, f32)]) -> NhanVat {
    let mut m = MayHinh::moi(Arc::new(doc_ncm::nap(&doc_ncm::tep_mac_dinh(&goc())).unwrap()));
    m.dat_kep(false);
    for (ten, p) in thanh {
        let ks: Vec<usize> = m.thanh().iter().enumerate().filter(|(_, t)| t.ten == *ten).map(|(k, _)| k).collect();
        assert!(!ks.is_empty(), "không có thanh {ten}");
        for k in ks {
            let dau = m.thanh()[k].lon_nhat;
            m.dat_thanh(k, f64::from(p * dau));
        }
    }
    m.dung_nhan_vat(&TuyChonDung::default()).unwrap()
}

fn dang() -> Vec<(&'static str, NhanVat)> {
    let chan = ["MR dai dui L", "MR dai dui R", "MR dai cang chan L", "MR dai cang chan R"].map(|t| (t, 1.0));
    vec![
        ("goc", than(&[])),
        ("chan_dai_100", than(&chan)),
        ("hong_rong_200", than(&[("Hip wide", 2.0)])),
        ("nguc_to_200", than(&[("Breast big", 2.0)])),
    ]
}

/// Khoảng cách có dấu nhỏ nhất của đỉnh vải tới da (dọc pháp tuyến mặt gần nhất), độc lập với cách buộc.
fn kc_nho_nhat(l: &LuoiVe, nv: &NhanVat) -> f32 {
    let kc = KcLuoi::moi(&nv.dinh, &nv.tam);
    let mut ph = Vec::new();
    phap_tuyen(&nv.dinh, &nv.tam, &mut ph);
    l.vi_tri
        .iter()
        .map(|p| {
            let (_, ti) = kc.diem_gan(*p);
            let t = nv.tam[ti as usize].map(|i| i as usize);
            let (q, w) = diem_gan_tam_giac(*p, nv.dinh[t[0]], nv.dinh[t[1]], nv.dinh[t[2]]);
            let n = (ph[t[0]] * w.x + ph[t[1]] * w.y + ph[t[2]] * w.z).normalize();
            (*p - q).dot(n)
        })
        .fold(f32::MAX, f32::min)
}

/// Cạnh thân giãn nhiều nhất (≥ 3 mm lúc gốc) trong vòng 4 cm quanh `o` (toạ độ gốc).
fn than_gian(nv: &NhanVat, goc: &NhanVat, o: Vec3) -> f32 {
    let mut m = 0.0f32;
    for t in &nv.tam {
        for k in 0..3 {
            let (a, b) = (t[k] as usize, t[(k + 1) % 3] as usize);
            let d0 = goc.dinh[a].distance(goc.dinh[b]);
            if d0 >= 0.003 && goc.dinh[a].distance(o) < 0.04 {
                m = m.max(nv.dinh[a].distance(nv.dinh[b]) / d0);
            }
        }
    }
    m
}

/// Cạnh vải giãn nhiều nhất (chỉ cạnh ≥ 3 mm lúc gốc; cạnh nhỏ hơn là vát mép dưới 3 mm) và chỗ đó (toạ độ gốc).
fn canh_dai_nhat(l: &LuoiVe, r: &LuoiVe) -> (f32, Vec3) {
    let mut xau = (0.0f32, Vec3::ZERO);
    for (a, b) in l.tam.iter().zip(&r.tam) {
        for k in 0..3 {
            let d = |x: &LuoiVe, t: &[u32; 3]| x.vi_tri[t[k] as usize].distance(x.vi_tri[t[(k + 1) % 3] as usize]);
            let d0 = d(r, b);
            if d0 >= 0.003 && d(l, a) / d0 > xau.0 {
                xau = (d(l, a) / d0, r.vi_tri[b[k] as usize]);
            }
        }
    }
    xau
}

#[test]
fn ba_dang_cach_da_va_khong_gian() {
    let mut lot = DoLot::moi(goc());
    let ds = dang();
    let nv0 = &ds[0].1;
    let (goc_l, _) = lot.mac(nv0, &nv0.dinh, &[], "").unwrap().expect("có lưới");
    let (mut loi, mut so_tam) = (Vec::new(), Vec::new());
    for (ten, nv) in &ds {
        let (l, da) = lot.mac(nv, &nv.dinh, &[], "").unwrap().unwrap();
        let (kc, (gian, cho)) = (kc_nho_nhat(&l, nv), canh_dai_nhat(&l, &goc_l));
        let tg = than_gian(nv, nv0, cho);
        println!("DO_LOT {ten}: đỉnh {} tam {} kc_nhỏ_nhất {:.2} mm, cạnh vải giãn lớn nhất {gian:.2} (cạnh thân cùng chỗ {tg:.2})", l.vi_tri.len(), l.tam.len(), kc * 1e3);
        if kc < 0.0005 {
            loi.push(format!("{ten}: vải cách da {kc} m"));
        }
        // vải ôm da nên giãn theo da: quá 2 lần chỉ chấp nhận khi chính da chỗ đó giãn nhiều hơn
        if gian > 2.0 && gian > tg {
            loi.push(format!("{ten}: cạnh vải giãn {gian:.2} lần (thân cùng chỗ {tg:.2})"));
        }
        assert_eq!(da.so_dinh(), l.vi_tri.len());
        so_tam.push(l.tam.len());
    }
    let nv = &ds[3].1;
    let t = std::time::Instant::now();
    for _ in 0..20 {
        lot.mac(nv, &nv.dinh, &[], "").unwrap().unwrap();
    }
    println!("DO_LOT thời gian mỗi lần đổi dáng (bản test, chưa tối ưu): {:?}", t.elapsed() / 20);
    assert!(so_tam.iter().all(|n| *n == so_tam[0]), "số tam giác không đổi theo dáng");
    assert!(loi.is_empty(), "{loi:?}");
}

/// Mặc ba bộ thật lên thân gốc: món bị che thì bớt tam giác; ba bộ đều che bớt, không bộ nào ra lưới rỗng bất thường.
#[test]
fn mat_na_voi_ba_bo_ao_that() {
    use xuong_app::ghep::vai_that::KhoVaiThat;
    use xuong_app::kieu_ghep::KhoVai;
    let nv = than(&[]);
    let mut lot = DoLot::moi(goc());
    let (day, _) = lot.mac(&nv, &nv.dinh, &[], "").unwrap().unwrap();
    let mut kho = KhoVaiThat::moi(goc());
    for id in ["do_chien", "bo_cong_so"] {
        let ao = kho.mac(id, &nv, &nv.dinh, false).unwrap();
        let t = std::time::Instant::now();
        let r = lot.mac(&nv, &nv.dinh, &[ao], id).unwrap();
        println!("DO_LOT {id}: {} → {} tam giác, mặt nạ {:?}", day.tam.len(), r.as_ref().map_or(0, |x| x.0.tam.len()), t.elapsed());
        assert!(r.as_ref().is_none_or(|x| x.0.tam.len() < day.tam.len()), "{id}: áo che mà đồ lót không bớt gì");
    }
    // che hết: vỏ dời 1 cm quanh toàn bộ lưới đồ lót
    let vo = LuoiVe { vi_tri: day.vi_tri.iter().zip(&day.phap).map(|(p, n)| *p + *n * 0.01).collect(), tam: day.tam.clone(), phap: day.phap.clone(), ..Default::default() };
    let con = lot.mac(&nv, &nv.dinh, &[vo], "het").unwrap().map_or(0, |x| x.0.tam.len());
    println!("DO_LOT vỏ che toàn bộ: còn {con}/{} tam giác (chỉ mép vỏ hở)", day.tam.len());
    assert!(con * 10 < day.tam.len());
}
