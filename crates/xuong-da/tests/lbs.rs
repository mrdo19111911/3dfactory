//! DA-1.2: LBS CSR nhanh so đáp án Python (Antonia 17 tư thế + ống), so bản tham chiếu lõi
//! `xuong_kieu::lbs::lbs_dinh`, và đo thời gian (`do_lbs_antonia`, `#[ignore]`).
//! Đo: `cargo test -p xuong-da --release --test lbs -- --ignored --nocapture`.

mod chung_lbs;

use xuong_da::kieu::*;
use xuong_kieu::kieu::lbs_dinh;

const MAX_M: f64 = 2e-5;
const RMS_M: f64 = 5e-6;

fn gan(da: &Da, ma: &[Mat4], dinh: &[Vec3]) -> Vec<Vec3> {
    let mut g = GanLbs::default();
    g.chuan_bi(&NhanVat { dinh: dinh.to_vec(), da: Some(da.clone()), ..Default::default() });
    let mut ra = vec![Vec3::splat(f32::NAN); dinh.len()];
    g.gan(ma, dinh, &mut ra);
    ra
}

#[test]
fn dap_an_antonia_17_tu_the() {
    let Some(a) = chung_lbs::nap_antonia() else { return };
    assert_eq!((a.dinh.len(), a.tu_the.len()), (36_030, 17));
    let (mut max_all, mut rms_all) = (0f64, 0f64);
    for (tt, ma) in a.tu_the.iter().zip(&a.ma_tran_da) {
        let Some(vang) = chung_lbs::dinh_vang(tt) else { return };
        let (max, rms) = chung_lbs::lech(&gan(&a.da, ma, &a.dinh), &vang);
        println!("lbs_antonia {tt:<16} max {max:.3e} m  rms {rms:.3e} m");
        assert!(max <= MAX_M && rms <= RMS_M, "{tt}: max {max:e}, rms {rms:e}");
        (max_all, rms_all) = (max_all.max(max), rms_all.max(rms));
    }
    println!("DA-1.2 đáp án Antonia: max {max_all:.3e} m, RMS lớn nhất {rms_all:.3e} m (ngưỡng {MAX_M:e} / {RMS_M:e})");
}

#[test]
fn dap_an_ong() {
    let Some(v) = xuong_vang::nap::nap("da", "lbs_ong").unwrap() else { return };
    let u = |k: &str| v.i64(k).unwrap().into_iter().map(|x| x as u32).collect::<Vec<_>>();
    let da = Da { con_tro: u("vao.da.con_tro"), xuong: u("vao.da.xuong"), trong_so: v.f32("vao.da.trong_so").unwrap() };
    let dinh = v.vec3("vao.dinh").unwrap();
    let mut max_all = 0f64;
    for tt in v.chuoi("vao.tu_the.ten").unwrap() {
        let ma = v.mat4(&format!("ra.ma_tran_da.{tt}")).unwrap();
        let f = v.f64(&format!("ra.dinh.{tt}")).unwrap();
        let vang: Vec<[f64; 3]> = f.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
        let (max, rms) = chung_lbs::lech(&gan(&da, &ma, &dinh), &vang);
        assert!(max <= MAX_M && rms <= RMS_M, "ống {tt}: max {max:e}, rms {rms:e}");
        max_all = max_all.max(max);
    }
    println!("DA-1.2 đáp án ống: max {max_all:.3e} m");
}

#[test]
fn trung_tham_chieu_loi() {
    let Some(a) = chung_lbs::nap_antonia() else { return };
    let mut max_all = 0f64;
    for ma in &a.ma_tran_da {
        let mut ref_ = Vec::new();
        lbs_dinh(&a.dinh, &a.da, ma, &mut ref_);
        let moi = gan(&a.da, ma, &a.dinh);
        let max = moi.iter().zip(&ref_).map(|(p, q)| (p.as_dvec3() - q.as_dvec3()).length()).fold(0f64, f64::max);
        max_all = max_all.max(max);
    }
    println!("DA-1.2 lệch lbs_dinh (lõi): {max_all:.3e} m");
    assert!(max_all <= 1e-6, "lệch tham chiếu {max_all:e}");
}

#[test]
fn hang_rong_va_xuong_ngoai_giu_nguyen() {
    let da = Da { con_tro: vec![0, 0, 1, 2], xuong: vec![0, 7], trong_so: vec![1.0, 1.0] };
    let dinh = [Vec3::ONE, Vec3::X, Vec3::Y, Vec3::Z];
    let ma = [Mat4::from_translation(Vec3::new(1.0, 0.0, 0.0))];
    let ra = gan(&da, &ma, &dinh);
    // đỉnh 0: hàng rỗng; 1: dời; 2: xương 7 không có; 3: vượt số hàng của da
    assert_eq!(ra, vec![Vec3::ONE, Vec3::new(2.0, 0.0, 0.0), Vec3::Y, Vec3::Z]);
}

#[test]
#[ignore = "đo thời gian LBS Antonia, chạy tay: --release -- --ignored --nocapture"]
fn do_lbs_antonia() {
    let Some(a) = chung_lbs::nap_antonia() else { return };
    let mut ra = vec![Vec3::ZERO; a.dinh.len()];
    let mut phap = vec![Vec3::ZERO; a.dinh.len()];
    let ke = ke_tam(a.dinh.len(), &a.tam);
    lbs_csr(&a.da, &a.ma_tran_da[0], &a.dinh, &mut ra);
    let so = 2000;
    let t0 = std::time::Instant::now();
    for k in 0..so {
        lbs_csr(&a.da, &a.ma_tran_da[k % a.ma_tran_da.len()], &a.dinh, &mut ra);
    }
    let ms = t0.elapsed().as_secs_f64() * 1e3 / so as f64;
    let t1 = std::time::Instant::now();
    for _ in 0..so {
        phap_tuyen_gather(&ra, &a.tam, &ke, &mut phap);
    }
    let ms_phap = t1.elapsed().as_secs_f64() * 1e3 / so as f64;
    let tong: Vec3 = ra.iter().copied().sum::<Vec3>() + phap.iter().copied().sum::<Vec3>();
    println!(
        "do_lbs_antonia: LBS {ms:.4} ms/khung, pháp tuyến gather {ms_phap:.4} ms/khung, 1 luồng — {} đỉnh, {} tam giác, {} xương/đỉnh tối đa; tổng kiểm {tong}",
        a.dinh.len(),
        a.tam.len(),
        a.da.nhieu_nhat()
    );
    assert!(ms <= 2.0, "LBS {ms} ms/khung > 2 ms");
}
