//! G-5b: `can_dau_mau` trên dữ liệu GIẢ. Đầu mẫu = elip có mũi (đơn vị "dm" như MakeHuman); thân đích = đầu mẫu
//! qua phép co + dời đã biết (m). (i) `ma_tran_dau_mau` tìm lại phép đó; (ii) TÁI HIỆN lỗi cũ: tóc không phải mũ
//! kín (dải thẻ + búi cao) — đường cũ `can_vao_than` co sai > 30 %, đường đầu mẫu đúng trong 2 %.
use xuong_toc::can_dau::ThamSoCan;
use xuong_toc::can_dau_mau::{dat_theo_dau_mau, ma_tran_dau_mau};
use xuong_toc::kieu::{LuoiToc, Mat4, Vec3};
use xuong_toc::nguon_toc::{ap_ma_tran, can_vao_than};
use xuong_va_cham::kc_hop::KcHop;

/// Phép đã biết: co 0,1 (dm → m) rồi dời.
fn phep_that() -> Mat4 {
    Mat4::from_translation(Vec3::new(0.012, 1.52, -0.008)) * Mat4::from_scale(Vec3::splat(0.1))
}

/// Mặt cầu UV (`vi` vành × `kinh` kinh tuyến) biến thành elip bán trục `r`, tâm `c`; `mui` > 0 thêm mũi phía +z.
fn elip(c: Vec3, r: Vec3, vi: u32, kinh: u32, mui: f32, vl: u32) -> LuoiToc {
    let mut l = LuoiToc::default();
    l.dinh.push(c + Vec3::Y * r.y);
    for i in 1..vi {
        let th = std::f32::consts::PI * i as f32 / vi as f32;
        for j in 0..kinh {
            let ph = std::f32::consts::TAU * j as f32 / kinh as f32;
            let h = Vec3::new(th.sin() * ph.sin(), th.cos(), th.sin() * ph.cos());
            let bu = mui * (-((h - Vec3::new(0.0, -0.2, 1.0)).length_squared() / 0.05)).exp();
            l.dinh.push(c + h * r * (1.0 + bu));
        }
    }
    l.dinh.push(c - Vec3::Y * r.y);
    let (n, k) = (l.dinh.len() as u32 - 1, kinh);
    let o = |i: u32, j: u32| 1 + (i - 1) * k + j % k;
    for j in 0..k {
        l.tam.push([0, o(1, j), o(1, j + 1)]);
        l.tam.push([n, o(vi - 1, j + 1), o(vi - 1, j)]);
        for i in 1..vi - 1 {
            l.tam.push([o(i, j), o(i + 1, j + 1), o(i, j + 1)]);
            l.tam.push([o(i, j), o(i + 1, j), o(i + 1, j + 1)]);
        }
    }
    l.vat_lieu = vec![vl; l.tam.len()];
    l
}

fn dau_mau() -> LuoiToc {
    elip(Vec3::new(0.0, 7.7, 0.5), Vec3::new(0.75, 0.95, 0.9), 40, 64, 0.25, 0)
}

/// Thân đích = đầu mẫu qua `phep_that` (+ hộp đầu, trường kc).
fn than() -> (LuoiToc, (Vec3, Vec3), KcHop) {
    let t = ap_ma_tran(&dau_mau(), phep_that());
    let lo = t.dinh.iter().fold(Vec3::INFINITY, |a, &p| a.min(p));
    let hi = t.dinh.iter().fold(Vec3::NEG_INFINITY, |a, &p| a.max(p));
    let kc = KcHop::moi(&t.dinh, &t.tam, 1e-6);
    (t, (lo, hi), kc)
}

/// Tóc KHÔNG phải mũ kín (hệ đầu mẫu): 6 dải thẻ cách da 0,03 dm chạy từ đỉnh ra sau xuống gáy + búi cầu cao trên đỉnh.
fn toc_khong_mu() -> LuoiToc {
    let (c, r) = (Vec3::new(0.0, 7.7, 0.5), Vec3::new(0.75, 0.95, 0.9));
    let mut l = LuoiToc::default();
    for d in 0..6 {
        let ph = std::f32::consts::PI * (0.7 + 0.12 * d as f32);
        let goc = l.dinh.len() as u32;
        for i in 0..=12 {
            let th = 0.15 + 1.6 * i as f32 / 12.0;
            for b in [-0.08f32, 0.08] {
                let h = Vec3::new(th.sin() * (ph + b).sin(), th.cos(), th.sin() * (ph + b).cos());
                l.dinh.push(c + h * (r + Vec3::splat(0.03)));
            }
        }
        for i in 0..12 {
            let a = goc + 2 * i;
            l.tam.push([a, a + 1, a + 3]);
            l.tam.push([a, a + 3, a + 2]);
        }
    }
    let bui = elip(c + Vec3::new(0.0, 0.95 + 0.35, -0.15), Vec3::splat(0.25), 12, 16, 0.0, 1);
    let n = l.dinh.len() as u32;
    l.dinh.extend(&bui.dinh);
    l.tam.extend(bui.tam.iter().map(|t| t.map(|i| i + n)));
    l.vat_lieu = vec![0; l.tam.len()];
    l
}

fn sai_max(a: &[Vec3], b: &[Vec3]) -> f32 {
    a.iter().zip(b).map(|(p, q)| p.distance(*q)).fold(0.0, f32::max)
}

#[test]
fn tim_lai_phep_da_biet() {
    let (t, hop, kc) = than();
    let (m, kq) = ma_tran_dau_mau(&dau_mau(), hop, &kc);
    let co = m.x_axis.length();
    let dat = ap_ma_tran(&dau_mau(), m);
    // Chỉ xét nửa trên (phần da đầu khớp); sai số đỉnh ≤ 1 mm, hệ số co lệch ≤ 1 %.
    let y0 = phep_that().transform_point3(Vec3::new(0.0, 7.7, 0.0)).y;
    let (a, b): (Vec<Vec3>, Vec<Vec3>) = dat.dinh.iter().zip(&t.dinh).filter(|(_, q)| q.y > y0).map(|(p, q)| (*p, *q)).unzip();
    let sai = sai_max(&a, &b);
    println!("co {co:.5} (thật 0,1), sai đỉnh nửa trên max {:.3} mm, vòng {}, mốc {}", sai * 1e3, kq.so_vong, kq.so_moc);
    assert!((co / 0.1 - 1.0).abs() <= 0.01, "co {co}");
    assert!(sai <= 1e-3, "sai {} mm", sai * 1e3);
}

#[test]
fn toc_khong_mu_dat_dung_cho() {
    let (_, hop, kc) = than();
    let toc = toc_khong_mu();
    let dung = ap_ma_tran(&toc, phep_that());
    let (m, _) = ma_tran_dau_mau(&dau_mau(), hop, &kc);
    let (moi, so) = dat_theo_dau_mau(&toc, m, &kc, 1e-3);
    let (_, m_cu, ..) = can_vao_than(&toc, hop, &kc, 1e-3, &ThamSoCan::default());
    let (co_moi, co_cu) = (m.x_axis.length() / 0.1, m_cu.x_axis.length() / 0.1);
    let sai = sai_max(&moi.dinh, &dung.dinh);
    println!("co mới/thật {co_moi:.4}, co cũ/thật {co_cu:.4}, sai đỉnh mới max {:.2} mm, ngoài da {:.4}", sai * 1e3, so.ngoai_sau);
    assert!((co_cu - 1.0).abs() > 0.3, "đường cũ không tái hiện lỗi: co {co_cu}");
    assert!((co_moi - 1.0).abs() <= 0.02, "đường mới co {co_moi}");
    assert!(sai <= 2e-3, "sai {} mm", sai * 1e3);
}
