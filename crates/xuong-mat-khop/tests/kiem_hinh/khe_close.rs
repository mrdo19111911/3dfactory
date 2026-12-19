//! MAT-7.2 mouthClose theo MỨC HÀM (quyết định điều phối 2026-12-12): theo ARKit, mức khép = Close/jaw, khép hẳn khi
//! Close = jaw, Close > jaw kẹp ở khép hẳn. PHIM (`BoTron` có núm dẫn xuất `tron_doi`): CHẤM |khe − nghỉ| ≤ 0,01 × rộng
//! miệng (ngưỡng 7.2) trên đường chéo và trên chéo ở jaw ∈ {0,25; 0,5; 0,75; 1} (`truot_phim`). GAME (52 hình tuyến
//! tính): chỉ in (TỒN 2026-12-12: chéo 0,64/0,89/0,64/0,03 mm). Dưới chéo (Close = jaw/2) và jaw nhỏ 0–0,1: chỉ in.
//! Khe = khoảng cách `moi_tren_giua`–`moi_duoi_giua` như `san_mieng::ngu_canh`.

use xuong_kieu::kieu::Vec3;
use xuong_mat::kieu::NutArkit;
use xuong_mat::nuong::chay_game;
use xuong_mat::san_do::BoDoSan;
use xuong_mat::{BoTron, MatGame};

/// Mức hàm chấm trên đường chéo.
pub const MUC: [f32; 4] = [0.25, 0.5, 0.75, 1.0];

/// Một điểm đo: (jaw, close), khe phim, khe game (mm).
pub struct Diem {
    pub jaw: f32,
    pub close: f32,
    pub phim: f32,
    /// Khe phim theo nghĩa cũ (tắt đổi biến: Close = 1 khép ở mọi jaw), chỉ in so sánh.
    pub phim_cu: f32,
    pub game: f32,
}

/// Các điểm (jaw, close): đường chéo, dưới đường chéo (jaw/2), trên chéo (close > jaw), jaw nhỏ 0–0,1.
pub fn luoi_diem() -> Vec<(f32, f32, &'static str)> {
    let mut v: Vec<_> = MUC.iter().map(|&j| (j, j, "chéo")).collect();
    v.extend(MUC.iter().map(|&j| (j, j * 0.5, "dưới chéo")));
    v.extend([(0.25, 0.5, "trên chéo"), (0.25, 1.0, "trên chéo"), (0.5, 0.75, "trên chéo"), (0.5, 1.0, "trên chéo"), (0.75, 1.0, "trên chéo")]);
    for j in [0.0f32, 0.02, 0.05, 0.1] {
        v.extend([(j, j, "jaw nhỏ chéo"), (j, 1.0, "jaw nhỏ C=1")]);
    }
    v
}

/// Đo khe phim/game ở mọi điểm, in bảng; trả (điểm, nhãn) và rộng miệng (mm) + khe nghỉ (mm).
pub fn do_khe(bo: &BoDoSan, bt: &mut BoTron, g: &MatGame, nen: &[Vec3]) -> (Vec<(Diem, &'static str)>, f32, f32) {
    let (mt, md) = (bo.dinh("moi_tren_giua").expect("mốc") as usize, bo.dinh("moi_duoi_giua").expect("mốc") as usize);
    let khe = |x: &[Vec3]| x[mt].distance(x[md]) * 1e3;
    let (k0, rong) = (khe(nen), bo.kt.rong_mieng * 1e3);
    let (mut a, mut b) = (vec![Vec3::ZERO; nen.len()], vec![Vec3::ZERO; nen.len()]);
    let mut kq = Vec::new();
    println!("khe môi theo mức hàm (mm; khe nghỉ {k0:.3}, ngưỡng |khe − nghỉ| ≤ {:.3}):", 0.01 * rong);
    println!("{:>5} {:>6} {:<14} {:>8} {:>8} {:>8} {:>8} {:>9} {:>9}", "jaw", "close", "miền", "phim cũ", "phim", "game", "lệch", "|phim−nghỉ|", "|game−nghỉ|");
    let doi = bt.doi_bien().to_vec();
    for (j, c, nhan) in luoi_diem() {
        let mut w = [0.0f32; 52];
        w[NutArkit::JawOpen.chi_so()] = j;
        w[NutArkit::MouthClose.chi_so()] = c;
        bt.dat_doi_bien(&[]);
        bt.chay(&w, &mut a).expect("chạy phim cũ");
        let phim_cu = khe(&a);
        bt.dat_doi_bien(&doi);
        bt.chay(&w, &mut a).expect("chạy phim");
        chay_game(g, nen, &w, &mut b).expect("game");
        let d = Diem { jaw: j, close: c, phim: khe(&a), phim_cu, game: khe(&b) };
        println!("{:>5.2} {:>6.2} {:<14} {:>8.3} {:>8.3} {:>8.3} {:>8.3} {:>9.3} {:>9.3}", j, c, nhan, d.phim_cu, d.phim, d.game, d.game - d.phim,
            (d.phim - k0).abs(), (d.game - k0).abs());
        kq.push((d, nhan));
    }
    (kq, rong, k0)
}

/// CHỈ IN (TỒN 2026-12-12): game với mouthClose khớp bình phương nhỏ nhất trên 4 mức đường chéo
/// (`nuong::MUC_CLOSE_CHEO`, `nuong::khop_close`): bảng khe + lệch/kiểm hình học game(j, Close j) vs phim(j, Close 1).
/// Đo lúc đó: chéo 0,47/0,57/0,23/0,36 mm (0,5 vẫn > 0,521) nhưng ở (1, 1) xuyên thêm 31 cặp, lật 6 — nên mặc định
/// nướng giữ khớp cũ (`MUC_CLOSE_CU`). Hình tuyến tính không theo được cung hàm: chéo ≤ ngưỡng ⇔ khép lố ở jaw 1.
pub fn so_khop_cheo(bo: &BoDoSan, bt: &mut BoTron, g: &MatGame, nen: &[Vec3], tam: &[[u32; 3]], la_da: &[bool]) {
    let kh = super::KiemHinh::moi(nen, tam, la_da);
    let (mut a, mut b) = (vec![Vec3::ZERO; nen.len()], vec![Vec3::ZERO; nen.len()]);
    {
        let mut g2 = g.clone();
        g2.hinh[NutArkit::MouthClose.chi_so()] = xuong_mat::nuong::khop_close(bt, g, &xuong_mat::nuong::MUC_CLOSE_CHEO).expect("khớp");
        println!("== THỬ mouthClose game khớp 4 mức chéo, bình phương nhỏ nhất ==");
        let (kq, rong, k0) = do_khe(bo, bt, &g2, nen);
        println!("THỬ chéo: trượt {:?}", truot_khe(&kq, rong, k0));
        for j in MUC {
            let mut w = [0.0f32; 52];
            w[NutArkit::JawOpen.chi_so()] = j;
            w[NutArkit::MouthClose.chi_so()] = 1.0;
            bt.chay(&w, &mut a).expect("phim");
            w[NutArkit::MouthClose.chi_so()] = j;
            chay_game(&g2, nen, &w, &mut b).expect("game");
            let l = a.iter().zip(&b).map(|(x, y)| x.distance(*y)).fold(0.0f32, f32::max) * 1e3;
            println!("THỬ jaw {j}: game(j, Close j) vs phim(j, Close 1) lệch max {l:.3} mm; kiểm hình học {:?}", kh.so("mouthClose", &a, &b));
        }
    }
}

/// PHIM: điểm Close ≥ jaw (`chéo`, `trên chéo`; jaw ∈ {0,25; 0,5; 0,75; 1}) mà |khe phim − nghỉ| > 0,01 × rộng miệng.
pub fn truot_phim(kq: &[(Diem, &str)], rong: f32, k0: f32) -> Vec<String> {
    kq.iter()
        .filter(|(d, nhan)| matches!(*nhan, "chéo" | "trên chéo") && (d.phim - k0).abs() > 0.01 * rong)
        .map(|(d, _)| format!("jaw {} close {}: phim khe {:.3} mm, nghỉ {k0:.3}", d.jaw, d.close, d.phim))
        .collect()
}

/// GAME (chỉ in): điểm đường chéo mà game lệch khe nghỉ quá ngưỡng.
pub fn truot_khe(kq: &[(Diem, &str)], rong: f32, k0: f32) -> Vec<String> {
    kq.iter()
        .filter(|(d, nhan)| *nhan == "chéo" && (d.game - k0).abs() > 0.01 * rong)
        .map(|(d, _)| format!("jaw {} close {}: game khe {:.3} mm, nghỉ {k0:.3}", d.jaw, d.close, d.game))
        .collect()
}
