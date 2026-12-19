//! Test VAI-2.3 vừa dáng.
//! Giả (chạy thường): áo trụ to 1.3× (theo bán kính, và đều quanh tâm) → kc tới thân 5 ± 1 mm ở MỌI đỉnh;
//! áo trụ nhỏ lọt trong thân → nở ra 5 ± 1 mm; váy Rong không bị bóp; không đổi topology; NaN đếm, không che;
//! lặp lại bit; phần làm trơn giữ trường đều.
//! Thật (`#[ignore]`): mọi bộ kho còn lại sau loại cứng (danh sách CHỈ qua `nap_kho`) trên thân A tư thế nghỉ:
//! ≥ 81 % số bộ xuyên max ≤ 2 mm; ghi `_thu/vua/bang.csv`, `bang_manh.csv`, ảnh 2 góc mỗi bộ. Chạy:
//! `cargo test --offline -p xuong-vai --release --test vua_dang -- --ignored --nocapture`.

mod chung_vua;
use chung_vua::*;
use std::fmt::Write as _;
use std::time::Instant;
use xuong_va_cham::kc_hop::KcHop;
use xuong_va_cham::kc_luoi::KcLuoi;
use xuong_vai::gia::{ao_tru, than_tru, vay_non, TruGiai, R_THAN};
use xuong_vai::kieu::{BoDo, KhoDo, Manh, TruongKc, Vec3};
use xuong_vai::nap_kho::KhoThuMuc;
use xuong_vai::phan_loai_manh::phan_loai_bo;
use xuong_vai::vua_dang::{ti_le_cao, vua_dang, vua_dang_do, ThamSoVua, DUNG_SAI_HAN};
use xuong_vai::vua_dang_tron::{tron_co_neo, KeDinh};

fn bo_mot(m: Manh) -> BoDo {
    BoDo { ten: "gia".into(), nguon: "gia".into(), manh: vec![m], ..Default::default() }
}

/// Áo trụ biến đổi từng đỉnh.
fn ao_bien(f: impl Fn(Vec3) -> Vec3) -> Manh {
    let mut m = ao_tru();
    for p in &mut m.dinh {
        *p = f(*p);
    }
    m
}

/// (kc nhỏ nhất, lớn nhất) theo trụ giải tích, mm.
fn kc_min_max(dinh: &[Vec3]) -> (f32, f32) {
    let t = TruGiai::than();
    dinh.iter().map(|&p| t.kc(p).0 * 1e3).fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), d| (a.min(d), b.max(d)))
}

fn bam_fnv(dinh: &[Vec3]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for p in dinh {
        for x in p.to_array() {
            for b in x.to_bits().to_le_bytes() {
                h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
            }
        }
    }
    h
}

fn kiem_5mm(ten: &str, m: Manh) {
    let t = than_tru();
    let (moi, so) = vua_dang_do(&bo_mot(m.clone()), &t.mac(), &TruGiai::than(), &ThamSoVua::default());
    let (lo, hi) = kc_min_max(&moi.manh[0].dinh);
    println!("{ten}: trước {:.1} mm → sau [{lo:.3}, {hi:.3}] mm; {:?}", so[0].kc_tb_truoc_mm, so[0].xuyen);
    assert!(lo >= 4.0 && hi <= 6.0, "{ten}: kc sau vừa dáng [{lo}, {hi}] mm ngoài 5 ± 1");
    assert_eq!(moi.manh[0].tam, m.tam, "{ten}: đổi topology");
    // Đường mặc định (KcLuoi dựng từ lưới thân trụ), đo bằng trụ giải tích.
    let (lo, hi) = kc_min_max(&vua_dang(&bo_mot(m), &t.mac()).manh[0].dinh);
    println!("{ten} (KcLuoi): [{lo:.3}, {hi:.3}] mm");
    assert!(lo >= 4.0 && hi <= 6.0, "{ten} KcLuoi: [{lo}, {hi}] mm ngoài 5 ± 1");
}

#[test]
fn ao_tru_to_13_ban_kinh_vua_5mm() {
    kiem_5mm("to 1.3× bán kính", ao_bien(|p| Vec3::new(1.3 * p.x, p.y, 1.3 * p.z)));
}

#[test]
fn ao_tru_to_13_deu_vua_5mm() {
    let c = Vec3::new(0.0, 1.2, 0.0);
    kiem_5mm("to 1.3× đều", ao_bien(|p| c + 1.3 * (p - c)));
}

#[test]
fn ao_tru_lot_trong_than_no_ra_5mm() {
    let k = 0.08 / (R_THAN + 0.005);
    kiem_5mm("nhỏ r 8 cm", ao_bien(|p| Vec3::new(k * p.x, p.y, k * p.z)));
}

#[test]
fn vay_rong_khong_bi_bop() {
    let t = than_tru();
    let vay = vay_non();
    let (moi, so) = vua_dang_do(&bo_mot(vay.clone()), &t.mac(), &TruGiai::than(), &ThamSoVua::default());
    let doi = moi.manh[0].dinh.iter().zip(&vay.dinh).map(|(a, b)| (*a - *b).length()).fold(0.0f32, f32::max);
    println!("váy Rong: dời max {:.4} mm, {:?}", doi * 1e3, so[0].xuyen);
    assert!(doi < 5e-4, "váy Rong bị dời {doi} m");
    assert_eq!(so[0].xuyen.so_dinh_xuyen, 0);
}

#[test]
fn nan_dem_khong_che() {
    let mut m = ao_bien(|p| Vec3::new(1.3 * p.x, p.y, 1.3 * p.z));
    m.dinh[100] = Vec3::new(f32::NAN, 1.2, 0.1);
    let t = than_tru();
    let (moi, so) = vua_dang_do(&bo_mot(m), &t.mac(), &TruGiai::than(), &ThamSoVua::default());
    assert!(moi.manh[0].dinh[100].x.is_nan(), "đỉnh NaN phải giữ nguyên");
    assert_eq!(so[0].so_khong_huu_han, 1);
    assert_eq!(so[0].xuyen.so_dinh_khong_huu_han, 1);
    let khac: Vec<Vec3> = moi.manh[0].dinh.iter().enumerate().filter(|(i, _)| *i != 100).map(|(_, p)| *p).collect();
    let (lo, hi) = kc_min_max(&khac);
    assert!(lo >= 4.0 && hi <= 6.0, "đỉnh hữu hạn: [{lo}, {hi}] mm");
}

#[test]
fn lap_lai_bit() {
    let t = than_tru();
    let m = ao_bien(|p| Vec3::new(1.3 * p.x + 0.01 * (7.0 * p.y).sin(), p.y, 1.25 * p.z));
    let a = vua_dang(&bo_mot(m.clone()), &t.mac());
    let b = vua_dang(&bo_mot(m), &t.mac());
    assert_eq!(bam_fnv(&a.manh[0].dinh), bam_fnv(&b.manh[0].dinh));
}

#[test]
fn ti_le_cao_theo_than() {
    let t = than_tru();
    assert_eq!(ti_le_cao(&t.mac(), None), 1.0);
    assert!((ti_le_cao(&t.mac(), Some(1.6)) - 0.5).abs() < 1e-6);
    assert_eq!(ti_le_cao(&t.mac(), Some(f32::NAN)), 1.0);
}

#[test]
fn tron_giu_truong_deu_va_lap_lo() {
    let m = ao_tru();
    let ke = KeDinh::moi(m.dinh.len(), &m.tam);
    assert!(ke.cua(0).windows(2).all(|w| w[0] < w[1]));
    let s0 = vec![0.0123f32; m.dinh.len()];
    let s = tron_co_neo(&s0, &vec![1.0; s0.len()], &ke, 0.2, 50);
    assert!(s.iter().all(|&x| (x - 0.0123).abs() < 1e-7));
    // Một đỉnh không neo được lấp từ láng giềng.
    let mut w = vec![1.0f32; s0.len()];
    w[200] = 0.0;
    let s = tron_co_neo(&s0, &w, &ke, 0.2, 50);
    assert!((s[200] - 0.0123).abs() < 1e-6);
}

/// Đối chiếu KcLuoi (lưới thô) với KcHop trên bộ đã vừa: (số đỉnh xuyên theo KcLuoi, max mm, số đỉnh lệch dấu).
/// In tối đa 3 đỉnh lệch dấu (toạ độ, kc hai phép) để thấy chỗ hai phép khác nhau.
fn doi_chieu_kcluoi(bo: &BoDo, hop: &dyn TruongKc, luoi: &dyn TruongKc) -> (u32, f32, u32) {
    let (mut n, mut m, mut lech) = (0u32, 0.0f32, 0u32);
    for p in bo.manh.iter().flat_map(|m| m.dinh.iter()).filter(|p| p.is_finite()) {
        let (a, b) = (hop.kc(*p).0, luoi.kc(*p).0);
        if b < 0.0 {
            n += 1;
            m = m.max(-b * 1e3);
        }
        if (a < 0.0) != (b < 0.0) {
            if lech < 3 {
                println!("    lệch dấu tại {p:?}: KcHop {:.2} mm, KcLuoi {:.2} mm", a * 1e3, b * 1e3);
            }
            lech += 1;
        }
    }
    (n, m, lech)
}

/// Kho thật trên thân A ở tư thế nghỉ. In/ghi tên từng GLB đã dùng.
#[test]
#[ignore = "kho GLB thật + thân A: chạy --release -- --ignored --nocapture"]
fn that_kho_xuyen_nghi_2mm() {
    let Some(nv) = nap_than_a_bat_buoc() else { return };
    let than = mac(&nv);
    // Chấm bằng KcHop (hàn + vá lỗ + hợp khối: đúng dấu ở khối lồng như nhãn cầu, xem xuong_va_cham::kc_hop);
    // KcLuoi trên lưới thô in kèm để đối chiếu (đỉnh lệch dấu in vị trí).
    let kc = KcHop::moi(&nv.dinh, &nv.tam, DUNG_SAI_HAN);
    let kcl = KcLuoi::moi(&nv.dinh, &nv.tam);
    let goc = thu_muc_kho();
    let kho = KhoThuMuc::mo(&goc, Box::new(glb::DocGlbTho)).expect("mở kho");
    let ten = kho.liet_ke();
    println!("kho {}: {} bộ (đã loại cứng {})", goc.display(), ten.len(), kho.so_bo_loai);
    let cao = cao_nguon(&std::fs::read_to_string(goc.join("_ket_qua.json")).expect("json"), &ten);
    let ra = thu_muc_ra();
    let mut bang = String::from("bo,glb,cao_nguon_m,so_manh,so_dinh,kc_tb_truoc_mm,kc_tb_sau_mm,so_day,so_khe,so_ket,so_dinh_xuyen,xuyen_max_mm,xuyen_kcluoi_dinh,xuyen_kcluoi_max_mm,lech_dau,khong_huu_han,ms,dat,loi\n");
    let mut bang_manh = String::from("bo,manh,loai,so_dinh,kc_tb_truoc_mm,kc_tb_sau_mm,so_day,so_khe,so_ket,so_dinh_xuyen,xuyen_max_mm,khong_huu_han\n");
    let mut dat = 0usize;
    for (t, h) in ten.iter().zip(&cao) {
        let glb = kho.muc.iter().find(|m| &m.ten == t).map(|m| kho.duong_glb(m)).expect("mục kho");
        let glb_ten = glb.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        println!("GLB dùng: {t} ← {}", glb.display());
        let t0 = Instant::now();
        let mut bo = match kho.nap(t) {
            Ok(b) => b,
            Err(e) => {
                println!("  LỖI nạp: {e}");
                let _ = writeln!(bang, "{t},{glb_ten},{h:?},,,,,,,,,,0,\"{}\"", e.replace('"', "'"));
                continue;
            }
        };
        phan_loai_bo(&mut bo, &than, &kc, &[]);
        let (moi, so) = vua_dang_do(&bo, &than, &kc, &ThamSoVua { cao_nguon: *h, ..Default::default() });
        let ms = t0.elapsed().as_secs_f64() * 1e3;
        let so_dinh: u32 = so.iter().map(|s| s.so_dinh).sum();
        let tb = |f: &dyn Fn(&xuong_vai::vua_dang::SoDoVuaManh) -> f32| {
            so.iter().map(|s| f(s) as f64 * s.so_dinh as f64).sum::<f64>() / so_dinh.max(1) as f64
        };
        let xmax = so.iter().map(|s| s.xuyen.xuyen_max_mm).fold(0.0f32, f32::max);
        let hong: u32 = so.iter().map(|s| s.so_khong_huu_han + s.xuyen.so_dinh_khong_huu_han).sum();
        let ok = xmax <= 2.0 && hong == 0;
        dat += ok as usize;
        let (sday, sx): (u32, u32) = so.iter().fold((0, 0), |a, s| (a.0 + s.so_day, a.1 + s.xuyen.so_dinh_xuyen));
        let (skhe, sket): (u32, u32) = so.iter().fold((0, 0), |a, s| (a.0 + s.so_khe, a.1 + s.so_ket));
        let dl = doi_chieu_kcluoi(&moi, &kc, &kcl);
        println!("  {} mảnh, {so_dinh} đỉnh, thoát khe {skhe} (kẹt {sket}), xuyên KcHop {sx} đỉnh max {xmax:.3} mm | KcLuoi {} đỉnh max {:.3} mm, lệch dấu {}, {ms:.0} ms → {}",
            so.len(), dl.0, dl.1, dl.2, if ok { "ĐẠT" } else { "TRƯỢT" });
        let _ = writeln!(bang, "{t},{glb_ten},{h:?},{},{so_dinh},{:.2},{:.2},{sday},{skhe},{sket},{sx},{xmax:.3},{},{:.3},{},{hong},{ms:.0},{},", so.len(),
            tb(&|s| s.kc_tb_truoc_mm), tb(&|s| s.kc_tb_sau_mm), dl.0, dl.1, dl.2, ok as u8);
        for s in &so {
            let _ = writeln!(bang_manh, "{t},\"{}\",{},{},{:.2},{:.2},{},{},{},{},{:.3},{}", s.ten.replace('"', "'"), s.loai.ten(), s.so_dinh,
                s.kc_tb_truoc_mm, s.kc_tb_sau_mm, s.so_day, s.so_khe, s.so_ket, s.xuyen.so_dinh_xuyen, s.xuyen.xuyen_max_mm, s.so_khong_huu_han);
        }
        let luoi: Vec<anh::Luoi> = moi.manh.iter().map(|m| (m.dinh.as_slice(), m.tam.as_slice())).collect();
        anh::ghi_hai_goc(&ra, t, (&nv.dinh, &nv.tam), &luoi).expect("ghi ảnh");
    }
    std::fs::write(ra.join("bang.csv"), bang).expect("ghi bang.csv");
    std::fs::write(ra.join("bang_manh.csv"), bang_manh).expect("ghi bang_manh.csv");
    println!("ĐẠT {dat}/{} bộ (cần ≥ 81 %) → {}", ten.len(), ra.display());
    assert!(!ten.is_empty() && dat * 100 >= 81 * ten.len(), "chỉ {dat}/{} bộ xuyên max ≤ 2 mm", ten.len());
}
