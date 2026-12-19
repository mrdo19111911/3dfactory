//! DA-2.8 — nới vùng trộn của múi (`vung_tron`), trên ống thử (xoắn → bản lề gối → khớp cầu háng): tắt = y nguyên;
//! nới dải gần 0 tái tạo đúng da cũ (gấp múi khôi phục đúng s); chỉ vành → phép xoay da không đổi (K = 0); nới đủ
//! giữ Σw = 1, vùng múi rộng tới h₂, kẹp theo độ dài xương, xoắn/khớp cầu không đổi, nới hai lần báo lỗi.
//! Số đo cổng (khuỷu/gối 120°): `xuong-do-da/tests/vung_tron_cong.rs`.
//! Chạy: `cargo test -p xuong-phu --release --test vung_tron`.

use std::collections::BTreeMap;

use xuong_kieu::kieu::{lbs, tu_the_khung, Da, NhanVat, TuThe, Vec3};
use xuong_phu::ban_le::doc_truc;
use xuong_phu::chuoi::{ba_loai, khung_goc, them_chuoi};
use xuong_phu::gia::ong_thu;
use xuong_phu::gia_ong::tu_the_gia;
use xuong_phu::kieu::{nuong, GhiPhu, LoiPhu};
use xuong_phu::trong_so::SO_MUI;
use xuong_phu::vung_tron::{nua_dai, noi_tat_ca, noi_tat_ca_voi, phan_vanh, CauHinhNoi, KHOA_NOI, TRAN_DAI};

fn co_phu() -> NhanVat {
    them_chuoi(&ong_thu(), &ba_loai()).expect("thêm xương phụ")
}

fn ghi(nv: &NhanVat, loai: &str) -> GhiPhu {
    GhiPhu::doc_tu(nv).unwrap().into_iter().find(|g| g.loai == loai).expect("có ghi")
}

fn hang(da: &Da, v: usize) -> BTreeMap<u32, f32> {
    let (x, w) = da.hang(v);
    x.iter().copied().zip(w.iter().copied()).collect()
}

/// |t| lớn nhất (dọc trục `duoi`) của đỉnh có trọng số múi của `g`.
fn mep_mui(nv: &NhanVat, g: &GhiPhu) -> f64 {
    let kh = &nv.khung;
    let mui: Vec<u32> = g.ten.iter().map(|t| kh.vi_tri(t).unwrap() as u32).collect();
    let t = doc_truc(kh, &nv.dinh, kh.vi_tri(g.duoi.as_deref().unwrap()).unwrap());
    let da = nv.da.as_ref().unwrap();
    (0..nv.dinh.len()).filter(|&v| da.hang(v).0.iter().any(|c| mui.contains(c))).map(|v| t[v].abs()).fold(0.0, f64::max)
}

/// Đỉnh LBS ở gối gập 1,6 rad, phần đẩy của mọi bảng K = 0 (chỉ còn phép xoay).
fn dinh_gap_khong_day(nv: &NhanVat) -> Vec<Vec3> {
    let mut nv = nv.clone();
    let mut g = GhiPhu::doc_tu(&nv).unwrap();
    g.iter_mut().filter_map(|x| x.bang_k.as_mut()).for_each(|b| b.k.fill(0.0));
    GhiPhu::ghi_vao(&g, &mut nv);
    let cd = tu_the_gia(&khung_goc(&nv.khung, 4), &[("ong_chan", Vec3::new(1.6, 0.0, 0.0))]).unwrap();
    let mut tt = TuThe::default();
    tu_the_khung(&nv, &nuong(&nv, &cd), 0, &mut tt);
    let mut ra = Vec::new();
    lbs(&nv, &tt, &mut ra);
    ra
}

#[test]
fn tat_la_y_nguyen() {
    let nv = co_phu();
    assert_eq!(noi_tat_ca(&nv, 0.0).unwrap(), nv);
    assert_eq!(noi_tat_ca(&nv, -1.0).unwrap(), nv);
    assert_eq!(noi_tat_ca_voi(&nv, &CauHinhNoi::default()).unwrap(), nv);
    let tran = ong_thu(); // không có ghi xương phụ
    assert_eq!(noi_tat_ca(&tran, 1.0).unwrap(), tran);
}

#[test]
fn phan_vanh_lien_tuc() {
    assert_eq!((phan_vanh(0.0, 0.1, 0.15), phan_vanh(-0.1, 0.1, 0.15)), (1.0, 1.0));
    assert!(phan_vanh(0.15, 0.1, 0.15) < 1e-15 && phan_vanh(-0.2, 0.1, 0.15) < 1e-15);
    assert!((phan_vanh(0.125, 0.1, 0.15) - 0.5).abs() < 1e-12);
    assert_eq!(phan_vanh(0.12, 0.1, 0.1), 0.0);
}

#[test]
fn noi_dai_gan_0_tai_tao_da_cu() {
    let nv = co_phu();
    let ra = noi_tat_ca_voi(&nv, &CauHinhNoi { dai: 1e-7, vanh: 0.0 }).unwrap();
    assert!(ghi(&ra, "ban_le").rong > ghi(&nv, "ban_le").rong, "phải đi qua nhánh nới dải");
    assert_eq!(ra.khung, nv.khung, "không vành → không thêm xương");
    let (a, b) = (nv.da.as_ref().unwrap(), ra.da.as_ref().unwrap());
    let mut lech = 0f32;
    for v in 0..nv.dinh.len() {
        let (ha, hb) = (hang(a, v), hang(b, v));
        for c in ha.keys().chain(hb.keys()) {
            lech = lech.max((ha.get(c).unwrap_or(&0.0) - hb.get(c).unwrap_or(&0.0)).abs());
        }
    }
    assert!(lech <= 1e-5, "nới 1e-7·r lệch da {lech}");
}

#[test]
fn chi_vanh_giu_phep_xoay() {
    let nv = co_phu();
    let ra = noi_tat_ca_voi(&nv, &CauHinhNoi { dai: 0.0, vanh: 1.0 }).unwrap();
    assert_eq!(ra.khung.so_xuong(), nv.khung.so_xuong() + 2 * SO_MUI);
    let (a, b) = (dinh_gap_khong_day(&nv), dinh_gap_khong_day(&ra));
    let lech = a.iter().zip(&b).map(|(p, q)| (*p - *q).length()).fold(0.0f32, f32::max);
    assert!(lech <= 1e-5, "K = 0: vành làm đổi phép xoay {lech} m");
}

#[test]
fn noi_mot_ban_kinh() {
    let nv = co_phu();
    let ra = noi_tat_ca(&nv, 1.0).unwrap();
    let (g0, g1) = (ghi(&nv, "ban_le"), ghi(&ra, "ban_le"));
    let kh = &nv.khung;
    let dai = |t: &str| kh.xuong[kh.vi_tri(t).unwrap()].dai as f64;
    let tran = TRAN_DAI * dai(&g0.tren).min(dai(g0.duoi.as_deref().unwrap()));
    let (h0, r) = (g0.rong as f64, g0.ban_kinh as f64);
    let (h1, h2) = nua_dai(kh, &g0, &CauHinhNoi::tu_he_so(1.0)).unwrap();
    assert!((h1 - (h0 + r).min(tran)).abs() < 1e-12 && (h2 - (h1 + r).min(tran)).abs() < 1e-12 && h2 > h0);
    assert_eq!(g1.rong, h1 as f32);
    assert_eq!(g1.bo_sung[KHOA_NOI], format!("{},{}", h1 as f32, h2 as f32));
    assert_eq!(ra.khung.so_xuong(), kh.so_xuong() + 2 * SO_MUI);
    assert_eq!(&g1.ten[..g0.ten.len()], &g0.ten[..]);
    assert_eq!(&g1.he_so[g0.he_so.len()..], &[0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0]);
    let bk = g1.bang_k.as_ref().expect("đo lại bảng K");
    assert!(bk.kiem().is_ok() && bk.k.iter().all(|k| k.abs() <= xuong_phu::can::K_TRAN + 1e-9));
    let khac = |x: &NhanVat| GhiPhu::doc_tu(x).unwrap().into_iter().filter(|g| g.loai != "ban_le").collect::<Vec<_>>();
    assert_eq!(khac(&ra), khac(&nv), "xoắn/khớp cầu không đổi");
    let da = ra.da.as_ref().unwrap();
    for v in 0..ra.dinh.len() {
        let s: f32 = da.hang(v).1.iter().sum();
        assert!((s - 1.0).abs() < 1e-5, "Σw đỉnh {v} = {s}");
    }
    let (m0, m1) = (mep_mui(&nv, &g0), mep_mui(&ra, &g1));
    assert!(m0 <= h0 + 0.01 && m1 > m0 + 0.5 * (h2 - h0) && m1 <= h2 + 0.01, "mép {m0} → {m1}, h₂ {h2}");
    assert_eq!((&ra.dinh, &ra.tam), (&nv.dinh, &nv.tam));
}

#[test]
fn ke_tran_va_noi_hai_lan() {
    let nv = co_phu();
    let ra = noi_tat_ca(&nv, 100.0).unwrap();
    let g = ghi(&ra, "ban_le");
    let kh = &nv.khung;
    let dai = |t: &str| kh.xuong[kh.vi_tri(t).unwrap()].dai as f64;
    let tran = (TRAN_DAI * dai(&g.tren).min(dai(g.duoi.as_deref().unwrap()))) as f32;
    assert_eq!(g.bo_sung[KHOA_NOI], format!("{tran},{tran}"));
    assert!(matches!(noi_tat_ca(&ra, 1.0), Err(LoiPhu::DaCoXuongPhu(_))));
}
