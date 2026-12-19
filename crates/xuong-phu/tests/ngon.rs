//! DA-2.10 — xương sửa đốt ngón (`ngon`) trên bàn tay giả 2 tay × 15 đốt: nhận diện theo cấu trúc (đổi tên mọi
//! xương, bỏ VRM vẫn ra 30 khớp; ống/không có bàn → 0); tắt = y nguyên; bật: số xương, Σw = 1, lưới không đổi, đỉnh
//! không dính khớp ngón (lòng bàn) giữ nguyên, dải kẹp theo đốt, bảng K trong trần, nghỉ = lưới nghỉ, thêm hai lần
//! báo lỗi; các tuỳ chọn thử (hình, vành, trần giãn) chạy được và giữ các tính chất trên.
//! Số đo cổng (nắm tay): `xuong-do-da/tests/ngon_cong.rs`.
//! Chạy: `cargo test -p xuong-phu --release --test ngon`.

use std::collections::BTreeSet;

use xuong_kieu::kieu::{lbs, tu_the_khung, BoKhung, NhanVat, TuThe, Vec3};
use xuong_phu::chuoi::{ba_loai, khung_goc, mac_dinh, them_chuoi};
use xuong_phu::gia::{ban_tay_gia, ong_thu};
use xuong_phu::gia_ong::tu_the_gia;
use xuong_phu::kieu::{nuong, GhiPhu, LoiPhu, XuongPhu};
use xuong_phu::luat::luat_ngon_mac_dinh;
use xuong_phu::ngon::{khop_ngon, khop_ngon_voi, them_vao, CauHinhNgon, Ngon};
use xuong_phu::trong_so::SO_MUI;

fn cap(l: &[xuong_phu::kieu::LuatPhu]) -> BTreeSet<(String, String)> {
    l.iter().map(|x| (x.tren.clone(), x.duoi.clone().unwrap())).collect()
}

fn co_phu() -> NhanVat {
    them_chuoi(&ban_tay_gia(true), &ba_loai()).expect("thêm xương phụ")
}

#[test]
fn nhan_dien_theo_cau_truc() {
    let nv = ban_tay_gia(true);
    let l = khop_ngon(&nv.khung);
    assert_eq!(l.len(), 30);
    assert_eq!(cap(&l), cap(&luat_ngon_mac_dinh(&nv.khung)), "trùng luật theo tên VRM");
    // Đổi tên mọi xương, bỏ bảng VRM: vẫn 30 khớp, cùng cặp chỉ số.
    let mut x = nv.khung.xuong.clone();
    x.iter_mut().enumerate().for_each(|(i, b)| b.ten = format!("b{i}"));
    let k2 = BoKhung::moi(x, Vec::new()).unwrap();
    let chi_so = |k: &BoKhung, l: &[xuong_phu::kieu::LuatPhu]| -> Vec<(usize, usize)> {
        l.iter().map(|r| (k.vi_tri(&r.tren).unwrap(), k.vi_tri(r.duoi.as_deref().unwrap()).unwrap())).collect()
    };
    assert_eq!(chi_so(&k2, &khop_ngon(&k2)), chi_so(&nv.khung, &l));
    assert!(khop_ngon(&ong_thu().khung).is_empty(), "ống/chân không phải bàn tay");
    assert!(khop_ngon(&co_phu().khung).len() == 30, "xương phụ (lá) không làm hỏng nhận diện");
    let giua = khop_ngon_voi(&nv.khung, false);
    assert!(giua.len() == 20 && cap(&giua).is_subset(&cap(&l)), "bỏ khớp gốc: 2 khớp/ngón");
}

#[test]
fn tat_la_y_nguyen() {
    let nv = co_phu();
    assert_eq!(them_vao(&nv, &CauHinhNgon::default()).unwrap(), nv);
    let (ra, ghi) = Ngon::default().them(&nv, &khop_ngon(&nv.khung)).unwrap();
    assert!(ra == nv && ghi.is_empty());
    let tho = ban_tay_gia(true);
    assert_eq!(them_chuoi(&tho, &mac_dinh()).unwrap(), them_chuoi(&tho, &ba_loai()).unwrap(), "mac_dinh = ba_loai");
}

#[test]
fn bat_them_dung_xuong_va_da() {
    let k = CauHinhNgon::KHUYEN_DUNG;
    for ch in [k, CauHinhNgon::VONG_1, CauHinhNgon { hinh: Some([1.0, 1.0, 0.0]), gian_k: 1.3, ..k },
               CauHinhNgon { tran_dai: 0.3, vanh: 1.0, ..k }, CauHinhNgon { phan_ho: true, ..k }] {
        kiem_bat(&ch);
    }
}

/// Bật `ch` trên tay giả có phụ: số xương, ghi, dải ≤ trần, bảng K trong trần, Σw = 1, đỉnh ngoài khớp giữ nguyên.
fn kiem_bat(ch: &CauHinhNgon) {
    let nv = co_phu();
    let ra = them_vao(&nv, ch).unwrap();
    let so_khop = khop_ngon_voi(&nv.khung, ch.goc).len();
    assert_eq!(so_khop, if ch.goc { 30 } else { 20 }, "gốc = bàn → đốt 1 (10 khớp)");
    let vanh = if ch.vanh > 0.0 { 2 } else { 0 };
    assert_eq!(ra.khung.so_xuong(), nv.khung.so_xuong() + so_khop * (ch.so_vong + vanh) * SO_MUI, "{ch:?}");
    assert_eq!((&ra.dinh, &ra.tam), (&nv.dinh, &nv.tam));
    let ghi = GhiPhu::doc_tu(&ra).unwrap();
    let ngon: Vec<&GhiPhu> = ghi.iter().filter(|g| g.loai == "ngon").collect();
    assert_eq!(ngon.len(), so_khop);
    assert_eq!(&ghi[..ghi.len() - so_khop], &GhiPhu::doc_tu(&nv).unwrap()[..], "ghi cũ giữ nguyên");
    let kh = &nv.khung;
    let dai = |t: &str| kh.xuong[kh.vi_tri(t).unwrap()].dai as f64;
    for g in &ngon {
        let tran = ch.tran_dai * dai(&g.tren).min(dai(g.duoi.as_deref().unwrap()));
        assert!(g.rong as f64 <= tran + 1e-6 && g.rong > 0.0, "{}: dải {} > trần {tran}", g.tren, g.rong);
        let bk = g.bang_k.as_ref().expect("bảng K");
        assert!(bk.kiem().is_ok() && bk.k.iter().all(|k| k.abs() <= xuong_phu::can::K_TRAN + 1e-9));
    }
    let (a, b) = (nv.da.as_ref().unwrap(), ra.da.as_ref().unwrap());
    // Dải hai phía: đỉnh dính đốt trên hoặc dưới của một khớp có thể đổi; đỉnh khác (lòng bàn, thân) giữ nguyên.
    let dot: BTreeSet<u32> = khop_ngon_voi(kh, ch.goc).iter()
        .flat_map(|l| [kh.vi_tri(&l.tren).unwrap() as u32, kh.vi_tri(l.duoi.as_deref().unwrap()).unwrap() as u32]).collect();
    let mut doi = 0;
    for v in 0..ra.dinh.len() {
        let s: f32 = b.hang(v).1.iter().sum();
        assert!((s - 1.0).abs() < 1e-5, "Σw đỉnh {v} = {s}");
        if !a.hang(v).0.iter().any(|c| dot.contains(c)) {
            assert_eq!(a.hang(v), b.hang(v), "đỉnh {v} không dính khớp ngón phải giữ nguyên");
        }
        doi += (a.hang(v) != b.hang(v)) as usize;
    }
    assert!(doi > 0);
    assert!(matches!(them_vao(&ra, ch), Err(LoiPhu::DaCoXuongPhu(_))));
}

/// LBS của `nv` ở tư thế: đốt `dot` (tên VRM) gập `goc` rad quanh X của nó.
fn gap(nv: &NhanVat, dot: &str, goc: f32) -> Vec<Vec3> {
    let kg = khung_goc(&nv.khung, ban_tay_gia(true).khung.so_xuong());
    let ten = kg.xuong[kg.vrm(dot).unwrap()].ten.clone();
    let cd = tu_the_gia(&kg, &[(ten.as_str(), Vec3::new(goc, 0.0, 0.0))]).unwrap();
    let mut tt = TuThe::default();
    tu_the_khung(nv, &nuong(nv, &cd), 0, &mut tt);
    let mut x = Vec::new();
    lbs(nv, &tt, &mut x);
    x
}

#[test]
fn nghi_la_luoi_nghi_va_gap_on_dinh() {
    let nv = co_phu();
    let ra = them_vao(&nv, &CauHinhNgon::KHUYEN_DUNG).unwrap();
    let lech = gap(&ra, "leftMiddleIntermediate", 0.0).iter().zip(&ra.dinh).map(|(p, q)| (*p - *q).length())
        .fold(0.0f32, f32::max);
    assert!(lech <= 1e-5, "nghỉ lệch {lech} m");
    let (a, b) = (gap(&nv, "leftMiddleIntermediate", 1.6), gap(&ra, "leftMiddleIntermediate", 1.6));
    assert!(b.iter().all(|p| p.is_finite()));
    let doi = a.iter().zip(&b).filter(|(p, q)| (**p - **q).length() > 1e-6).count();
    assert!(doi > 0 && doi < ra.dinh.len() / 10, "gập một khớp chỉ đổi da quanh khớp ấy: {doi} đỉnh");
}

/// Vòng 5 `GOC_GON`: khớp gốc 1 vòng × 2 múi (+2 xương/khớp gốc), Σw = 1, hàng có xương ngón mới ≤ `k_dinh` xương,
/// lưới không đổi, thêm hai lần báo lỗi; gập một đốt giữa vẫn hữu hạn.
#[test]
fn goc_gon_it_xuong_va_tran_k() {
    let ch = CauHinhNgon::GOC_GON;
    let nv = co_phu();
    let ra = them_vao(&nv, &ch).unwrap();
    let (giua, goc) = (khop_ngon_voi(&nv.khung, false).len(), 10);
    assert_eq!(ra.khung.so_xuong(), nv.khung.so_xuong() + giua * ch.so_vong * SO_MUI + goc * 2);
    assert_eq!((&ra.dinh, &ra.tam), (&nv.dinh, &nv.tam));
    let ghi = GhiPhu::doc_tu(&ra).unwrap();
    assert_eq!(ghi.iter().filter(|g| g.loai == "ngon").count(), giua + goc);
    let (a, b) = (nv.da.as_ref().unwrap(), ra.da.as_ref().unwrap());
    let so_cu = nv.khung.so_xuong() as u32;
    for v in 0..ra.dinh.len() {
        let (x, w) = b.hang(v);
        assert!((w.iter().sum::<f32>() - 1.0).abs() < 1e-5, "Σw đỉnh {v}");
        if x.iter().any(|&c| c >= so_cu) {
            assert!(x.len() <= ch.k_dinh, "đỉnh {v}: {} xương > {}", x.len(), ch.k_dinh);
        } else if x.len() > ch.k_dinh {
            assert_eq!(a.hang(v), b.hang(v), "hàng dài không có xương ngón phải giữ nguyên");
        }
    }
    assert!(matches!(them_vao(&ra, &ch), Err(LoiPhu::DaCoXuongPhu(_))));
    assert!(gap(&ra, "leftMiddleIntermediate", 1.6).iter().all(|p| p.is_finite()));
}
