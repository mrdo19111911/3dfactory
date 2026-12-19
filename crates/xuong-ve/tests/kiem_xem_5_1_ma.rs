//! XEM-5.1 (đợt 9, 10): mã sợi 11 bit nhét vào `uv.y` (= vị trí dọc + 2·mã). Phần CPU thuần; phần nhấp nháy dùng GPU (thiếu → bỏ qua).
//! (1) Giải mã `doc = uv.y − 2·floor(uv.y/2)` bằng f32 đúng như shader: lệch vị trí dọc ≤ 1e-3 với mọi mã 0..2047 và mọi điểm sợi;
//!     mã đọc lại đúng 100 %. (2) Mã nằm trong 0..2048, phân bố đều (ô 16 nhóm lệch ≤ 20 %). (3) ĐO ỔN ĐỊNH: mã băm từ VỊ TRÍ gốc sợi
//!     nên khi tóc chuyển động (gốc dời 1 mm) mã đổi hầu hết sợi (ghi số). (4, đợt 10) `luoi_soi_ma` + `ma_tu_dinh_danh`: mã theo DANH TÍNH
//!     → dời sợi mã giữ nguyên; phép thử nhấp nháy GPU (tóc dời 1 mm): mã cấp sẵn so với mã mặc định.
use xuong_ve::kieu::*;
use xuong_ve::ngoai_man::{gpu_chung, ve_ngoai};
use xuong_ve::toc_soi_luoi::{luoi_soi, luoi_soi_ma, ma_soi, ma_tu_dinh_danh, soi_gia};

fn giai_ma(uv_y: f32) -> (f32, f32) {
    // đúng công thức trong toc_soi.wgsl (f32)
    let ma = (uv_y * 0.5).floor();
    (ma, (uv_y - 2.0 * ma).clamp(0.0, 1.0))
}

#[test]
fn giai_ma_uv_y_dung_moi_ma_va_moi_diem() {
    let mut lech_max = 0.0f32;
    for so_diem in [2usize, 3, 16, 33, 64] {
        for ma in 0..2048u32 {
            for j in 0..so_diem {
                let v = j as f32 / (so_diem - 1) as f32 + 2.0 * ma as f32;
                let (m2, d2) = giai_ma(v);
                assert_eq!(m2 as u32, ma, "mã {ma} j {j}/{so_diem}: đọc ra {m2} (uv.y {v})");
                lech_max = lech_max.max((d2 - j as f32 / (so_diem - 1) as f32).abs());
            }
        }
    }
    println!("[kiem_5_1_ma] lệch vị trí dọc lớn nhất sau giải mã: {lech_max:.2e} (trục màu gốc→ngọn 0..1)");
    assert!(lech_max <= 1e-3, "sai vị trí dọc {lech_max}");
}

#[test]
fn luoi_that_giai_ma_dung_va_ma_phan_bo_deu() {
    let so_diem = 16;
    let diem = soi_gia(20_000, so_diem, Vec3::new(0.0, 1.5, 0.0), 0.1, 7);
    let l = luoi_soi(&diem, so_diem, 0.0015);
    let uv = l.uv.as_ref().unwrap();
    let mut dem = [0u32; 16];
    for (i, soi) in diem.chunks_exact(so_diem).enumerate() {
        let ma = ma_soi(soi[0]);
        assert!(ma < 2048);
        dem[(ma / 128) as usize] += 1;
        for j in 0..so_diem {
            let (m2, d) = giai_ma(uv[(i * so_diem + j) * 2].y);
            assert_eq!(m2 as u32, ma);
            assert!((d - j as f32 / (so_diem - 1) as f32).abs() <= 1e-3, "sợi {i} điểm {j}: dọc {d}");
            assert_eq!(uv[(i * so_diem + j) * 2].y, uv[(i * so_diem + j) * 2 + 1].y, "hai mép cùng uv.y");
        }
    }
    let tb = 20_000.0 / 16.0;
    let xau = dem.iter().map(|&c| ((c as f32 - tb) / tb).abs()).fold(0.0, f32::max);
    println!("[kiem_5_1_ma] phân bố mã theo 16 nhóm: {dem:?}; lệch lớn nhất {:.1} %", xau * 100.0);
    assert!(xau < 0.2, "mã phân bố không đều: {dem:?}");
}

#[test]
fn do_on_dinh_ma_khi_goc_soi_dich_chuyen() {
    let so_diem = 16;
    let diem = soi_gia(20_000, so_diem, Vec3::new(0.0, 1.5, 0.0), 0.1, 7);
    for dich in [Vec3::new(1e-3, 0.0, 0.0), Vec3::new(0.0, 1e-5, 0.0), Vec3::new(0.0, 0.0, 1e-7)] {
        let giu = diem.chunks_exact(so_diem).filter(|s| ma_soi(s[0]) == ma_soi(s[0] + dich)).count();
        println!("[kiem_5_1_ma] gốc dời {dich:?}: {} / 20000 sợi giữ mã ({:.1} %)", giu, giu as f32 / 200.0);
    }
    // đảo thứ tự sợi không đổi mã (tính chất tác giả khai)
    let a: Vec<u32> = diem.chunks_exact(so_diem).map(|s| ma_soi(s[0])).collect();
    let mut b: Vec<u32> = diem.chunks_exact(so_diem).rev().map(|s| ma_soi(s[0])).collect();
    b.reverse();
    assert_eq!(a, b);
}

fn ma_uv(l: &LuoiVe) -> Vec<u32> {
    l.uv.as_ref().unwrap().iter().map(|u| (u.y * 0.5).floor() as u32).collect()
}

#[test]
fn ma_dinh_danh_giu_nguyen_khi_soi_doi_con_ma_mac_dinh_doi() {
    let so_diem = 16;
    let diem = soi_gia(20_000, so_diem, Vec3::new(0.0, 1.5, 0.0), 0.1, 7);
    let doi: Vec<Vec3> = diem.iter().map(|p| *p + Vec3::new(1e-3, 0.0, 0.0)).collect();
    let ma: Vec<u32> = (0..20_000).map(ma_tu_dinh_danh).collect();
    let (a, b) = (luoi_soi_ma(&diem, so_diem, 0.0015, &ma), luoi_soi_ma(&doi, so_diem, 0.0015, &ma));
    assert_eq!(ma_uv(&a), ma_uv(&b), "mã cấp sẵn phải giữ khi sợi dời");
    assert!(ma_uv(&a).iter().step_by(2 * so_diem).zip(&ma).all(|(g, m)| g == m), "mã trên lưới != mã cấp");
    let (c, d) = (luoi_soi(&diem, so_diem, 0.0015), luoi_soi(&doi, so_diem, 0.0015));
    let doi_ma = ma_uv(&c).iter().zip(ma_uv(&d)).filter(|(x, y)| *x != y).count() as f32 / c.vi_tri.len() as f32;
    println!("[dot10_ma] dời 1 mm: mã mặc định đổi {:.1} % đỉnh; mã danh tính 0 %", doi_ma * 100.0);
    assert!(doi_ma > 0.5, "mã mặc định lẽ ra đổi nhiều khi dời 1 mm (xác nhận phép thử có nghĩa)");
    // slice ngắn: sợi thiếu rơi về mã mặc định; mã lớn bị cắt 11 bit
    let ngan = luoi_soi_ma(&diem, so_diem, 0.0015, &[5000]);
    assert_eq!(ma_uv(&ngan)[0], 5000 & 2047);
    assert_eq!(&ma_uv(&ngan)[2 * so_diem..], &ma_uv(&c)[2 * so_diem..]);
    // phân bố mã theo danh tính: 16 nhóm đều, đủ phân biệt (≥ 95 % trong 2048 giá trị có mặt)
    let mut dem = [0u32; 16];
    let mut co = vec![false; 2048];
    for &m in &ma {
        assert!(m < 2048);
        dem[(m / 128) as usize] += 1;
        co[m as usize] = true;
    }
    let tb = 20_000.0 / 16.0;
    let xau = dem.iter().map(|&c| ((c as f32 - tb) / tb).abs()).fold(0.0, f32::max);
    println!("[dot10_ma] mã danh tính: lệch nhóm lớn nhất {:.1} %, {} / 2048 giá trị có mặt", xau * 100.0, co.iter().filter(|c| **c).count());
    assert!(xau < 0.2 && co.iter().filter(|c| **c).count() > 2048 * 95 / 100);
    assert_eq!(ma_tu_dinh_danh(12345), ma_tu_dinh_danh(12345));
    // id kề nhau không cho mã kề nhau (không tương quan)
    let ke = (1..20_000u32).filter(|&i| ma_tu_dinh_danh(i).abs_diff(ma_tu_dinh_danh(i - 1)) < 32).count();
    assert!(ke < 20_000 / 10, "id kề nhau cho mã gần nhau: {ke}");
}

const TAM: Vec3 = Vec3::new(0.0, 1.5, 0.0);

struct Soi {
    luoi: LuoiVe,
    vat: Vec<VatVe>,
}

impl UngDung for Soi {
    fn giao_dien(&mut self, _ctx: &egui::Context) {}
    fn khung(&mut self, _dt: f32, bv: &mut dyn BoVe) -> Canh<'_> {
        if self.vat.is_empty() {
            let vl = VatLieu::Toc(VlToc { mau: [0.16, 0.09, 0.05], anh_alpha: Some(ANH_SOI), lech_bong: [0.1, -0.15], nham: 0.35, ..VlToc::default() });
            self.vat.push(VatVe { luoi: bv.tai_luoi(&self.luoi), vat_lieu: vl, hien: true, ma_chon: 0 });
        }
        let den = Box::leak(Box::new(vec![Den { huong: Vec3::new(-0.4, -0.5, -0.8).normalize(), mau: [1.0, 0.95, 0.88], cuong_do: 2.2, bong: false, diem: None, ..Den::default() }]));
        let hop = (TAM - Vec3::new(0.3, 0.4, 0.3), TAM + Vec3::new(0.3, 0.15, 0.3));
        Canh { vat: &self.vat, den, nen: Nen::DaiMau([0.12, 0.13, 0.16], [0.03, 0.03, 0.04]), hop, ..Default::default() }
    }
    fn tieu_de(&self) -> String {
        "nhấp nháy mã".into()
    }
}

/// Tổng |Δ sáng| theo ô 16×16 giữa hai ảnh / tổng sáng thêm (so với nền) của ảnh a.
fn lech_o(a: &AnhRgba8, b: &AnhRgba8, nen: &AnhRgba8) -> f64 {
    let (w, h) = (a.rong as usize, a.cao as usize);
    let o = |x: &AnhRgba8, bx: usize, by: usize| -> f64 {
        let mut t = 0.0;
        for y in by * 16..((by + 1) * 16).min(h) {
            for xx in bx * 16..((bx + 1) * 16).min(w) {
                let i = (y * w + xx) * 4;
                t += (0..3).map(|k| x.dl[i + k] as f64 - nen.dl[i + k] as f64).sum::<f64>();
            }
        }
        t
    };
    let (mut d, mut s) = (0.0, 0.0);
    for by in 0..h.div_ceil(16) {
        for bx in 0..w.div_ceil(16) {
            let (u, v) = (o(a, bx, by), o(b, bx, by));
            d += (u - v).abs();
            s += u.abs();
        }
    }
    d / s.max(1.0)
}

#[test]
fn nhap_nhay_khi_toc_doi_1_mm_ma_cap_san_so_voi_mac_dinh() {
    if gpu_chung().is_err() {
        return println!("BỎ QUA: không có GPU");
    }
    let so_diem = 16;
    let diem = soi_gia(20_000, so_diem, TAM, 0.09, 31);
    let ma: Vec<u32> = (0..20_000).map(ma_tu_dinh_danh).collect();
    let (w, h) = (640, 400);
    for (be, kc) in [(0.0015f32, 1.0f32), (0.0003, 2.2)] {
        let mut m = MayQuay::default();
        (m.tam, m.huong, m.nghieng, m.khoang_cach, m.ban_kinh) = (Vec3::new(0.0, 1.42, 0.0), 0.5, 0.1, kc, 0.35);
        let ve = |d: &[Vec3], ma: &[u32]| ve_ngoai(&mut Soi { luoi: luoi_soi_ma(d, so_diem, be, ma), vat: Vec::new() }, w, h, &m, 0.0).unwrap();
        let nen = ve(&[], &[]);
        let doi: Vec<Vec3> = diem.iter().map(|p| *p + Vec3::new(1e-3, 0.0, 0.0)).collect();
        let (g0, g1) = (ve(&diem, &ma), ve(&doi, &ma));
        let (m0, m1) = (ve(&diem, &[]), ve(&doi, &[]));
        let (lo_g, lo_m) = (lech_o(&g0, &g1, &nen), lech_o(&m0, &m1, &nen));
        println!("[dot10_ma] bề rộng {be}, máy {kc} m, tóc dời 1 mm: mã cấp sẵn đổi {:.1} %, mã mặc định đổi {:.1} % (độ sáng theo ô 16×16)", lo_g * 100.0, lo_m * 100.0);
        assert!(lo_g < 0.25, "mã cấp sẵn mà dời 1 mm vẫn nhấp nháy {:.0} %", lo_g * 100.0);
        assert!(lo_g <= lo_m + 1e-9, "mã cấp sẵn không tốt hơn mặc định: {lo_g} > {lo_m}");
    }
}

#[test]
fn kho_anh_tu_choi_anh_soi_khong_doi_trang_thai_va_nhan_id_ke_ben() {
    let Ok(gpu) = gpu_chung() else { return println!("BỎ QUA: không có GPU") };
    let mut kho = xuong_ve::kho_anh::KhoAnh::moi(&gpu.may, &gpu.hang);
    let a = xuong_anh::gia::nhieu(8, 8, 1);
    let he = kho.the_he();
    assert!(kho.tai(ANH_SOI, &a).is_err());
    assert!(kho.lay(ANH_SOI).is_none() && kho.so_anh() == 0 && kho.the_he() == he, "Err mà kho vẫn đổi");
    assert!(kho.tai(ANH_SOI - 1, &a).is_ok() && kho.lay(ANH_SOI - 1).is_some());
    assert!(kho.tai(ANH_SOI, &a).is_err() && kho.so_anh() == 1);
}
