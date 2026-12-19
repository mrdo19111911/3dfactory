//! Đợt 14 — cổ ngửa (`co_ngua`): tắt = `them_mac_dinh` từng bit; bật thêm đúng một khớp cầu (cha → neck) với 4 × số vòng xương
//! mới; trọng số chuẩn hoá (Σw = 1 từng đỉnh); đỉnh không dính cây neck giữ nguyên hàng; luật theo cấu trúc (VRM + cha trực tiếp).
//! Chạy: `cargo test -p xuong-phu --release --test co_ngua`.

mod chung_a;

use xuong_kieu::kieu::NhanVat;
use xuong_phu::co_ngua::{luat_co, them_theo_co, them_vao, CauHinhCo, DE_XUAT_CO, KHOP_CO, KHOP_DAU};
use xuong_phu::kieu::GhiPhu;

fn goc() -> NhanVat {
    chung_a::nv_goc(&chung_a::nap("phu_antonia_f32"))
}

#[test]
fn tat_trung_tung_bit_mac_dinh() {
    let g = goc();
    let md = xuong_phu::cau_hinh::them_mac_dinh(&g).unwrap();
    assert_eq!(them_theo_co(&g, &CauHinhCo::default()).unwrap(), md, "tắt từ gốc = them_mac_dinh");
    assert_eq!(them_vao(&md, &CauHinhCo::default()).unwrap(), md, "tắt trên nhân vật phụ = y nguyên");
    assert!(CauHinhCo::default().la_tat() && !DE_XUAT_CO.la_tat());
    assert!(them_vao(&md, &DE_XUAT_CO).unwrap() != md, "bật không đổi gì: cờ chết?");
}

#[test]
fn luat_theo_cau_truc() {
    let g = goc();
    let k = &g.khung;
    let (n, h) = (k.vrm("neck").unwrap(), k.vrm("head").unwrap());
    let l1 = luat_co(k, KHOP_CO);
    assert_eq!(l1.len(), 1);
    assert_eq!(l1[0].duoi.as_deref(), Some(k.xuong[n].ten.as_str()));
    assert_eq!(l1[0].tren, k.xuong[k.xuong[n].cha.unwrap()].ten);
    let l2 = luat_co(k, KHOP_CO | KHOP_DAU);
    assert_eq!(l2.len(), 2);
    assert_eq!(l2[1].duoi.as_deref(), Some(k.xuong[h].ten.as_str()));
    assert!(luat_co(k, 0).is_empty());
}

#[test]
fn bat_them_dung_xuong_va_chuan_hoa() {
    let md = xuong_phu::cau_hinh::them_mac_dinh(&goc()).unwrap();
    let ra = them_vao(&md, &DE_XUAT_CO).unwrap();
    assert_eq!(ra.khung.so_xuong(), md.khung.so_xuong() + 4 * DE_XUAT_CO.so_vong, "4 múi × số vòng");
    assert_eq!(&ra.khung.xuong[..md.khung.so_xuong()], &md.khung.xuong[..], "xương cũ giữ nguyên");
    let (g0, g1) = (GhiPhu::doc_tu(&md).unwrap(), GhiPhu::doc_tu(&ra).unwrap());
    assert_eq!(g1.len(), g0.len() + 1);
    assert_eq!(&g1[..g0.len()], &g0[..], "ghi cũ (vai, háng, bản lề...) giữ nguyên");
    let moi = g1.last().unwrap();
    assert_eq!((moi.loai.as_str(), moi.duoi.as_deref()), ("khop_cau", Some(md.khung.xuong[md.khung.vrm("neck").unwrap()].ten.as_str())));
    let bk = &moi.bang_k.as_ref().unwrap().k;
    assert!(bk.iter().all(|k| k.is_finite()) && bk.iter().any(|k| *k != 0.0), "bảng K đã đo");
    let (da0, da1) = (md.da.as_ref().unwrap(), ra.da.as_ref().unwrap());
    let cay: Vec<bool> = {
        let k = &md.khung;
        let mut m = vec![false; k.so_xuong()];
        m[k.vrm("neck").unwrap()] = true;
        (0..k.so_xuong()).for_each(|j| m[j] |= k.xuong[j].cha.is_some_and(|c| m[c]));
        m
    };
    let (mut doi, mut giu) = (0, 0);
    for v in 0..da1.so_dinh() {
        let (_, w) = da1.hang(v);
        let tong: f32 = w.iter().sum();
        assert!((tong - 1.0).abs() < 1e-4, "Σw đỉnh {v} = {tong}");
        let (x0, w0) = da0.hang(v);
        if x0.iter().zip(w0).any(|(x, w)| cay[*x as usize] && *w > 0.0) {
            doi += (da0.hang(v) != da1.hang(v)) as usize;
        } else {
            let (x1, w1) = da1.hang(v);
            assert!(x0 == x1 && w0.iter().zip(w1).all(|(a, b)| (a - b).abs() < 1e-6), "đỉnh {v} không dính cây neck phải giữ hàng");
            giu += 1;
        }
    }
    assert!(doi > 0 && giu > 0, "đổi {doi}, giữ {giu}");
}
