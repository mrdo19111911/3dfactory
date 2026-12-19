//! Kiểm `gan_mat_game` + `lai_xuong_mat` trên nhân vật THẬT (gọi từ `mat_game_that::nguon_that_antonia`, dùng chung
//! một lần dựng `MatGame`): w = 0 trùng `nen`; núm không xương trùng `chay_game`; núm có xương (jaw*, eyeLook*): đo
//! lệch đường app (`lbs`, hình TRƯỚC da) với `chay_game` (hình SAU da) — chỉ in.

use xuong_kieu::kieu::{lbs, NhanVat, TuThe, Vec3};
use xuong_mat::kieu::{NutArkit, TrongNut};
use xuong_mat::nuong_game::{chay_game, kiem_game};
use xuong_mat::MatGame;
use xuong_mat_khop::{gan_mat_game, lai_xuong_mat};

fn lech(a: &[Vec3], b: &[Vec3]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x.distance(*y)).fold(0.0, f32::max)
}

pub fn kiem(nv0: &NhanVat, g: &MatGame, nen: &[Vec3]) {
    let mut nv = nv0.clone();
    let (n, so_truoc, so_hinh) = (nen.len(), nv.khung.so_xuong(), nv.hinh.len());
    let so = gan_mat_game(&mut nv, g, nen).expect("gan_mat_game");
    assert_eq!(so, so_truoc);
    assert_eq!(nv.khung.so_xuong(), so + g.xuong.len());
    let mut ten: Vec<&str> = nv.khung.xuong.iter().map(|x| x.ten.as_str()).collect();
    ten.sort_unstable();
    ten.dedup();
    assert_eq!(ten.len(), nv.khung.so_xuong(), "tên xương trùng");
    assert!(nv.khung.xuong.iter().enumerate().all(|(i, x)| x.cha.is_none_or(|c| c < i)), "cha phải đứng trước con");
    let da = nv.da.as_ref().expect("da");
    da.kiem(n, nv.khung.so_xuong()).expect("da sau trộn: Σw = 1 từng hàng");
    kiem_game(g, n).expect("kiem_game");
    nv.kiem().expect("nv.kiem");
    let thay = g.hinh.iter().filter(|h| nv0.vi_tri_hinh(&h.ten).is_some()).count();
    println!("DO gan_mat_game: xương {so} + {} = {}; hình {so_hinh} → {} (thay {thay}); da {} hàng, nhiều nhất {} xương/đỉnh",
        g.xuong.len(), nv.khung.so_xuong(), nv.hinh.len(), da.so_dinh(), da.nhieu_nhat());
    let nghi = nv.tu_the_nghi();
    let chi = |k: NutArkit| nv.vi_tri_hinh(k.ten()).expect("hình ARKit");
    let app = |w: &TrongNut, out: &mut Vec<Vec3>| {
        let mut tt: TuThe = nghi.clone();
        lai_xuong_mat(g, &nv.khung, w, so, &mut tt).expect("lai_xuong_mat");
        NutArkit::tat_ca().for_each(|k| tt.hinh[chi(k)] = w[k.chi_so()]);
        lbs(&nv, &tt, out);
    };
    let (mut a, mut b) = (Vec::new(), vec![Vec3::ZERO; n]);
    app(&[0.0; 52], &mut a);
    let l0 = lech(&a, nen);
    println!("DO gan_w0_lech_nen_m={l0:.3e}");
    assert!(l0 <= 1e-6, "w = 0 lệch lưới nghỉ {l0} m");
    let (mut l_khong, mut nhom): (f32, Vec<(&str, Vec<f32>)>) = (0.0, vec![("jaw", vec![]), ("eyeLook", vec![])]);
    for k in NutArkit::tat_ca() {
        let mut w = [0.0; 52];
        w[k.chi_so()] = 1.0;
        app(&w, &mut a);
        chay_game(g, nen, &w, &mut b).expect("chay_game");
        if !g.bang.dong.iter().any(|d| d.0 == k) {
            l_khong = l_khong.max(lech(&a, &b));
            continue;
        }
        let d: Vec<f32> = a.iter().zip(&b).map(|(x, y)| x.distance(*y) * 1e3).collect();
        assert!(d.iter().all(|x| x.is_finite()), "{}: lệch không hữu hạn", k.ten());
        let mut co: Vec<f32> = d.into_iter().filter(|&x| x > 1e-4).collect();
        co.sort_by(f32::total_cmp);
        let (lon, giua) = (co.last().copied().unwrap_or(0.0), co.get(co.len() / 2).copied().unwrap_or(0.0));
        println!("DO gan_nut_xuong {}: lớn nhất {lon:.3} mm, trung vị {giua:.3} mm trên {} đỉnh lệch > 1e-4 mm", k.ten(), co.len());
        if let Some(x) = nhom.iter_mut().find(|x| k.ten().starts_with(x.0)) {
            x.1.extend(co);
        }
    }
    for (ten, mut v) in nhom {
        v.sort_by(f32::total_cmp);
        println!("DO gan_nhom_{ten}: lớn nhất {:.3} mm, trung vị {:.3} mm ({} mẫu đỉnh-núm)",
            v.last().copied().unwrap_or(0.0), v.get(v.len() / 2).copied().unwrap_or(0.0), v.len());
    }
    println!("DO gan_nut_khong_xuong_lech_m={l_khong:.3e}");
    assert!(l_khong <= 1e-6, "núm không xương lệch chay_game {l_khong} m");
}
