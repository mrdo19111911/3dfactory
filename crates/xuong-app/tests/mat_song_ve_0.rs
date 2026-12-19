//! Mắt sống: chớp xong thì giá trị đã gửi phải về đúng 0 (không kẹt ở trọng số dư ≤ ngưỡng).
use xuong_app::ung_dung_mat_song::{can_gui, trong_so};

type W = [(&'static str, f32); 10];

fn dat(chi: [f32; 2]) -> W {
    let mut w = [("", 0.0); 10];
    w[0] = ("eyeBlinkLeft", chi[0]);
    w[1] = ("eyeBlinkRight", chi[1]);
    w
}

/// Chạy vòng gửi như `buoc_mat_song`; trả (số lần chớp kết thúc, số lần gửi cuối ≠ 0).
fn chay(pha: f32, dem: usize, deu: bool) -> (usize, usize) {
    let mut da_gui: W = [("", 0.0); 10];
    let (mut t, mut khung, mut so_chop, mut hong, mut dang_chop, mut yen) = (pha, 0usize, 0, 0, false, 0);
    while t < 20.0 {
        let moi = trong_so(t, true, None);
        if can_gui(&moi, &da_gui) {
            da_gui = moi;
        }
        let that = moi[0].1.max(moi[1].1);
        if that > 0.0 {
            dang_chop = true;
            yen = 0;
        } else if dang_chop {
            yen += 1;
            if yen == 3 {
                so_chop += 1;
                dang_chop = false;
                if da_gui[0].1 != 0.0 || da_gui[1].1 != 0.0 {
                    hong += 1;
                }
            }
        }
        khung += 1;
        // dãy bước không đều tất định: ±20 % theo chu kỳ 7 số
        let le = if deu { 0.0 } else { [0.0, 0.2, -0.15, 0.1, -0.2, 0.05, -0.05][(khung + dem) % 7] };
        t += (1.0 / 55.0) * (1.0 + le);
    }
    (so_chop, hong)
}

#[test]
fn chop_xong_thi_gia_tri_gui_cuoi_bang_0() {
    let (mut tong, mut pha_hong) = (0, 0);
    for k in 0..200 {
        for kieu in [0usize, 3] {
            let (so, hong) = chay(k as f32 / 200.0 / 55.0, k, kieu == 0);
            assert!(so >= 3, "pha {k}: chỉ {so} lần chớp");
            tong += so;
            pha_hong += (hong > 0) as usize;
        }
    }
    eprintln!("pha trượt: {pha_hong}/400 (tổng {tong} lần chớp)");
    assert_eq!(pha_hong, 0, "{pha_hong}/400 pha để mí kẹt");
}

#[test]
fn tat_chop_luc_dang_du_thi_ve_0() {
    assert!(can_gui(&dat([0.0, 0.0]), &dat([0.005, 0.005])));
}

#[test]
fn doi_nho_khac_0_van_cho_nguong() {
    assert!(!can_gui(&dat([0.505, 0.0]), &dat([0.5, 0.0])));
    assert!(!can_gui(&dat([0.005, 0.0]), &dat([0.0, 0.0])));
    assert!(can_gui(&dat([0.52, 0.0]), &dat([0.5, 0.0])));
}
