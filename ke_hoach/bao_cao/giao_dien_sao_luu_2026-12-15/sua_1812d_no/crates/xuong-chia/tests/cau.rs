//! Test 1 (cầu: bán kính, e giảm), 3 (kín mép, chiều quấn), 10 (góc nhỏ nhất khi chia một phần).
mod chung;
use chung::*;
use glam::Vec3;

#[test]
fn t1_cau_ban_kinh_va_e_giam() {
    let l = ico();
    // Lưới vào lồi, quấn ra ngoài.
    assert!(l.1.iter().all(|m| phap(&l.0, m).dot(l.0[m[0] as usize]) > 0.0));
    let mut e_truoc = e_lon_nhat(&l.0, &l.1);
    let mut so_dinh_truoc = 12;
    eprintln!("luot 0: e_max {e_truoc:.5}");
    for luot in 1..=3u8 {
        let (b, p) = chia(&l, &ts(1.0, luot));
        assert_eq!(b.tam.len(), 20 * 4usize.pow(luot as u32), "mỗi lượt chia 4 toàn bộ");
        let lech = |v: &[Vec3]| v.iter().map(|v| (v.length() - 1.0).abs()).fold(0.0, f32::max);
        let (tat_ca, moi_nhat) = (lech(&p[12..]), lech(&p[so_dinh_truoc..]));
        let e = e_lon_nhat(&p, &b.tam);
        eprintln!(
            "luot {luot}: lech_ban_kinh max(moi dinh moi) {tat_ca:.6}, max(dinh cua luot nay) {moi_nhat:.6}, e_max {e:.5}, so_tam {}",
            b.tam.len()
        );
        // Đỉnh lượt sau nội suy giữa đỉnh lượt trước nên lệch bán kính không về 0. Luật bản 2 lọc vòng tam giác
        // theo n_f·n_c > cos 60°: trên khối 20 mặt chỉ giữ 2–4/5 mặt quanh đỉnh ⇒ n̂ nghiêng về cạnh, lệch 6,2% → 7,1% sau 3 lượt (bản 1: 3,2% → 3,5%).
        assert!(tat_ca < 0.075, "lượt {luot}: lệch {tat_ca}");
        assert!(e < e_truoc * 0.5, "lượt {luot}: e {e}");
        e_truoc = e;
        so_dinh_truoc = b.so_dinh();
    }
    // So sánh: trung điểm thẳng lệch bán kính 1 − cos(θ/2) ≈ 0,149 ở lượt đầu.
}

#[test]
fn t3_kin_mep_chieu_quan() {
    // Cầu 80 mặt + một đỉnh đẩy ra: chia một phần, 1→3 lượt.
    let mut l = cau(1);
    l.0[0] *= 1.4;
    for luot in 1..=3u8 {
        let (b, p) = chia(&l, &ts(20.0, luot));
        assert!(!b.khong_chia());
        let (mot, _hai, ba, huong_lap) = dem_canh(&p, &b.tam);
        assert_eq!((mot, ba, huong_lap), (0, 0, 0), "lượt {luot}: mọi cạnh đúng 2 tam giác, quấn nhất quán");
        // Euler của mặt kín giống cầu: V − E + F = 2.
        let f = b.tam.len() as i64;
        assert_eq!(b.so_dinh() as i64 - f * 3 / 2 + f, 2);
        for (i, m) in b.tam.iter().enumerate() {
            let cha = phap(&l.0, &l.1[b.goc[i] as usize]);
            assert!(phap(&p, m).dot(cha) > 0.0, "lượt {luot}: tam giác {i} lật chiều");
        }
        // Tất định và cha đứng trước con.
        assert_eq!(b, xuong_chia::lap_bang(&l.0, &l.1, &ts(20.0, luot)));
        let n = b.so_dinh_goc;
        assert!(b.cha.iter().enumerate().all(|(k, c)| c[0] < n + k as u32 && c[1] < n + k as u32));
        eprintln!("t3 luot {luot}: so_tam {}", b.tam.len());
    }
}

#[test]
fn t10_goc_nho_nhat_chia_mot_phan() {
    let mut l = cau(2);
    for v in l.0.iter_mut().filter(|v| v.z > 0.8) {
        *v *= 1.25;
    }
    let goc_vao = goc_nho_nhat(&l.0, &l.1);
    let mut kq = Vec::new();
    for luot in 1..=3u8 {
        let (b, p) = chia(&l, &ts(10.0, luot));
        let g = goc_nho_nhat(&p, &b.tam);
        kq.push(g);
        eprintln!("t10 luot {luot}: goc_nho_nhat {g:.2} do (vao {goc_vao:.2}), so_tam {}", b.tam.len());
    }
    assert!(kq.iter().all(|&g| g > 15.0), "góc nhỏ nhất {kq:?}");
}

#[test]
fn t1b_dat_dinh_trung_lap_bang() {
    // dat_dinh với cùng vị trí gốc ra đúng từng bit vị trí lap_bang đã dùng; pháp tuyến tô bóng nội suy.
    let l = cau(1);
    let (b, p) = chia(&l, &ts(1.0, 2));
    let (mut p2, mut n2) = (Vec::new(), Vec::new());
    b.dat_dinh(&l.0, &vec![Vec3::Z; l.0.len()], &mut p2, &mut n2);
    assert_eq!(p, p2);
    assert!(n2.iter().all(|n| *n == Vec3::Z));
}
