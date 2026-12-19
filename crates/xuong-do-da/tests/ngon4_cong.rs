//! DA đợt 13: lật do CHÍNH 4 ngón dài (ngón cái nghỉ) — chẩn đoán + đo ứng viên `xuong_phu::ngon::CauHinhNgon2`.
//! Đo bằng ĐÚNG thước cổng (`do_mot_o`, `nguong_o_voi`, `kiem`; LBS, #14, cắt k = 6), không đổi ngưỡng/cách chấm.
//! Chạy: `cargo test -p xuong-do-da --release --test ngon4_cong -- --ignored --nocapture --test-threads=1`.

mod chung_cong;
#[path = "ngon4_cong/chan.rs"]
mod chan;
#[path = "ngon4_cong/cong67.rs"]
mod cong67;
#[path = "nam_tay_cd/ctx.rs"]
mod ctx;
#[path = "nam_tay_cd/pose.rs"]
mod pose;
#[path = "ngon4_cong/quet.rs"]
mod quet;
#[path = "ngon4_cong/quet_ke3.rs"]
mod quet_ke3;
#[path = "ngon4_cong/thu.rs"]
mod thu;

use ctx::Ca;
use xuong_do_da::kieu::CapCong;
use xuong_phu::ngon::ke2::CauHinhKe2;
use xuong_phu::ngon::{them_vao2, them_vao3, CauHinhNgon, CauHinhNgon2, CauHinhNgon3};

/// Chẩn đoán: tam giác lật "chỉ 4 ngón" và "nắm đủ" ở TẮT / KHUYEN_DUNG / GOC_GON / GOC_KE2 (`N4_CHI_TIET=1` in từng tam giác).
#[test]
#[ignore = "chẩn đoán: --release -- --ignored --nocapture"]
fn chan_doan_ngon4() {
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&chung_cong::antonia()).unwrap();
    let ct = std::env::var("N4_CHI_TIET").is_ok();
    let c2 = |n| CauHinhNgon2 { ngon: n, ..Default::default() };
    for (ten, ch) in [("TẮT", c2(CauHinhNgon::default())), ("KHUYEN_DUNG", c2(CauHinhNgon::KHUYEN_DUNG)),
                      ("GOC_GON", c2(CauHinhNgon::GOC_GON)), ("GOC_KE2", CauHinhNgon2::GOC_KE2)] {
        let ca = Ca::moi(&them_vao2(&nvp, &ch).unwrap(), &CauHinhNgon::default());
        for (tt, fn_, fc) in [("chỉ 4 ngón", 1.0, 0.0), ("nắm đủ", 1.0, 1.0)] {
            println!("===== {ten} · {tt}");
            let d = if fc == 1.0 { ca.dang(&ca.tt_nam) } else { ca.dang(&pose::bien_the(&ca, &ca.tt_nam, fn_, fc)) };
            for s in 0..2 {
                chan::chan_doan(&ca, &d, s, ct);
                chan::canh_gian(&ca, &d, s);
            }
        }
        for s in 0..2 {
            println!("===== {ten} · chỉ 4 ngón CÙNG TRỤC (đối chứng)");
            chan::chan_doan(&ca, &ca.dang(&chan::cung_truc(&ca, s)), s, false);
        }
    }
}

/// Danh sách ứng viên: mặc định (GOC_GON, GOC_KE2); `N4_QUET="nền,κ,k_max[,mũ[,mượt[,chỉ_gốc[,dốc[,góc_dốc[,mũ_dốc[,trần_dốc[,mượt_dốc[,lệch_dốc[,cân_lại[,kẽ,trộn_kẽ,nút_kẽ]]]]]]]]]]];..."`
/// (nền 0 = KHUYEN_DUNG, 1 = GOC_GON; kẽ = xương kẽ vòng 6 `ke.rs`).
fn ds_ung_vien() -> Vec<(String, CauHinhNgon3)> {
    let b = |c: CauHinhNgon2| CauHinhNgon3 { ngon2: c, ..Default::default() };
    let mac = || vec![("GOC_GON".into(), b(CauHinhNgon2 { ngon: CauHinhNgon::GOC_GON, ..Default::default() })),
                      ("GOC_KE2".into(), b(CauHinhNgon2::GOC_KE2))];
    if let Some(v) = quet::ds() {
        return v;
    }
    let Ok(s) = std::env::var("N4_QUET") else { return mac() };
    s.split(';').filter(|x| !x.trim().is_empty()).map(|c| {
        let f: Vec<f64> = c.split(',').map(|x| x.trim().parse().expect("số")).collect();
        let mut ngon = if f[0] == 0.0 { CauHinhNgon::KHUYEN_DUNG } else { CauHinhNgon::GOC_GON };
        if f.len() >= 16 {
            (ngon.ke, ngon.ke_tron, ngon.ke_nut) = (f[13] as usize, f[14], f[15] as usize);
        }
        let can_lai = f.get(12).is_some_and(|&x| x != 0.0);
        let ram_lech = f.get(11).copied().unwrap_or(0.0);
        let ram_muot = f.get(10).map_or(0, |&x| x as usize);
        let ram_tran = f.get(9).copied().unwrap_or(0.0);
        let ram_mu = f.get(8).copied().unwrap_or(1.0);
        let ram_goc = f.get(7).copied().unwrap_or(0.0);
        let ram = f.get(6).copied().unwrap_or(0.0);
        let chi_goc = f.get(5).is_some_and(|&x| x != 0.0);
        let (mu, muot) = (f.get(3).copied().unwrap_or(0.0), f.get(4).map_or(0, |&x| x as usize));
        (c.to_string(), b(CauHinhNgon2 { ngon, ke2: CauHinhKe2 { kappa: f[1], k_max: f[2] as usize, mu, muot, chi_goc, ram, ram_goc, ram_mu, ram_tran, ram_muot, ram_lech, can_lai } }))
    }).collect()
}

/// Bảng ca "chỉ 4 ngón" và "nắm đủ" (tư thế cổng): lật thực L/R + 30 ô nắm tay (thước + ngưỡng P cổng).
#[test]
#[ignore = "đo: --release -- --ignored --nocapture"]
fn bang_ngon4() {
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&chung_cong::antonia()).unwrap();
    assert_eq!(them_vao2(&nvp, &CauHinhNgon2::default()).unwrap(), nvp, "tắt phải y nguyên");
    let kh = &nvp.khung;
    for b in 0..kh.so_xuong() {
        let c = xuong_phu::ngon::chuoi_ngon(kh, b);
        for i in 0..c.len() {
            for j in i + 1..c.len() {
                let (p, q) = (kh.dau(c[i][0]), kh.dau(c[j][0]));
                let y = (kh.xuong[c[i][0]].nghi.y_axis + kh.xuong[c[j][0]].nghi.y_axis).truncate().normalize();
                let g = kh.xuong[c[i][0]].nghi.y_axis.truncate().angle_between(kh.xuong[c[j][0]].nghi.y_axis.truncate());
                println!("  cặp {}–{}: |Δc| {:.1} mm · |Δc·ŷ|/|Δc| {:.2} · góc {:.2}", kh.xuong[c[i][0]].ten, kh.xuong[c[j][0]].ten,
                         (q - p).length() * 1e3, (q - p).dot(y).abs() / (q - p).length(), g);
            }
        }
    }
    for (ten, ch) in ds_ung_vien() {
        let nv = them_vao3(&nvp, &ch).unwrap();
        let ca = Ca::moi(&nv, &CauHinhNgon::default());
        for (tt, fn_, fc) in [("chỉ 4 ngón", 1.0, 0.0), ("nắm đủ", 1.0, 1.0)] {
            let d = if fc == 1.0 { ca.dang(&ca.tt_nam) } else { ca.dang(&pose::bien_the(&ca, &ca.tt_nam, fn_, fc)) };
            let lat = [0, 1].map(|s| ca.lat_tam(&d, &ca.tam_tay[s]).len());
            let o = thu::do_nam(&ca, &d);
            println!("[{ten}] {tt}: lật thực T/P {}/{} · {}\n    trượt: {}", lat[0], lat[1], thu::tom(&o), thu::truot(&o));
            if std::env::var("N4_GOC").is_ok() {
                thu::chi_tiet_goc(&ca, &d);
                thu::doi_chung_cung(&ca, &d);
            }
        }
        if std::env::var("N4_MOT").is_ok() {
            for (n, c) in [("chỉ trỏ", vec![2u8]), ("chỉ giữa", vec![3]), ("chỉ nhẫn", vec![4]), ("chỉ út", vec![5]),
                           ("giữa+nhẫn+út", vec![3, 4, 5])] {
                println!("[{ten}] {n}:");
                thu::chi_tiet_goc(&ca, &ca.dang(&thu::chi_chuoi(&ca, &c)));
            }
        }
    }
}

/// Toàn cổng 67 ô P + N: TẮT (mặc định #14), GOC_GON, GOC_KE2; liệt kê ô đạt→trượt và chỉ số tệ hơn > 5 % của GOC_KE2
/// so với GOC_GON và so với TẮT. Khoá: GOC_KE2 không làm ô P/N nào đang đạt ở GOC_GON bị trượt.
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn cong_67() {
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&chung_cong::antonia()).unwrap();
    let gg = them_vao2(&nvp, &CauHinhNgon2 { ngon: CauHinhNgon::GOC_GON, ..Default::default() }).unwrap();
    let k2 = them_vao2(&nvp, &CauHinhNgon2::GOC_KE2).unwrap();
    let ds = [("TẮT", &nvp), ("GOC_GON", &gg), ("GOC_KE2", &k2)];
    let kq: Vec<_> = ds.iter().map(|(_, nv)| [cong67::chay(nv, CapCong::P), cong67::chay(nv, CapCong::N)]).collect();
    for ((ten, _), [p, n]) in ds.iter().zip(&kq) {
        println!("{}", cong67::tom(ten, p, n));
    }
    let mut mat_gg = 0;
    for (moc, i) in [("GOC_GON", 1), ("TẮT", 0)] {
        for (c, cap) in ["P", "N"].iter().enumerate() {
            let (mat, te) = cong67::so(&kq[i][c], &kq[2][c]);
            println!("--- GOC_KE2 so {moc} cổng {cap}: ô đạt→trượt {mat}; chỉ số tệ hơn > 5 %: {}", te.len());
            te.iter().for_each(|s| println!("    {s}"));
            if i == 1 { mat_gg += mat }
        }
    }
    println!("DO ngon4_cong_o_mat_so_goc_gon={mat_gg}");
    assert_eq!(mat_gg, 0, "GOC_KE2 làm ô đang đạt (GOC_GON) bị trượt");
}
