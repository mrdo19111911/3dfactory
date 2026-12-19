//! TOC-3.8: tóc đầu–cuối. Tiêu chí: gia + 1 tóc thật: `dung_toc` < 2 s; mô phỏng < 0.3 ms/khung (MIN
//! của 5 lượt — cũ: trung vị/một lượt → mới: min 5 lượt, người dùng quyết 2026-12-12; bản release, 1 luồng: FK khung gộp + collider ra thế giới + lò xo có pha rộng); ảnh trước/sau 3 tư thế lưu `_thu/toc/`.
//! Tóc thật = 2 tệp đã chốt (zHairezt, CC-BY-4.0) trên thân A; thiếu thân A / tệp tóc → ĐỎ (bỏ qua có chủ ý: XUONG_CHO_THIEU_THAN_A=1). Số ms chỉ chặn ở release.

mod chung_than;
use chung_than::*;
use std::path::PathBuf;
use std::time::Instant;
use xuong_kieu::kieu::bam_f32;
use xuong_toc::dung_toc::dung_toc;
use xuong_toc::gia::*;
use xuong_toc::kieu::*;
use xuong_toc::va_cham_toc::cau_hinh_toc_that;
use xuong_toc::xuat_lo_xo::xuat;
use xuong_va_cham::kc_hop::KcHop;

const SO_KHUNG: usize = 1200;
/// Số lượt đo mô phỏng; chấm theo MIN của các lượt (người dùng quyết 2026-12-12: máy dùng chung, lượt
/// chậm là do tải nền).
const SO_LUOT: usize = 5;

/// Chạy `SO_LUOT` lượt từ cùng trạng thái đầu: trả (min ms/khung, mọi lượt, băm bit); băm bit mọi lượt
/// phải bằng nhau.
fn min_mo_phong(mp: &mut MoPhongToc, a: &TuThe, b: &TuThe) -> (f64, Vec<f64>, u64) {
    let kq: Vec<(f64, u64)> = (0..SO_LUOT).map(|_| do_mo_phong(mp, a, b)).collect();
    assert!(kq.iter().all(|x| x.1 == kq[0].1), "lặp lại từng bit giữa các lượt");
    let ms: Vec<f64> = kq.iter().map(|x| x.0).collect();
    (ms.iter().copied().fold(f64::INFINITY, f64::min), ms, kq[0].1)
}

/// Thân chuyển động qua lại giữa hai tư thế (nội suy TRS cục bộ, chu kỳ 2 s); trả ms/khung trung bình
/// của `MoPhongToc::buoc` và băm bit vị trí cuối.
fn do_mo_phong(mp: &mut MoPhongToc, a: &TuThe, b: &TuThe) -> (f64, u64) {
    let mut tt = a.clone();
    mp.dat_than(a);
    mp.dat_lai();
    let mut t_tong = 0.0f64;
    for f in 0..SO_KHUNG {
        let s = 0.5 - 0.5 * (std::f32::consts::TAU * f as f32 / 120.0).cos();
        for ((o, x), y) in tt.cuc_bo.iter_mut().zip(&a.cuc_bo).zip(&b.cuc_bo) {
            o.r = x.r.slerp(y.r, s);
            o.t = x.t.lerp(y.t, s);
        }
        mp.dat_than(&tt);
        let t0 = Instant::now();
        mp.buoc(DT_CHUAN);
        t_tong += t0.elapsed().as_secs_f64();
    }
    assert_eq!(mp.dem.khong_huu_han, 0);
    let bit: Vec<f32> = mp.mt.iter().flat_map(|m| m.to_cols_array()).collect();
    (t_tong * 1e3 / SO_KHUNG as f64, bam_f32(&bit))
}

/// Lỗi tốc độ (chỉ bản release): dựng ≥ 2 s hoặc mô phỏng (min các lượt) ≥ 0,3 ms/khung.
fn loi_toc_do(t_dung: f64, ms: f64, ten: &str) -> Vec<String> {
    let mut loi = Vec::new();
    if !cfg!(debug_assertions) {
        if !(t_dung < 2.0) {
            loi.push(format!("{ten}: dựng {t_dung} s"));
        }
        if !(ms < 0.3) {
            loi.push(format!("{ten}: {ms} ms/khung"));
        }
    }
    loi
}

#[test]
fn gia_dau_cuoi() {
    let (g, than) = (toc_gia(), than_toc_gia());
    let t0 = Instant::now();
    let kq = dung_toc(&g.luoi, &than.xem(), &cau_hinh_gia());
    let t_dung = t0.elapsed().as_secs_f64();
    let mut mp = MoPhongToc::moi(&xuat(&kq, &than.khung).expect("xuất"), than.khung.so_xuong());
    let a = TuThe { cuc_bo: mp.tu_the.cuc_bo[..3].to_vec(), hinh: vec![] };
    let mut b = a.clone();
    b.cuc_bo[2].r = Quat::from_rotation_y(1.2) * Quat::from_rotation_x(0.6) * b.cuc_bo[2].r;
    let (ms, cac, bam) = min_mo_phong(&mut mp, &a, &b);
    println!("giả: dựng {t_dung:.3} s; mô phỏng min {ms:.4} ms/khung ({SO_LUOT} lượt {cac:.4?}; {} chuỗi; băm {bam:016x})", kq.chuoi.len());
    let loi = loi_toc_do(t_dung, ms, "giả");
    assert!(loi.is_empty(), "{loi:?}");
}

fn thu_muc_anh() -> PathBuf {
    let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("_thu").join("toc");
    std::fs::create_dir_all(&d).expect("tạo _thu/toc");
    d
}

#[test]
fn that_dau_cuoi() {
    let Some(nv) = bat_buoc(nap_than_a(), "không nạp được thân A (nap_than_a)") else { return };
    let da = nv.da.clone().expect("da");
    let kc = KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    let bo6 = xuong_do_da::tu_the_chuan::bo_6_toc(&nv).expect("6 tư thế");
    let ba = ["A", "gio_tay_160", "cui_40_quay_70"];
    // Gom lỗi tốc độ của MỌI tóc rồi mới assert, để tóc sau vẫn được đo khi tóc trước trượt.
    let mut loi = Vec::new();
    for (so, nguon) in NGUON_TOC_DA_CHOT.iter().enumerate() {
        let Some(toc) = bat_buoc(nap_toc(nguon, &nv, &kc), &format!("thiếu tệp tóc {}", nguon.tep)) else { continue };
        let than = ThanToc { dinh: &nv.dinh, tam: &nv.tam, khung: &nv.khung, da: &da, moc: &[] };
        let t0 = Instant::now();
        let mut kq = dung_toc(&toc, &than, &cau_hinh_toc_that());
        let tts: Vec<TuThe> = bo6.iter().map(|t| t.tu_the.clone()).collect();
        xuong_toc::nhuong_tu_the::nhuong_tu_the(&mut kq, &nv.khung, &tts, xuong_toc::va_cham_toc::HO_GOC);
        let t_dung = t0.elapsed().as_secs_f64();
        let mut mp = MoPhongToc::moi(&xuat(&kq, &nv.khung).expect("xuất"), nv.khung.so_xuong());
        // MIN của SO_LUOT lượt (cũ: trung vị → mới: min, người dùng quyết 2026-12-12; ngưỡng giữ nguyên).
        let (ms, cac, bam) = min_mo_phong(&mut mp, &bo6[0].tu_the, &bo6[5].tu_the);
        let (thu, goc) = mp.hinh_moi_khop();
        let so_khop: usize = kq.chuoi.iter().map(|c| c.khop.len()).sum();
        println!("{}: {} đỉnh; dựng {t_dung:.3} s; mô phỏng A↔cúi-quay min {ms:.4} ms/khung (lượt {cac:.4?}; {} chuỗi, {so_khop} khớp, {} collider, {thu:.1}/{goc:.1} hình/khớp, {} ca bất khả; băm {bam:016x})",
            nguon.ten, toc.dinh.len(), kq.chuoi.len(), kq.va_cham.hinh.len(), mp.dem.bat_kha);
        for t in bo6.iter().filter(|t| ba.contains(&t.ten.as_str())) {
            let (than_tt, _) = than_tu_the(&nv, &t.tu_the);
            mp.dat_than(&t.tu_the);
            mp.dat_lai();
            let mut truoc = Vec::new();
            mp.gan_da(&toc.dinh, &kq.da, &mut truoc);
            for _ in 0..120 {
                mp.buoc(DT_CHUAN);
            }
            let mut sau = Vec::new();
            mp.gan_da(&toc.dinh, &kq.da, &mut sau);
            for (ten, ds) in [("truoc", &truoc), ("sau", &sau)] {
                let p = thu_muc_anh().join(format!("toc{so}_{}_{ten}.ppm", t.ten));
                anh::ghi_anh(&p, &than_tt, ds).expect("ghi ảnh");
            }
        }
        loi.extend(loi_toc_do(t_dung, ms, nguon.ten));
    }
    println!("ảnh: {}", thu_muc_anh().display());
    assert!(loi.is_empty(), "{loi:?}");
}
