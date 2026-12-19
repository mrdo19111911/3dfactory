//! DA-2.4 — xương xoắn: khung + da trùng golden (≤ 1e-6; so CHÍNH với `phu_*_f32.npz` — đầu vào ép f32), góc vặn mỗi khung ≤ 1e-5 rad, liên tục (unwrap).
//! Da golden là SAU cả chuỗi (xoắn → bản lề → khớp cầu): so trên các đỉnh không dính xương sửa (bản lề/khớp cầu chỉ
//! chia lại trọng số trong vùng của chúng).

mod chung_a;

use chung_a as c;
use xuong_kieu::kieu::{tu_the_khung, ChuyenDong, NhanVat, Quat, TuThe, Vec3};
use xuong_phu::kieu::{LoiPhu, LuatPhu};
use xuong_phu::luat::luat_xoan_mac_dinh;
use xuong_phu::xoan::them_xoan;
use xuong_phu::xoan_tinh::{goc_van, goc_van_chuoi, nghi_mot, nuong_xoan, tinh_xoan};
use xuong_vang::so::so_quat;

const CA: [&str; 4] = ["phu_ong", "phu_vai", "phu_hang", "phu_antonia"];

#[test]
fn khung_da_ghi_trung_golden() {
    for (ca, f32) in CA.iter().flat_map(|c| c::hai_ban(c)) {
        let v = c::nap(&ca);
        let nv = c::nv_goc(&v);
        let (nx, ghi) = them_xoan(&nv, &luat_xoan_mac_dinh(&nv.khung), 3, None).unwrap();
        let kp = c::khung(&v, "ra.khung_phu");
        let bx = nx.khung.so_xuong();
        let (mut ln, mut ld) = (0.0f32, 0.0f32);
        for (a, g) in nx.khung.xuong.iter().zip(&kp.xuong[..bx]) {
            assert_eq!((&a.ten, a.cha, a.lop), (&g.ten, g.cha, g.lop), "{ca}");
            ln = ln.max((a.nghi - g.nghi).abs().to_cols_array().iter().fold(0.0, |m, x| m.max(*x)));
            ld = ld.max((a.dai - g.dai).abs());
        }
        assert!(kp.xuong[bx..].iter().all(|x| x.lop != xuong_kieu::kieu::LopXuong::Xoan), "{ca}: đủ xương xoắn");
        // Ghi so phu_json.
        let mj = c::muc_json(&c::phu_json(&v), "xoan");
        assert_eq!(mj.len(), ghi.len());
        let mut lh = 0.0f64;
        for (g, m) in ghi.iter().zip(&mj) {
            assert_eq!(g.ten, c::mang_json(m, "ten"));
            let h: Vec<f64> = c::mang_json(m, "he_so").iter().map(|x| x.parse().unwrap()).collect();
            lh = g.he_so.iter().zip(&h).fold(lh, |m, (a, b)| m.max((*a as f64 - b).abs()));
        }
        // Da: đỉnh mà golden không dính xương nào ≥ bx (sửa/khớp cầu).
        let gv = c::hang_vang(&v, nv.dinh.len());
        let chon: Vec<bool> = gv.iter().map(|h| h.keys().all(|&x| (x as usize) < bx)).collect();
        let so = chon.iter().filter(|&&b| b).count();
        let da = nx.da.as_ref().unwrap();
        let (lw, khac) = c::so_hang(&c::hang_da(da), &gv, Some(&chon));
        if std::env::var("DO_CHI_TIET").is_ok() {
            // DO_CHI_TIET=1: in đỉnh lệch nhất.
            let hr = c::hang_da(da);
            let (i, d) = (0..hr.len()).filter(|&i| chon[i]).map(|i| (i, hr[i].iter().map(|(k, x)| (x - gv[i][k]).abs()).fold(0.0, f64::max)))
                .max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
            println!("CHI_TIET {ca}: dinh {i} lech {d:e}\n  rust {:?}\n  vang {:?}\n  goc {:?}", hr[i], gv[i], c::hang_da(nv.da.as_ref().unwrap())[i]);
        }
        let co_xoan =(0..da.so_dinh()).filter(|&i| chon[i] && da.hang(i).0.iter().any(|&x| x as usize >= nv.khung.so_xuong())).count();
        println!("DO xoan {ca}: nghi={ln:e} dai={ld:e} he_so={lh:e}; da so {so}/{} dinh ({co_xoan} dinh co xoan): \
                  lech={lw:e} khac_tap={khac}; |Σw-1|={:e}", nv.dinh.len(), c::lech_tong(da));
        // Da: CHÍNH so `<ca>_f32` (Python chạy đầu vào ép f32) ở 1e-6 của 02_da.md. PHỤ so đáp án đầu vào f64 ở 2e-6:
        // NhanVat lưu f32 (ulp đỉnh ≈ 1,2e-7 m ở 1,3 m) mà w dốc 3/L theo t → Antonia lệch 1,01e-6, không phải lỗi
        // thuật toán (kiem/bien_ban/DA-2.4.toml).
        let nguong_da = if f32 { 1e-6 } else { 2e-6 };
        assert!(ln <= 1e-6 && ld <= 1e-6 && lh <= 1e-7 && lw <= nguong_da && khac == 0 && c::lech_tong(da) <= 1e-5,
                "{ca}: nghi {ln:e} dai {ld:e} he_so {lh:e} da {lw:e} (ngưỡng {nguong_da:e}) khac {khac}");
        assert_eq!(nx.dinh, nv.dinh, "lưới nghỉ giữ nguyên");
    }
}

#[test]
fn goc_van_trung_golden() {
    for (ca, _) in CA.iter().flat_map(|c| c::hai_ban(c)) {
        let v = c::nap(&ca);
        let nv = c::nv_goc(&v);
        let (nx, ghi) = them_xoan(&nv, &luat_xoan_mac_dinh(&nv.khung), 3, None).unwrap();
        let kp = c::khung(&v, "ra.khung_phu");
        let (cd, cd_g) = (c::chuyen_dong(&v, "vao"), c::chuyen_dong(&v, "ra"));
        let (b0, bx, bp) = (nv.khung.so_xuong(), nx.khung.so_xuong(), kp.so_xuong());
        let mut ra = ChuyenDong { xoay: vec![Quat::IDENTITY; cd.so_khung * bp], tinh_tien: vec![Vec3::ZERO; cd.so_khung * bp],
                                  so_xuong: bp, ..cd.clone() };
        for g in &ghi {
            nuong_xoan(g, &nv.khung, &kp, &cd, &mut ra);
        }
        let (mut a, mut b, mut tt_max) = (Vec::new(), Vec::new(), 0.0f64);
        let nvp = NhanVat { khung: kp.clone(), ..nx.clone() };
        for f in 0..cd.so_khung {
            a.extend_from_slice(&ra.xoay[ra.o(f, b0)..ra.o(f, bx)]);
            b.extend_from_slice(&cd_g.xoay[cd_g.o(f, b0)..cd_g.o(f, bx)]);
            // 1 khung: TuThe golden, đặt lại xương xoắn về nghỉ rồi tính.
            let mut tg = TuThe::default();
            tu_the_khung(&nvp, &cd_g, f, &mut tg);
            let mut tt = tg.clone();
            (b0..bx).for_each(|j| tt.cuc_bo[j] = nghi_mot(&kp, j));
            ghi.iter().for_each(|g| tinh_xoan(g, &kp, &mut tt).unwrap());
            let kq = so_quat("tinh", &tt.cuc_bo[b0..bx].iter().map(|x| x.r).collect::<Vec<_>>(),
                             &tg.cuc_bo[b0..bx].iter().map(|x| x.r).collect::<Vec<_>>(), 1e-5);
            tt_max = tt_max.max(kq.lech_max);
        }
        let kq = so_quat("nuong", &a, &b, 1e-5);
        println!("DO xoan goc {ca}: nuong lech={:e} rad, tinh 1 khung lech={tt_max:e} rad ({} tu the)", kq.lech_max, cd.so_khung);
        assert!(kq.dat && tt_max <= 1e-5, "{ca}: {}", kq.ghi_chu);
    }
}

#[test]
fn goc_van_lien_tuc() {
    // q = lắc (quanh X) ∘ vặn (quanh Y) θ_f = 0,3·f tới ≈ 5,6 vòng; lật dấu q ở khung lẻ.
    let n = 120;
    let q: Vec<Quat> = (0..n).map(|f| {
        let q = Quat::from_rotation_x(0.4 * (f as f32 * 0.1).sin()) * Quat::from_rotation_y(0.3 * f as f32);
        if f % 2 == 1 { -q } else { q }
    }).collect();
    let g = goc_van_chuoi(&q);
    let l = g.iter().enumerate().map(|(f, &x)| (x as f64 - 0.3 * f as f64).abs()).fold(0.0, f64::max);
    let nhay = g.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0f32, f32::max);
    println!("DO xoan unwrap: lech={l:e} rad, buoc lon nhat={nhay}");
    assert!(l <= 1e-4 && nhay < 0.31);
    assert!((goc_van(-q[5]) - goc_van(q[5])).abs() < 1e-6 && goc_van(Quat::from_rotation_x(std::f32::consts::PI)) == 0.0);
    assert_eq!(goc_van_chuoi(&q[..1]), vec![goc_van(q[0])]);
}

#[test]
fn loi_va_bat_bien() {
    let nv = xuong_phu::gia::ong_thu();
    let l = |t: &str, d: Option<&str>| LuatPhu { loai: "xoan".into(), tren: t.into(), duoi: d.map(Into::into) };
    assert_eq!(them_xoan(&nv, &[l("dui", None), l("dui", None)], 3, None).unwrap_err(), LoiPhu::LuatTrung("dui".into()));
    assert_eq!(them_xoan(&nv, &[l("khong", None)], 3, None).unwrap_err(), LoiPhu::KhongCoXuong("khong".into()));
    let (n2, _) = them_xoan(&nv, &[l("dui", None)], 3, None).unwrap();
    assert_eq!(them_xoan(&n2, &[l("dui", None)], 3, None).unwrap_err(), LoiPhu::DaCoXuongPhu("dui".into()));
    let khong_da = NhanVat { da: None, ..nv.clone() };
    assert_eq!(them_xoan(&khong_da, &[l("dui", None)], 3, None).unwrap_err(), LoiPhu::ThieuDa);
    // k_toi_da = 2: mọi hàng ≤ 2 ô, Σw = 1; thêm vào khung giữ chỉ số xương cũ.
    let (n4, g) = them_xoan(&nv, &[l("dui", None), l("ong_chan", Some("ban_chan"))], 5, Some(2)).unwrap();
    let da = n4.da.as_ref().unwrap();
    assert!(da.nhieu_nhat() <= 2 && c::lech_tong(da) <= 1e-5);
    assert_eq!(n4.khung.so_xuong(), nv.khung.so_xuong() + 10);
    assert_eq!(&n4.khung.xuong[..4], &nv.khung.xuong[..]);
    assert_eq!(g[1].he_so, vec![0.2, 0.4, 0.6, 0.8, 1.0]);
    n4.kiem().unwrap();
}
