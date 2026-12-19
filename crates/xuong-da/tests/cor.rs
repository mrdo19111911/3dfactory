//! Test DA-1.6 (áp dụng CoR): ống vặn 180° r/r0 ≥ 0,98; ống gập 120° (không xương phụ) V/V0 ≥ 0,97, lồi ≤ 0,2·r;
//! 1 xương/đỉnh = LBS; nghỉ đứng yên; rơi về LBS đúng chỗ; đa luồng trùng bit; Antonia ≤ 3 ms/khung
//! (`--release -- --ignored --nocapture`). So sánh kèm LBS/DQS được in ra.

mod chung_cor;

use chung_cor::*;
use std::f64::consts::PI;
use std::time::Instant;
use xuong_da::cor::{cor_song_song, GanCor};
use xuong_da::gia::{self, BAN_KINH, CAO, DAI, SO_TANG, SO_VONG};
use xuong_da::kieu::*;
use xuong_kieu::kieu::{DMat4, DQuat, DVec3};

type Ham = fn(&NhanVat, &[Mat4]) -> Vec<Vec3>;

fn cor(nv: &NhanVat, ma: &[Mat4]) -> Vec<Vec3> {
    let tam = tinh_tam_nhanh(nv, SIGMA_MAC_DINH, 4);
    let mut ra = vec![Vec3::ZERO; nv.dinh.len()];
    cor_csr(nv.da.as_ref().unwrap(), &tam, ma, &nv.dinh, &mut ra);
    ra
}
fn lbs(nv: &NhanVat, ma: &[Mat4]) -> Vec<Vec3> {
    let mut ra = vec![Vec3::ZERO; nv.dinh.len()];
    lbs_csr(nv.da.as_ref().unwrap(), ma, &nv.dinh, &mut ra);
    ra
}
fn dqs(nv: &NhanVat, ma: &[Mat4]) -> Vec<Vec3> {
    let mut ra = vec![Vec3::ZERO; nv.dinh.len()];
    dqs_csr(nv.da.as_ref().unwrap(), ma, &nv.dinh, &mut ra);
    ra
}
const CACH: [(&str, Ham); 3] = [("CoR", cor), ("LBS", lbs), ("DQS", dqs)];

/// Ma trận da: xương 0 đứng yên, xương ≥ 1 biến đổi `bd` quanh khớp đầu xương 1.
fn ma_khop(nv: &NhanVat, xoay: DQuat) -> (Vec<Mat4>, DVec3) {
    let j = nv.khung.xuong[1].nghi.w_axis.truncate().as_dvec3();
    let bd = DMat4::from_translation(j) * DMat4::from_quat(xoay) * DMat4::from_translation(-j);
    let tg: Vec<DMat4> = nv.khung.xuong.iter().enumerate().map(|(i, x)| if i == 0 { x.nghi.as_dmat4() } else { bd * x.nghi.as_dmat4() }).collect();
    (gia::ma_tran_da_tu(&nv.khung, &tg), j)
}

/// Bán kính nhỏ nhất / r0 quanh trục ống thẳng (dùng cho vặn).
fn r_min(ra: &[Vec3]) -> f32 {
    ra.iter().map(|p| Vec3::new(0.0, p.y - CAO, p.z).length() / BAN_KINH).fold(f32::INFINITY, f32::min)
}

/// Thể tích ống kín (thân + 2 nắp quạt về trọng tâm vòng đầu/cuối), công thức phân kỳ.
fn the_tich(p: &[Vec3]) -> f64 {
    let d = |i: usize| p[i].as_dvec3();
    let mut v = 0.0;
    let mut tg = |a: DVec3, b: DVec3, c: DVec3| v += a.dot(b.cross(c)) / 6.0;
    for t in gia::tam_ong() {
        tg(d(t[0] as usize), d(t[1] as usize), d(t[2] as usize));
    }
    for (tang, chieu) in [(0usize, true), (SO_TANG - 1, false)] {
        let id = |j: usize| tang * SO_VONG + j % SO_VONG;
        let c: DVec3 = (0..SO_VONG).map(|j| d(id(j))).sum::<DVec3>() / SO_VONG as f64;
        for j in 0..SO_VONG {
            let (a, b) = if chieu { (d(id(j + 1)), d(id(j))) } else { (d(id(j)), d(id(j + 1))) };
            tg(c, a, b);
        }
    }
    v
}

/// Khoảng cách điểm tới đoạn [a, b].
fn toi_doan(p: DVec3, a: DVec3, b: DVec3) -> f64 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
    (p - (a + ab * t)).length()
}

/// Lồi lớn nhất (m): khoảng cách tới trục gãy (hai đoạn xương sau gập) vượt bán kính.
fn loi(ra: &[Vec3], j: DVec3, xoay: DQuat) -> f64 {
    let (a, b) = (DVec3::new(0.0, CAO as f64, 0.0), j + xoay * DVec3::new(DAI as f64 / 2.0, 0.0, 0.0));
    ra.iter().map(|p| toi_doan(p.as_dvec3(), a, j).min(toi_doan(p.as_dvec3(), j, b)) - BAN_KINH as f64).fold(0.0, f64::max)
}

/// (1) Ống vặn 90/150/180°: CoR giữ bán kính ≥ 0,98 (LBS sụp).
#[test]
fn ong_van_180() {
    let nv = gia::ong_2_xuong();
    for goc in [90.0, 150.0, 180.0] {
        let (ma, _) = ma_khop(&nv, DQuat::from_rotation_x(goc * PI / 180.0));
        let r: Vec<String> = CACH.iter().map(|(t, f)| format!("{t} {:.4}", r_min(&f(&nv, &ma)))).collect();
        println!("vặn {goc}°: r/r0 nhỏ nhất {}", r.join(", "));
        assert!(r_min(&cor(&nv, &ma)) >= 0.98);
    }
}

/// (2) Ống gập 120° quanh khớp (không xương phụ): CoR V/V0 ≥ 0,97, lồi ≤ 0,2·r.
#[test]
fn ong_gap_120() {
    let nv = gia::ong_2_xuong();
    let v0 = the_tich(&nv.dinh);
    for goc in [45.0, 90.0, 120.0] {
        let xoay = DQuat::from_rotation_z(goc * PI / 180.0);
        let (ma, j) = ma_khop(&nv, xoay);
        let mut dong = Vec::new();
        for (t, f) in CACH {
            let ra = f(&nv, &ma);
            let (vv, l) = (the_tich(&ra) / v0, loi(&ra, j, xoay) / BAN_KINH as f64);
            dong.push(format!("{t} V/V0 {vv:.4} lồi {l:.3}·r"));
            if t == "CoR" && goc == 120.0 {
                assert!(vv >= 0.97 && l <= 0.2, "CoR gập 120°: V/V0 {vv}, lồi {l}·r");
            }
        }
        println!("gập {goc}°: {}", dong.join("; "));
    }
}

/// (3) 1 xương/đỉnh: CoR = LBS (≤ 1e-6, thực tế trùng bit); nghỉ đứng yên ≤ 1e-6.
#[test]
fn mot_xuong_bang_lbs_va_nghi() {
    let mut lon = 0f32;
    for n in [1usize, 2, 3] {
        let nv = gia::ong_cung(n);
        for hat in 0..10u64 {
            let ma = gia::ma_tran_da_tu(&nv.khung, &gia::bien_doi_cung(n, hat));
            lon = lon.max(lech(&cor(&nv, &ma), &lbs(&nv, &ma)));
        }
    }
    println!("1 xương/đỉnh |CoR − LBS| = {lon:e} m");
    assert!(lon <= 1e-6);
    for nv in [gia::ong_2_xuong(), gia::ong_3_xuong()] {
        let tg: Vec<DMat4> = nv.khung.xuong.iter().map(|x| x.nghi.as_dmat4()).collect();
        let l = lech(&cor(&nv, &gia::ma_tran_da_tu(&nv.khung, &tg)), &nv.dinh);
        assert!(l <= 1e-6, "nghỉ lệch {l:e}");
    }
}

/// (4) Rơi về LBS: co_tam false / bảng tâm ngắn → LBS từng bit; không ma trận → đứng yên; qua trait = hàm.
#[test]
fn roi_ve_lbs() {
    let nv = gia::ong_3_xuong();
    let ma = gia::ma_tran_da_tu(&nv.khung, &gia::bien_doi_cung(3, 9));
    let da = nv.da.as_ref().unwrap();
    let mut tam = tinh_tam_nhanh(&nv, SIGMA_MAC_DINH, 1);
    tam.co_tam.iter_mut().for_each(|c| *c = false);
    let mut ra = vec![Vec3::ZERO; nv.dinh.len()];
    cor_csr(da, &tam, &ma, &nv.dinh, &mut ra);
    assert_eq!(ra, lbs(&nv, &ma));
    cor_csr(da, &TamXoay::default(), &ma, &nv.dinh, &mut ra);
    assert_eq!(ra, lbs(&nv, &ma));
    cor_csr(da, &tam, &[], &nv.dinh, &mut ra);
    assert_eq!(ra, nv.dinh);
    let mut g = GanCor::default();
    g.chuan_bi(&nv);
    g.gan(&ma, &nv.dinh, &mut ra);
    assert_eq!(ra, cor(&nv, &ma));
    let mut b = tao(CachGan::Cor);
    b.chuan_bi(&nv);
    let mut rb = vec![Vec3::ZERO; nv.dinh.len()];
    b.gan(&ma, &nv.dinh, &mut rb);
    assert_eq!(ra, rb);
}

/// (5) Đa luồng trùng bit bản một luồng (lưới đủ lớn để thật sự chia luồng).
#[test]
fn da_luong_trung_bit() {
    let nv = luoi_ngau(300, 16, 3);
    // Tâm giả (tính tâm thật 90k đỉnh ở debug chậm; bit-trùng không phụ thuộc tâm là gì).
    let tam = TamXoay { tam: nv.dinh.iter().map(|p| *p * 0.9 + Vec3::splat(0.01)).collect(), co_tam: (0..nv.dinh.len()).map(|i| i % 7 != 0).collect() };
    let ma = gia::ma_tran_da_tu(&gia::khung_ong(16), &gia::bien_doi_cung(16, 4));
    let da = nv.da.as_ref().unwrap();
    let mut mot = vec![Vec3::ZERO; nv.dinh.len()];
    cor_csr(da, &tam, &ma, &nv.dinh, &mut mot);
    for sl in [2usize, 3, 8] {
        let mut ra = vec![Vec3::ZERO; nv.dinh.len()];
        cor_song_song(da, &tam, &ma, &nv.dinh, &mut ra, sl);
        assert_eq!(ra, mot, "{sl} luồng");
    }
}

/// (6) Antonia (54 và 174 xương): ms/khung 1 luồng trên 17 tư thế. `--release -- --ignored --nocapture`.
#[test]
#[ignore = "đo ms/khung Antonia 54 và 174 xương, chạy tay: --release -- --ignored --nocapture"]
fn antonia_toc_do() {
    let mut ca = Vec::new();
    if let Some((nv, _, ma)) = antonia_54() {
        ca.push((nv, ma));
    }
    if let Some(a) = antonia_phu() {
        ca.push((a.nv, a.ma_tran_da));
    }
    for (nv, ma) in &ca {
        let tam = tinh_tam_nhanh(nv, SIGMA_MAC_DINH, 8);
        let da = nv.da.as_ref().unwrap();
        let mut ra = vec![Vec3::ZERO; nv.dinh.len()];
        let lap = 20;
        let t = Instant::now();
        for _ in 0..lap {
            for m in ma {
                cor_csr(da, &tam, m, &nv.dinh, &mut ra);
            }
        }
        let ms = t.elapsed().as_secs_f64() * 1e3 / (lap * ma.len()) as f64;
        assert!(ra.iter().all(|p| p.is_finite()));
        println!("{}: CoR {ms:.3} ms/khung (1 luồng)", nv.ten);
        assert!(ms <= 3.0, "{ms} ms/khung");
    }
}
