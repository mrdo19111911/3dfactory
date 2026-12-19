//! KIỂM ĐỘC LẬP đợt 6 (DA-2.8 nới vùng trộn, DA-2.10 xương sửa đốt ngón) trên dữ liệu giả của `gia.rs`.
//! Hỏi: luật có CHUNG không (phóng cỡ → mọi bề rộng/dải đổi theo tỉ lệ; đổi tên xương ngẫu nhiên vẫn nhận ngón),
//! có panic/NaN ở góc cực đoan không, nới có làm cạnh giãn quá mức không.
//! Chạy: `cargo test -p xuong-phu --release --test kiem_da_2_dot6 -- --nocapture`.

use xuong_kieu::kieu::{lbs, tu_the_khung, BoKhung, NhanVat, TuThe, Vec3, Xuong};
use xuong_phu::chuoi::{ba_loai, khung_goc, them_chuoi};
use xuong_phu::gia::{ban_tay_gia, ong_thu};
use xuong_phu::gia_ong::tu_the_gia;
use xuong_phu::kieu::{nuong, GhiPhu};
use xuong_phu::ngon::{khop_ngon, khop_ngon_voi, them_vao, CauHinhNgon};
use xuong_phu::vung_tron::{noi_tat_ca, noi_tat_ca_voi, CauHinhNoi, KHOA_NOI};

/// Bản sao phóng `s` lần quanh gốc: đỉnh, vị trí khớp nghỉ, độ dài xương.
fn phong(nv: &NhanVat, s: f32) -> NhanVat {
    let mut to = nv.clone();
    to.dinh.iter_mut().for_each(|p| *p *= s);
    let xuong: Vec<Xuong> = to.khung.xuong.iter().map(|x| {
        let mut n = x.nghi;
        n.w_axis = (n.w_axis.truncate() * s).extend(1.0);
        Xuong { nghi: n, dai: x.dai * s, ..x.clone() }
    }).collect();
    to.khung = BoKhung::moi(xuong, to.khung.ten_vrm.clone()).expect("khung phóng");
    to
}

fn ghi(nv: &NhanVat, loai: &str) -> Vec<GhiPhu> {
    GhiPhu::doc_tu(nv).unwrap().into_iter().filter(|g| g.loai == loai).collect()
}

/// LBS của `nv` khi xương `ten` (tên trong khung gốc) xoay `goc` rad quanh x cục bộ.
fn gap(nv: &NhanVat, so_goc: usize, ten: &str, goc: f32) -> Vec<Vec3> {
    let kg = khung_goc(&nv.khung, so_goc);
    let cd = tu_the_gia(&kg, &[(ten, Vec3::new(goc, 0.0, 0.0))]).unwrap();
    let mut tt = TuThe::default();
    tu_the_khung(nv, &nuong(nv, &cd), 0, &mut tt);
    let mut x = Vec::new();
    lbs(nv, &tt, &mut x);
    x
}

/// Tỉ lệ cạnh: (max, min) của |cạnh mới| / |cạnh nghỉ| trên mọi cạnh tam giác.
fn canh(nv: &NhanVat, moi: &[Vec3]) -> (f32, f32) {
    let (mut hi, mut lo) = (0f32, f32::INFINITY);
    for t in &nv.tam {
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let (i, j) = (t[a] as usize, t[b] as usize);
            let r0 = (nv.dinh[i] - nv.dinh[j]).length();
            if r0 > 1e-9 {
                let q = (moi[i] - moi[j]).length() / r0;
                hi = hi.max(q);
                lo = lo.min(q);
            }
        }
    }
    (hi, lo)
}

/// Mô-đun nới: mọi độ dài (dải h, bán kính r, h₁, h₂ ghi ở `bo_sung`) tỉ lệ với cỡ khi phóng s ∈ {0,5; 2}.
#[test]
fn vung_tron_ti_le_theo_co() {
    let co = |nv: &NhanVat| noi_tat_ca(&them_chuoi(nv, &ba_loai()).unwrap(), 1.0).unwrap();
    let goc = ong_thu();
    let ra1 = co(&goc);
    let g1 = &ghi(&ra1, "ban_le")[0];
    let (h1_1, h2_1) = {
        let (a, b) = g1.bo_sung[KHOA_NOI].split_once(',').unwrap();
        (a.parse::<f32>().unwrap(), b.parse::<f32>().unwrap())
    };
    for s in [0.5f32, 2.0] {
        let ra = co(&phong(&goc, s));
        let g = &ghi(&ra, "ban_le")[0];
        let (a, b) = g.bo_sung[KHOA_NOI].split_once(',').unwrap();
        let (h1, h2) = (a.parse::<f32>().unwrap(), b.parse::<f32>().unwrap());
        let rel = |x: f32, y: f32| ((x / s - y) / y).abs();
        println!("s={s}: r/s {:.5} (s=1: {:.5}); rong/s {:.5} ({:.5}); h1/s {:.5} ({h1_1:.5}); h2/s {:.5} ({h2_1:.5})",
                 g.ban_kinh / s, g1.ban_kinh, g.rong / s, g1.rong, h1 / s, h2 / s);
        assert!(rel(g.ban_kinh, g1.ban_kinh) < 5e-3 && rel(g.rong, g1.rong) < 5e-3, "dải/r không tỉ lệ cỡ");
        assert!(rel(h1, h1_1) < 5e-3 && rel(h2, h2_1) < 5e-3, "h1/h2 không tỉ lệ cỡ");
        assert_eq!(ra.khung.so_xuong(), ra1.khung.so_xuong());
    }
}

/// Mọi hệ số (rất nhỏ → rất lớn, riêng dải / riêng vành), mọi cỡ, gối gập 0..2,6 rad: không NaN, Σw = 1,
/// cạnh giãn của bản bật không vượt 1,5 × bản tắt. In bảng cạnh max/min.
#[test]
fn vung_tron_khong_nan_o_goc_cuc_doan() {
    let cau_hinh = [CauHinhNoi::tu_he_so(1e-3), CauHinhNoi::tu_he_so(1.0), CauHinhNoi::tu_he_so(5.0),
                    CauHinhNoi { dai: 1.0, vanh: 0.0 }, CauHinhNoi { dai: 0.0, vanh: 3.0 }, CauHinhNoi::tu_he_so(1e4)];
    for s in [0.25f32, 1.0, 3.0] {
        let nv = them_chuoi(&phong(&ong_thu(), s), &ba_loai()).unwrap();
        let ten = nv.khung.xuong[nv.khung.vi_tri("ong_chan").unwrap()].ten.clone();
        for ch in &cau_hinh {
            let ra = noi_tat_ca_voi(&nv, ch).unwrap();
            let da = ra.da.as_ref().unwrap();
            for v in 0..ra.dinh.len() {
                let t: f32 = da.hang(v).1.iter().sum();
                assert!((t - 1.0).abs() < 1e-4 && da.hang(v).1.iter().all(|w| w.is_finite() && *w >= -1e-7), "Σw {t}");
            }
            for goc in [0.0f32, 0.8, 1.6, 2.4, 2.6] {
                let (a, b) = (gap(&nv, 4, &ten, goc), gap(&ra, 4, &ten, goc));
                assert!(b.iter().all(|p| p.is_finite()), "NaN s={s} {ch:?} góc {goc}");
                let (ca, cb) = (canh(&nv, &a), canh(&ra, &b));
                println!("s={s} {ch:?} góc {goc}: cạnh max/min tắt {:.3}/{:.3} bật {:.3}/{:.3}", ca.0, ca.1, cb.0, cb.1);
                assert!(cb.0 <= ca.0 * 1.5 + 1e-3, "cạnh giãn xấu đi: {} → {}", ca.0, cb.0);
            }
        }
    }
}

/// Tên xương ngẫu nhiên (LCG tất định), bỏ bảng VRM, phóng 0,3 / 3 lần: vẫn đúng 30 khớp (hai tay) / 20 (bỏ gốc);
/// một tay → 15; ống chân → 0.
#[test]
fn ngon_nhan_dien_ten_ngau_nhien_va_co() {
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    for s in [0.3f32, 1.0, 3.0] {
        let nv = phong(&ban_tay_gia(true), s);
        let ten: Vec<String> = (0..nv.khung.so_xuong()).map(|_| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            format!("x{:x}", x >> 20)
        }).collect();
        let xs: Vec<Xuong> = nv.khung.xuong.iter().zip(&ten).map(|(b, t)| Xuong { ten: t.clone(), ..b.clone() }).collect();
        let k = BoKhung::moi(xs, Vec::new()).unwrap();
        println!("s={s}: {} khớp (gốc) / {} (bỏ gốc)", khop_ngon(&k).len(), khop_ngon_voi(&k, false).len());
        assert_eq!((khop_ngon(&k).len(), khop_ngon_voi(&k, false).len()), (30, 20), "s={s}");
    }
    assert_eq!(khop_ngon(&ban_tay_gia(false).khung).len(), 15);
    assert!(khop_ngon(&ong_thu().khung).is_empty());
}

/// Ngón bật trên tay phóng s: dải tỉ lệ cỡ, số xương như nhau, đốt gập 0..2,2 rad không NaN, cạnh không xấu hơn 1,5 ×.
#[test]
fn ngon_ti_le_theo_co_va_khong_nan() {
    let goc = them_chuoi(&ban_tay_gia(true), &ba_loai()).unwrap();
    let ra1 = them_vao(&goc, &CauHinhNgon::KHUYEN_DUNG).unwrap();
    let r1: Vec<(f32, f32)> = ghi(&ra1, "ngon").iter().map(|g| (g.rong, g.ban_kinh)).collect();
    for s in [0.4f32, 2.5] {
        let nv = them_chuoi(&phong(&ban_tay_gia(true), s), &ba_loai()).unwrap();
        let ra = them_vao(&nv, &CauHinhNgon::KHUYEN_DUNG).unwrap();
        assert_eq!(ra.khung.so_xuong(), ra1.khung.so_xuong());
        let rs: Vec<(f32, f32)> = ghi(&ra, "ngon").iter().map(|g| (g.rong, g.ban_kinh)).collect();
        let lech = r1.iter().zip(&rs).map(|(a, b)| ((b.0 / s - a.0) / a.0).abs().max(((b.1 / s - a.1) / a.1).abs()))
            .fold(0f32, f32::max);
        println!("s={s}: lệch tương đối rong, r (so s=1) lớn nhất {lech:.2e} trên {} khớp", rs.len());
        assert!(lech < 1e-2, "dải ngón không tỉ lệ cỡ: {lech}");
        let so_goc = ban_tay_gia(true).khung.so_xuong();
        let kg = khung_goc(&nv.khung, so_goc);
        let dot = kg.xuong[kg.vrm("leftMiddleIntermediate").unwrap()].ten.clone();
        for goc in [0.0f32, 1.0, 2.2] {
            let (a, b) = (gap(&nv, so_goc, &dot, goc), gap(&ra, so_goc, &dot, goc));
            assert!(b.iter().all(|p| p.is_finite()), "NaN s={s} góc {goc}");
            let (ca, cb) = (canh(&nv, &a), canh(&ra, &b));
            println!("s={s} góc {goc}: cạnh max tắt {:.3} bật {:.3}; min {:.3}/{:.3}", ca.0, cb.0, ca.1, cb.1);
            assert!(cb.0 <= ca.0 * 1.5 + 1e-3);
        }
    }
}
