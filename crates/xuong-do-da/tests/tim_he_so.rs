//! DA-2.9: dò trần kẹp K / dải RONG / số vòng / nới vùng trộn theo nhiều chỉ số (`xuong_do_da::tim_he_so`).
//! Test nhanh (mặc định, dữ liệu giả): mặc định cấu hình = chuỗi cũ từng bit, bỏ trùng, tiêu chuẩn so nền, dò lưới chung.
//! Dò thật (nặng): `cargo test -p xuong-do-da --release --test tim_he_so -- --ignored --nocapture --test-threads=1`
//! (đặt `TIM_HE_SO_RA=<tệp.md>` để ghi bảng ra tệp).

mod chung_cong;
#[allow(dead_code)]
#[path = "ba_dang/dang.rs"]
mod dang;

use chung_cong::lbs;
use dang::{nap, CUC_TRI_1, CUC_TRI_2, MAC_DINH};
use xuong_do_da::kieu::ChiSo;
use xuong_do_da::tim_he_so::bang::{bang_luoi, bang_so_sanh, ten_cau_hinh};
use xuong_do_da::tim_he_so::chay::bo_trung;
use xuong_do_da::tim_he_so::*;
use xuong_phu::cau_hinh::{them_theo, CauHinhPhu};
use xuong_phu::chuoi::{ba_loai, them_chuoi};
use xuong_phu::vung_tron::CauHinhNoi;

/// `CauHinhPhu::V1` (nền của bộ dò, = hằng cũ / Python vòng 1) dựng xương phụ trùng từng bit chuỗi cũ trên 3 nhân
/// vật giả. (Mặc định DA-5.2 = #14: `CauHinhPhu::default() == DE_XUAT_14`.)
#[test]
fn v1_trung_tung_bit() {
    for nv in [xuong_phu::gia_ong::ong_thu(), xuong_phu::gia_khop::vai_gia(), xuong_phu::gia_khop::hang_gia()] {
        let cu = them_chuoi(&nv, &ba_loai()).unwrap();
        assert!(cu.khung.so_xuong() > nv.khung.so_xuong());
        assert_eq!(them_theo(&nv, &CauHinhPhu::V1).unwrap(), cu);
    }
    assert_eq!(CauHinhPhu::default(), CauHinhPhu::DE_XUAT_14);
    let d = CauHinhPhu::V1;
    assert_eq!((d.k_tran, d.rong_ban_le, d.rong_cau, d.so_vong, d.noi.tat()), (0.15, 2.0, 2.0, 3, true));
}

/// Cấu hình khác mặc định đổi kết quả (điểm móc có tác dụng): số vòng 4 → thêm 4 xương (một vòng) mỗi khớp.
#[test]
fn diem_moc_co_tac_dung() {
    let nv = xuong_phu::gia_ong::ong_thu();
    let a = them_theo(&nv, &CauHinhPhu::default()).unwrap();
    let b = them_theo(&nv, &CauHinhPhu { so_vong: 4, ..Default::default() }).unwrap();
    let so_khop = xuong_phu::kieu::GhiPhu::doc_tu(&a).unwrap().iter().filter(|g| g.loai != "xoan").count();
    assert!(so_khop >= 1);
    assert_eq!(b.khung.so_xuong(), a.khung.so_xuong() + so_khop * 4);
    let c = them_theo(&nv, &CauHinhPhu { k_tran: 0.3, ..Default::default() }).unwrap();
    assert_eq!(c.khung.so_xuong(), a.khung.so_xuong());
}

#[test]
fn luoi_bo_trung() {
    let l = LuoiDo { k_tran: vec![0.15, 0.15, 0.2], rong: vec![2.0], so_vong: vec![3], noi: vec![0.0, -1.0, 1.0] };
    let ds = l.cau_hinh();
    assert_eq!(ds.len(), 4);
    assert_eq!(ds[0], CauHinhPhu::V1);
    assert_eq!(ds[1].noi, CauHinhNoi { dai: 1.0, vanh: 1.0 });
    assert_eq!(bo_trung(&[ds[0], ds[1], ds[0]]).len(), 2);
}

fn tong(v: f32, lat: u32, p: usize) -> TongChiSo {
    TongChiSo { v_xau: v, lat, xuyen: 10, nep: 4, gian2: 20, loi_max: 5.0, o_p_dat: p, so_o: 67, v_than: 0.01, lech_cat: 0.2, ..Default::default() }
}

#[test]
fn tieu_chuan_so_nen() {
    let nen = tong(0.9, 50, 14);
    let d = so_voi_nen(&nen, &nen);
    assert!(d.tot_hon.is_empty() && d.te_hon.is_empty() && !d.dat && d.diem == 0.0);
    let d = so_voi_nen(&nen, &tong(0.95, 40, 20)); // V, lật, ô P tốt hơn
    assert!(d.dat && d.tot_hon.len() == 3, "{d:?}");
    let d = so_voi_nen(&nen, &TongChiSo { xuyen: 11, ..tong(0.95, 40, 20) }); // xuyên +10 %
    assert!(!d.dat && d.te_hon.len() == 1 && (d.te_hon[0].1 - 10.0).abs() < 1e-9, "{d:?}");
    let d = so_voi_nen(&nen, &TongChiSo { xuyen: 10, loi_max: 5.2, ..tong(0.95, 40, 20) }); // lồi +4 % ≤ 5 %
    assert!(d.dat, "{d:?}");
    let nen0 = TongChiSo { nep: 0, ..nen.clone() };
    let d = so_voi_nen(&nen0, &TongChiSo { nep: 1, ..tong(0.95, 40, 20) }); // nền 0 mà tăng → vô hạn
    assert!(!d.dat && d.te_hon.iter().any(|(_, p)| p.is_infinite()));
}

/// Dò lưới chung: tìm đúng cực tiểu của hàm giả (lật = 10·|a − 0,5| + |b − 2|).
#[test]
fn do_luoi_chung() {
    let k = [KhoangDo { ten: "a".into(), tu: 0.0, den: 1.0, so_buoc: 5 }, KhoangDo { ten: "b".into(), tu: 1.0, den: 3.0, so_buoc: 3 }];
    assert_eq!(diem_luoi(&k).len(), 15);
    let nen = ChiSo { v_v0: 1.0, lat: 10, ..Default::default() };
    let mut dem = 0;
    let kq = do_luoi(&k, &nen, |p| {
        dem += 1;
        ChiSo { v_v0: 1.0, lat: (10.0 * (p[0] - 0.5).abs() + (p[1] - 2.0).abs()).round() as u32, ..Default::default() }
    });
    assert_eq!((dem, kq.he_so.clone(), kq.chi_so.lat), (15, vec![0.5, 2.0], 0), "{kq:?}");
    assert!(kq.diem < 0.0);
    assert_eq!(do_luoi(&[], &nen, |_| nen.clone()).he_so, Vec::<f32>::new());
}

/// Chạy lưới trên ống giả (không đủ khung VRM → cổng ghi trượt "tu_the", không panic), đúng thứ tự, bảng in được.
#[test]
fn do_cau_hinh_du_lieu_gia() {
    let nv = xuong_phu::gia_ong::ong_thu();
    let ds = LuoiDo { k_tran: vec![0.15, 0.25], rong: vec![2.0], so_vong: vec![3], noi: vec![0.0, 1.0] }.cau_hinh();
    let ra = do_cau_hinh(&nv, &ds, &lbs, 2);
    assert_eq!(ra.iter().map(|d| d.ch).collect::<Vec<_>>(), ds);
    for d in &ra {
        let t = d.kq.as_ref().unwrap();
        assert!(t.so_xuong > nv.khung.so_xuong() && t.ms_dung >= 0.0 && t.truot_chung.iter().any(|s| s.starts_with("tu_the")));
    }
    let b = bang_luoi(&ra, 0);
    assert_eq!(b.lines().count(), 2 + ds.len());
    assert!(b.contains("(nền)") && b.contains(&ten_cau_hinh(&ds[3])));
}

/// Lưới dò chính thức DA-2.9.
fn luoi_chinh() -> LuoiDo {
    LuoiDo { k_tran: vec![0.10, 0.15, 0.20, 0.30], rong: vec![1.5, 2.0, 2.5], so_vong: vec![2, 3, 4], noi: vec![0.0, 0.5, 1.0] }
}

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture --test-threads=1"]
fn do_antonia_ba_dang() {
    let ds = luoi_chinh().cau_hinh();
    // Nền so sánh = V1 (#39, hằng cũ). Cột "ô N" đo so nền cổng v5 (DA-5.2) → mặc định mới (#14) phải đạt 67/67.
    let nen = ds.iter().position(|c| *c == CauHinhPhu::V1).expect("lưới phải có V1");
    let i_md = ds.iter().position(|c| *c == CauHinhPhu::default()).expect("lưới phải có mặc định #14");
    let mut md = format!("Lưới: {:?}\n{} cấu hình (đã bỏ trùng), nền = #{nen} (V1), mặc định = #{i_md} (#14)\n\n", luoi_chinh(), ds.len());
    let mut kq = Vec::new();
    for d in [MAC_DINH, CUC_TRI_1, CUC_TRI_2] {
        let nv = nap(&d).unwrap_or_else(|| panic!("thiếu dáng {}", d.ma));
        let t = std::time::Instant::now();
        let ra = do_cau_hinh(&nv, &ds, &lbs, 0);
        let s = t.elapsed().as_secs_f64();
        md += &format!("### {} — {} cấu hình, {s:.1} s\n\n{}\n", d.mo_ta, ds.len(), bang_luoi(&ra, nen));
        kq.push((d, ra));
    }
    let lay = |j: usize, i: usize| kq[j].1[i].kq.as_ref().ok();
    let _ = lay(0, nen).expect("nền Antonia");
    assert_eq!(lay(0, i_md).expect("mặc định Antonia").o_n_dat, 67, "mặc định #14 trên Antonia phải đạt N 67/67 (nền v5)");
    let dg = |j: usize, i: usize| lay(j, i).zip(lay(j, nen)).map(|(m, n)| so_voi_nen(n, m));
    // Xếp theo Antonia: đạt trước, rồi điểm (tổng thay đổi tương đối, nhỏ = tốt).
    let mut hang: Vec<usize> = (0..ds.len()).filter(|&i| i != nen && dg(0, i).is_some()).collect();
    hang.sort_by(|&a, &b| {
        let (x, y) = (dg(0, a).unwrap(), dg(0, b).unwrap());
        y.dat.cmp(&x.dat).then(x.diem.total_cmp(&y.diem))
    });
    let dat_a: Vec<usize> = hang.iter().copied().filter(|&i| dg(0, i).unwrap().dat).collect();
    let chon = dat_a.iter().copied().find(|&i| (1..3).all(|j| dg(j, i).is_some_and(|d| d.dat)));
    md += &format!("Đạt trên Antonia: {} cấu hình; 5 đầu theo điểm: {:?}\n", dat_a.len(),
                   hang.iter().take(5).map(|&i| format!("#{i} {}", ten_cau_hinh(&ds[i]))).collect::<Vec<_>>());
    let ca_ba: Vec<String> = dat_a.iter().filter(|&&i| (1..3).all(|j| dg(j, i).is_some_and(|d| d.dat)))
        .map(|&i| format!("#{i} {}", ten_cau_hinh(&ds[i]))).collect();
    md += &format!("Đạt cả 3 dáng: {} cấu hình: {ca_ba:?}\n\n", ca_ba.len());
    let de_xuat = chon.or(hang.first().copied()).expect("có cấu hình");
    md += &format!("**{}: #{de_xuat} {}**\n\n", if chon.is_some() { "ĐỀ XUẤT (ĐẠT cả 3 dáng)" } else { "KHÔNG ĐẠT — tốt nhất theo Antonia" },
                   ten_cau_hinh(&ds[de_xuat]));
    let cot: Vec<(&str, &TongChiSo, &TongChiSo)> = kq.iter().enumerate()
        .filter_map(|(j, (d, _))| Some((d.ma, lay(j, nen)?, lay(j, de_xuat)?))).collect();
    md += &bang_so_sanh(&cot);
    println!("{md}");
    if let Ok(p) = std::env::var("TIM_HE_SO_RA") {
        std::fs::write(p, &md).expect("ghi bảng");
    }
}
