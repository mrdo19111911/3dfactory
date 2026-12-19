//! Golden NGUON-4.2: `vang/nguon/khung.npz` — thu_tu (5 ca, có 2 ca vòng → lỗi) bằng tuyệt đối;
//! dau/duoi/tam Antonia hạ tay 0°/45° ≤ 1e-9. Thiếu file → BỎ QUA (trừ khi `XUONG_VANG_BAT_BUOC=1`).

use super::*;
use xuong_vang::kieu::{BaoCao, Nguong, Vang};
use xuong_vang::nap::nap;
use xuong_vang::{nguong, so};

/// Nạp golden `nguon/khung` (dùng chung cho test của `khung_truc`).
pub(crate) fn nap_khung() -> Option<Vang> {
    let v = nap("nguon", "khung").unwrap();
    if v.is_none() {
        println!("BỎ QUA: thiếu golden nguon/khung");
    }
    v
}

pub(crate) fn cha_opt(v: &Vang, k: &str) -> Vec<Option<usize>> {
    v.i64(k).unwrap().iter().map(|&c| (c >= 0).then_some(c as usize)).collect()
}

pub(crate) fn dvec3(v: &Vang, k: &str) -> Vec<DVec3> {
    v.f64(k).unwrap().chunks(3).map(DVec3::from_slice).collect()
}

pub(crate) fn phang(ds: &[DVec3]) -> Vec<f64> {
    ds.iter().flat_map(|p| p.to_array()).collect()
}

/// Dau/duoi/tam của Antonia hạ tay `h` độ từ `vao.antonia_h<h>.*`.
pub(crate) fn dau_duoi_antonia(v: &Vang, h: u32) -> (Vec<Option<usize>>, DauDuoi) {
    let k = |s: &str| format!("vao.antonia_h{h}.{s}");
    let i32s = |s: &str| v.i64(&k(s)).unwrap().iter().map(|&x| x as i32).collect::<Vec<_>>();
    let cha = cha_opt(v, &k("cha"));
    let dd = dau_duoi(&cha, &i32s("khop_dau"), &i32s("khop_duoi"), &dvec3(v, &k("c")));
    (cha, dd)
}

#[test]
fn vang_thu_tu() {
    let Some(v) = nap_khung() else { return };
    let mut bc = BaoCao::moi("nguon/khung thu_tu");
    for ca in ["dung", "cha_sau_con", "tron", "vong_2", "vong_3"] {
        let cha: Vec<i32> = v.i64(&format!("vao.thu_tu.{ca}.cha")).unwrap().iter().map(|&x| x as i32).collect();
        let loi = v.i64(&format!("ra.thu_tu.{ca}.loi")).unwrap()[0] != 0;
        match (thu_tu_cha_truoc(&cha), loi) {
            (Ok(tt), false) => {
                let tt: Vec<i64> = tt.iter().map(|&i| i as i64).collect();
                let khoa = format!("ra.thu_tu.{ca}.ket_qua");
                bc.them(so::so_nguyen(&khoa, &tt, &v.i64(&khoa).unwrap()));
            }
            (Err(LoiNguon::CayVong), true) => {}
            (kq, _) => panic!("thu_tu {ca}: Python loi = {loi}, Rust {kq:?}"),
        }
    }
    bc.kiem();
}

#[test]
fn vang_dau_duoi() {
    let Some(v) = nap_khung() else { return };
    let mut bc = BaoCao::moi("nguon/khung dau_duoi");
    let n = Nguong::tuyet_doi(nguong::F64_CHAT);
    for h in [0, 45] {
        let (_, dd) = dau_duoi_antonia(&v, h);
        for (ten, gt) in [("dau", &dd.dau), ("duoi", &dd.duoi), ("tam", &dd.tam)] {
            let khoa = format!("ra.antonia_h{h}.{ten}");
            bc.them(so::so_so(&khoa, &phang(gt), &v.f64(&khoa).unwrap(), n));
        }
    }
    bc.kiem();
}

#[test]
fn thu_dau_duoi_suy_bien() {
    // Gốc không khớp đầu, hai con có khớp → đầu gốc = trung bình; xương 3 không khớp đuôi → nửa hướng cha.
    let c = [DVec3::new(1.0, 0.0, 0.0), DVec3::new(-1.0, 0.0, 0.0), DVec3::new(1.0, 0.0, 1.0)];
    let cha = [None, Some(0), Some(0), Some(1)];
    let dd = dau_duoi(&cha, &[-1, 0, 1, 2], &[-1, 2, -1, -1], &c);
    assert_eq!(dd.dau[0], DVec3::ZERO);
    assert_eq!(dd.tam[0], DVec3::ZERO);
    // Độ dài "thật": chỉ xương 1 (1,0,0)→(1,0,1) dài 1 → mac_dinh = 0,5.
    assert_eq!(dd.duoi[0], DVec3::new(0.0, 0.0, 0.5));
    assert_eq!(dd.duoi[2], DVec3::new(-1.0, 0.0, 0.0) + DVec3::new(0.0, 0.0, 0.25));
    assert_eq!(dd.duoi[3], DVec3::new(1.0, 0.0, 1.5));
    // Chỉ số khớp ngoài mảng → coi như không có (không panic).
    let dd = dau_duoi(&[None], &[7], &[9], &c);
    assert_eq!(dd.duoi[0], DVec3::new(0.0, 0.0, 0.1));
    assert!(matches!(thu_tu_cha_truoc(&[1, 5]), Err(LoiNguon::KhongHoTro(_))));
}

#[test]
fn thu_truc_gap_ngoai_pham_vi() {
    // b ≥ B, mảng ngắn hơn cha, cha trỏ ra ngoài → (4, None), không panic.
    let v = [DVec3::Z; 2];
    let x = Some(DVec3::X);
    assert_eq!(truc_gap(2, &[None, Some(0)], &v, &v, &v, x), (4, None));
    assert_eq!(truc_gap(1, &[None, Some(0)], &v[..1], &v, &v, x), (4, None));
    assert_eq!(truc_gap(1, &[None, Some(5)], &v, &v, &v, x), (4, None));
    // Đầu vào đúng vẫn chạy luật 3 (thừa hưởng X cha).
    assert_eq!(truc_gap(1, &[None, Some(0)], &v, &v, &v, x), (3, Some(DVec3::X)));
}
