//! Bất biến chống "nổ" (dot_1812d, chia_no): tách tới hết với ngưỡng cạnh + góc.
//! B1 dừng và đo lại không còn vượt; B2 gieo chỉ tam giác cạnh ≥ X, đóng kín bị chặn theo số gieo từng lượt;
//! B3 số tam giác ≤ trước + C × (tách đều vùng vượt ban đầu tới khi cạnh < X); B4 tất định, kín, quấn, `goc`, đồng nhất.
mod chung;
use chung::*;
use glam::Vec3;
use xuong_chia::{lap_bang, so_do_tach, BangChia, ThamSo};

/// Hằng C của B3 (đo trên nhân vật thật: ≤ 3,6; xem `ke_hoach/bao_cao/dot_1812d/chia_no_xong.txt`).
const C_B3: f32 = 4.0;
/// Mỗi lượt: số tam giác bị tách mà không phải gieo ≤ K × số gieo (lỗi cũ: ~500 ×).
const K_DONG: usize = 8;

fn gap_nep() -> Luoi {
    let zig = |x: f32, y: f32| 0.6 * (2.0 * ((3.0 * x).fract() - 0.5).abs()) + 0.2 * (7.0 * x).sin() * (6.0 * y).cos();
    o_vuong(18, zig)
}

fn u_loi() -> Luoi {
    o_vuong(16, |x, y| 0.4 * (-((x - 0.5).powi(2) + (y - 0.4).powi(2)) / 0.02).exp())
}

fn cau_u() -> Luoi {
    let mut l = cau(2);
    l.0.iter_mut().filter(|v| v.z > 0.7).for_each(|v| *v *= 1.3);
    l
}

/// (tên, lưới, góc độ, canh_nho_nhat): các ca tách nhiều lượt.
fn ca() -> Vec<(&'static str, Luoi, f32, f32)> {
    vec![
        ("gap_nep", gap_nep(), 10.0, 0.01),
        ("gap_nep", gap_nep(), 20.0, 0.03),
        ("u_loi", u_loi(), 5.0, 0.004),
        ("u_loi", u_loi(), 15.0, 0.002),
        ("cau_u", cau_u(), 5.0, 0.01),
        ("cau_u", cau_u(), 2.0, 0.02),
    ]
}

fn ts(goc: f32, canh: f32, luot: u8) -> ThamSo {
    ThamSo { goc_do: goc, canh_nho_nhat: canh, so_luot: luot, ..ThamSo::default() }
}

fn dat(l: &Luoi, b: &BangChia) -> Vec<Vec3> {
    let (mut p, mut n) = (Vec::new(), Vec::new());
    b.dat_dinh(&l.0, &vec![Vec3::ZERO; l.0.len()], &mut p, &mut n);
    p
}

fn canh_dai(p: &[Vec3], m: &[u32; 3]) -> f32 {
    let q = m.map(|i| p[i as usize]);
    (0..3).fold(0f32, |a, k| a.max(q[k].distance(q[(k + 1) % 3])))
}

/// Số tam giác thêm nếu tách đều 4 mọi tam giác vượt ban đầu tới khi cạnh dài nhất < 2 × canh_nho_nhat.
fn tach_deu(l: &Luoi, t: &ThamSo) -> f32 {
    let v = so_do_tach(&l.0, &l.1, t).vuot(t);
    (0..l.1.len()).filter(|&i| v[i]).map(|i| {
        let (mut d, mut n) = (canh_dai(&l.0, &l.1[i]), 1f32);
        while d >= 2.0 * t.canh_nho_nhat {
            d *= 0.5;
            n *= 4.0;
        }
        n - 1.0
    }).sum()
}

#[test]
fn b1_b3_dung_va_gioi_han() {
    for (ten, l, g, c) in ca() {
        let t = ts(g, c, 40);
        let b = lap_bang(&l.0, &l.1, &t);
        let con = so_do_tach(&dat(&l, &b), &b.tam, &t).vuot(&t).iter().filter(|&&x| x).count();
        let (them, deu) = (b.tam.len() - l.1.len(), tach_deu(&l, &t));
        eprintln!("{ten} g={g} c={c}: {} -> {} tam giác (tách đều {deu}), còn vượt {con}", l.1.len(), b.tam.len());
        assert!(!b.cham_tran, "{ten} g={g} c={c}: chạm trần");
        assert_eq!(con, 0, "{ten} g={g} c={c}: B1 còn vượt");
        assert!(deu > 0.0 && them as f32 <= C_B3 * deu, "{ten} g={g} c={c}: B3 thêm {them} > {C_B3} × {deu}");
    }
}

/// Lượt k → k+1: tam giác lưới k bị tách (1 → 2 hoặc 4) mà không phải gieo; gieo phải có cạnh dài nhất ≥ X.
#[test]
fn b2_gieo_va_dong_kin_moi_luot() {
    for (ten, l, g, c) in ca() {
        let t = ts(g, c, 1);
        let mut truoc = lap_bang(&l.0, &l.1, &ts(g, c, 0));
        for k in 1..=40u8 {
            let p = dat(&l, &truoc);
            let gieo = so_do_tach(&p, &truoc.tam, &t).vuot(&t);
            let sau = lap_bang(&l.0, &l.1, &ts(g, c, k));
            let (mut j, mut so_gieo, mut dong) = (0usize, 0usize, 0usize);
            for (i, m) in truoc.tam.iter().enumerate() {
                if gieo[i] {
                    so_gieo += 1;
                    assert!(canh_dai(&p, m) >= 2.0 * c, "{ten} lượt {k}: gieo tam giác cạnh < X");
                }
                let con = &sau.tam[j];
                let n = if con == m { 1 } else if con.iter().filter(|&&v| v as usize >= p.len()).count() == 2 { 4 } else { 2 };
                dong += (n > 1 && !gieo[i]) as usize;
                j += n;
            }
            assert_eq!(j, sau.tam.len());
            assert!(dong <= K_DONG * so_gieo, "{ten} g={g} c={c} lượt {k}: đóng kín {dong} > {K_DONG} × gieo {so_gieo}");
            if sau.tam.len() == truoc.tam.len() {
                assert_eq!(so_gieo, 0, "{ten}: dừng mà còn gieo");
                break;
            }
            truoc = sau;
        }
    }
}

#[test]
fn b4_tat_dinh_kin_quan_goc() {
    for (ten, l, g, c) in ca() {
        let t = ts(g, c, 40);
        let (b, b2) = (lap_bang(&l.0, &l.1, &t), lap_bang(&l.0, &l.1, &t));
        assert_eq!(b, b2, "{ten}: không tất định");
        let p = dat(&l, &b);
        let (mot0, _, ba0, lap0) = dem_canh(&l.0, &l.1);
        let (mot, _, ba, lap) = dem_canh(&p, &b.tam);
        assert_eq!((ba, lap), (ba0, lap0), "{ten}: cạnh ≥3 / quấn lặp");
        assert_eq!(mot0 == 0, mot == 0, "{ten}: lưới kín thành hở");
        for (i, m) in b.tam.iter().enumerate() {
            let cha = &l.1[b.goc[i] as usize];
            assert!(m.iter().filter(|&&v| (v as usize) < l.0.len()).all(|v| cha.contains(v)), "{ten}: goc sai");
            assert!(phap(&p, m).dot(phap(&l.0, cha)) > 0.0, "{ten}: tam giác {i} lật chiều");
        }
        assert!(b.goc.windows(2).all(|w| w[0] <= w[1]));
        // không có gì vượt: bảng đồng nhất
        let khong = ts(g, 10.0, 40);
        let b0 = lap_bang(&l.0, &l.1, &khong);
        assert!(b0.khong_chia() && b0.tam == l.1 && !b0.cham_tran, "{ten}: không vượt mà vẫn chia");
    }
}
