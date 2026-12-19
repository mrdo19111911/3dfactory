//! Tiện ích VAI-3.4 trên THÂN A THẬT: thân A (antonia_e qua `xuong-nguon`, chỉ đọc — cùng nguồn với test tóc
//! `xuong-toc/tests/chung_than`), váy nón thử tự dựng QUANH thân A (bao ngoài thân + 1 cm), chạy lò xo qua
//! bộ 6 tư thế DA-3.13 (`bo_6_toc`), đo xuyên chân bằng `KcHop` dựng riêng trên thân LBS của khung cuối.
#![allow(dead_code)]

use std::path::Path;
use xuong_kieu::kieu::{lbs, nghi_cuc_bo, NhanVat, TenVrm, TuyChonDung};
use xuong_toc::kieu::{KetQuaToc, MoPhongToc, Trs, TuThe, Vec3, DT_CHUAN};
use xuong_toc::xuat_lo_xo::xuat;
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kieu::TruongKc;
use xuong_vai::day_dinh_vay::DayDinhVay;
use xuong_vai::day_vay_than::{gan_da_vay_than, DayVayThan};
use xuong_vai::gia::ong;
use xuong_vai::kieu::{LoaiManh, LopDo, Manh, ThanMac};

/// Váy thử: eo y, gấu y, bán kính gấu (m), số đỉnh mỗi vòng, số vòng.
pub const Y_EO: f32 = 1.085;
pub const Y_GAU: f32 = 0.55;
pub const R_GAU: f32 = 0.30;
pub const SO_VONG: usize = 96;
pub const SO_TANG: usize = 40;
/// Khoảng hở tối thiểu váy ↔ thân lúc dựng (m).
pub const HO: f32 = 0.01;
/// Ngưỡng xuyên (m).
pub const NGUONG: f32 = 0.005;
/// Khung chuyển mượt từ nghỉ + khung lắng (60 Hz: 1 s + 2 s).
pub const N_CHUYEN: usize = 60;
pub const N_LANG: usize = 120;

/// Thân A thật (tư thế nghỉ chữ T); None khi thiếu tệp nguồn.
pub fn nap_than_a() -> Option<NhanVat> {
    let goc = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..");
    let p = xuong_nguon::doc_ncm::tep_mac_dinh(&goc);
    if !p.exists() {
        println!("BỎ QUA: không có {}", p.display());
        return None;
    }
    let nv = xuong_nguon::doc_ncm::nap(&p).map_err(|e| println!("BỎ QUA: đọc lỗi {e}")).ok()?;
    let kq = xuong_nguon::dung::tu_newcharmorph(&nv, &xuong_nguon::kieu::ThamSo::default(), &TuyChonDung::default())
        .map_err(|e| println!("BỎ QUA: dựng lỗi {e}"))
        .ok()?;
    Some(kq.nv)
}

/// Thân dạng `ThanMac` của `nv` (không mốc).
pub fn mac(nv: &NhanVat) -> ThanMac<'_> {
    ThanMac { dinh: &nv.dinh, tam: &nv.tam, khung: &nv.khung, da: nv.da.as_ref().expect("da"), moc: &[] }
}

/// Váy nón quanh thân A: trục đứng qua trọng tâm (x, z) đỉnh thân dải eo; vòng k ở y nội suy eo → gấu, bán
/// kính = max(nón tuyến tính r_eo → `R_GAU`, xa trục nhất của đỉnh thân trong dải ±1 cm + `HO`). Vòng cuối
/// (k = SO_TANG − 1) là eo.
pub fn vay_quanh_than(nv: &NhanVat) -> Manh {
    let dai = |y: f32| nv.dinh.iter().filter(move |p| (p.y - y).abs() <= 0.01);
    let n = dai(Y_EO).count().max(1) as f32;
    let tam = dai(Y_EO).fold(Vec3::ZERO, |s, p| s + *p) / n;
    let ra = |y: f32| dai(y).map(|p| (p.x - tam.x).hypot(p.z - tam.z)).fold(0.0f32, f32::max) + HO;
    let r_eo = ra(Y_EO);
    let (mut dinh, tam_g) = ong(1.0, 1.0, Y_GAU, Y_EO, SO_VONG, SO_TANG);
    for k in 0..SO_TANG {
        let t = k as f32 / (SO_TANG - 1) as f32;
        let y = Y_GAU + (Y_EO - Y_GAU) * t;
        let r = (R_GAU + (r_eo - R_GAU) * t).max(ra(y));
        for p in &mut dinh[k * SO_VONG..(k + 1) * SO_VONG] {
            *p = Vec3::new(tam.x + p.x * r, y, tam.z + p.z * r);
        }
    }
    Manh { ten: "vay_non_A".into(), dinh, tam: tam_g, loai: LoaiManh::Rong, lop: LopDo::Ngoai, ..Default::default() }
}

/// Tư thế nghỉ của `nv`.
pub fn nghi(nv: &NhanVat) -> TuThe {
    TuThe { cuc_bo: nghi_cuc_bo(&nv.khung), hinh: vec![0.0; nv.hinh.len()] }
}

/// Nội suy (slerp xoay, lerp dời/tỉ lệ), `s` ∈ [0, 1]; `hinh` lấy của `b`.
pub fn noi(a: &TuThe, b: &TuThe, s: f32) -> TuThe {
    let cuc_bo = a.cuc_bo.iter().zip(&b.cuc_bo).map(|(x, y)| Trs { t: x.t.lerp(y.t, s), r: x.r.slerp(y.r, s), s: x.s.lerp(y.s, s) }).collect();
    TuThe { cuc_bo, hinh: b.hinh.clone() }
}

/// Chạy lò xo váy: nghỉ → `den` mượt `N_CHUYEN` khung (smoothstep) + lắng `N_LANG`. Trả (đỉnh váy theo ĐƯỜNG
/// SẢN PHẨM `gan_da_vay_than` — gắn da + đẩy viên nang chân + đẩy khỏi hợp lưới thân, đỉnh thân LBS, đỉnh váy
/// CHỈ gắn da như trước vòng 5, đỉnh váy sau gắn da + đẩy viên nang = ngay TRƯỚC bước đẩy thân — để so).
pub fn chay(nv: &NhanVat, vay: &Manh, kq: &KetQuaToc, den: &TuThe) -> (Vec<Vec3>, Vec<Vec3>, Vec<Vec3>, Vec<Vec3>) {
    let x = xuat(kq, &nv.khung).expect("xuất lò xo");
    let mut mp = MoPhongToc::moi(&x, nv.khung.so_xuong());
    let tu = nghi(nv);
    mp.dat_than(&tu);
    mp.dat_lai();
    for f in 0..N_CHUYEN {
        let s = (f + 1) as f32 / N_CHUYEN as f32;
        mp.dat_than(&noi(&tu, den, s * s * (3.0 - 2.0 * s)));
        mp.buoc(DT_CHUAN);
    }
    mp.dat_than(den);
    for _ in 0..N_LANG {
        mp.buoc(DT_CHUAN);
    }
    assert_eq!(mp.dem.khong_huu_han, 0, "lò xo không hữu hạn");
    let (mut ra, mut than, mut tho) = (Vec::new(), Vec::new(), Vec::new());
    mp.gan_da(&vay.dinh, &kq.da, &mut tho);
    lbs(nv, den, &mut than);
    let day = DayDinhVay::moi(vay, &kq.va_cham, &mac(nv));
    let day_than = DayVayThan::moi(vay, &mac(nv));
    gan_da_vay_than(&mp, &vay.dinh, kq, &day, &day_than, &than, &nv.tam, &mut ra);
    let mut nang = Vec::new();
    xuong_vai::vay_lo_xo::gan_da_vay(&mp, &vay.dinh, kq, &day, &mut nang);
    (ra, than, tho, nang)
}

/// Giãn cạnh của váy `p` so với váy gốc (|l/l0 − 1|): (max, phân vị 99) qua cạnh; `chon` = chỉ cạnh có ít
/// nhất một đầu được chọn (None = mọi cạnh).
pub fn gian(p: &[Vec3], vay: &Manh, chon: Option<&[bool]>) -> (f32, f32) {
    let mut g: Vec<f32> = xuong_vai::ke_tam::ds_canh(&vay.tam)
        .iter()
        .map(|&(a, b)| (a as usize, b as usize))
        .filter(|&(a, b)| chon.map_or(true, |c| c[a] || c[b]))
        .map(|(a, b)| (p[a].distance(p[b]) / vay.dinh[a].distance(vay.dinh[b]) - 1.0).abs())
        .collect();
    if g.is_empty() {
        return (0.0, 0.0);
    }
    g.sort_by(f32::total_cmp);
    (g[g.len() - 1], g[(g.len() - 1) * 99 / 100])
}

/// Một đỉnh váy xuyên chân: (chỉ số đỉnh váy, độ sâu m, độ sâu VƯỢT thân neo m).
pub type Xuyen = (usize, f32, f32);

/// Xương trọng số lớn nhất của đỉnh thân `i`.
fn chinh(nv: &NhanVat, i: usize) -> u32 {
    let (xs, ws) = nv.da.as_ref().expect("da").hang(i);
    xs.iter().zip(ws).max_by(|a, b| a.1.total_cmp(b.1)).map(|(&b, _)| b).unwrap_or(0)
}

/// Đỉnh thân gần nhất (tư thế nghỉ) của mỗi đỉnh váy — "neo".
pub fn neo(nv: &NhanVat, vay: &[Vec3]) -> Vec<usize> {
    let kc = xuong_va_cham::kc_luoi::KcLuoi::moi(&nv.dinh, &nv.tam);
    vay.iter()
        .map(|&p| {
            let t = nv.tam[kc.diem_gan(p).1 as usize];
            *t.iter().map(|&i| i as usize).collect::<Vec<_>>().iter().min_by(|&&a, &&b| nv.dinh[a].distance_squared(p).total_cmp(&nv.dinh[b].distance_squared(p))).unwrap()
        })
        .collect()
}

/// Đỉnh váy xuyên CHÂN (đùi/cẳng; xương trọng số lớn nhất của đỉnh thân gần nhất) sâu > `NGUONG`; đo bằng
/// `KcHop` dựng riêng trên thân `than` (độc lập với collider lò xo). Kèm độ sâu VƯỢT: sâu của váy trong lưới
/// CHÂN (`KcHop` chỉ tam giác chân) trừ sâu của đỉnh thân neo (`neo`) trong lưới chân — phần thân tự xuyên
/// (bụng/háng lọt vào đùi khi squat, lỗi da thân đã biết) không tính cho váy. Trả (xuyên chân, số xuyên vùng khác).
pub fn do_xuyen_chan(vay: &[Vec3], than: &[Vec3], nv: &NhanVat, neo: &[usize]) -> (Vec<Xuyen>, u32) {
    let kc = KcHop::moi(than, &nv.tam, 1e-6);
    let chan: Vec<u32> = [TenVrm::LeftUpperLeg, TenVrm::RightUpperLeg, TenVrm::LeftLowerLeg, TenVrm::RightLowerLeg]
        .iter()
        .filter_map(|&t| nv.khung.vrm_xuong(t))
        .map(|i| i as u32)
        .collect();
    let tg: Vec<[u32; 3]> = nv.tam.iter().filter(|t| t.iter().all(|&i| chan.contains(&chinh(nv, i as usize)))).copied().collect();
    let kc_chan = KcHop::moi(than, &tg, 1e-6);
    let (mut ra, mut khac) = (Vec::new(), 0u32);
    for (i, &p) in vay.iter().enumerate() {
        let s = -kc.kc(p).0;
        if !(s > NGUONG) {
            continue;
        }
        let q = kc.diem_gan(p);
        let gan = (0..than.len()).min_by(|&a, &b| than[a].distance_squared(q).total_cmp(&than[b].distance_squared(q))).unwrap();
        if chan.contains(&chinh(nv, gan)) {
            let vuot = -kc_chan.kc(p).0 - (-kc_chan.kc(than[neo[i]]).0).max(0.0);
            ra.push((i, s, vuot));
        } else {
            khac += 1;
        }
    }
    (ra, khac)
}

/// Độ dời lớn nhất (m) của đỉnh váy so với váy gốc.
pub fn doi_max(vay: &[Vec3], goc: &[Vec3]) -> f32 {
    vay.iter().zip(goc).map(|(a, b)| a.distance(*b)).fold(0.0, f32::max)
}
