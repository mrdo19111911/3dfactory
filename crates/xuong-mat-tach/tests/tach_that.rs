//! MAT-3.1 trên lưới thật Antonia (36 030 đỉnh, 71 980 tam giác), so đáp án NGUỒN `mat_vat_lieu` (bản SUY RA).

mod chung;

use xuong_mat_tach::tach::tach;

const SO_DINH: usize = 36_030;
const SO_TAM: usize = 71_980;

#[test]
fn so_dinh_tung_manh_trung_nguon() {
    let Some(d) = chung::nap() else { return };
    let k = tach(&d.nv, &d.nhom).unwrap();
    println!("| mảnh | đỉnh | tam thuần | tam nối giữ | đỉnh NGUỒN |");
    for (s, ten) in d.ten_manh.iter().enumerate() {
        let vang: Vec<u32> = (0..SO_DINH as u32).filter(|&i| d.manh_dinh[i as usize] == s).collect();
        let m = k.tim(ten).unwrap_or_else(|| panic!("thiếu mảnh {ten}"));
        println!("| {ten} | {} | {} | {} | {} |", m.dinh_goc.len(), m.tam.len(), m.tam_noi.len(), vang.len());
        assert_eq!(m.dinh_goc, vang, "mảnh {ten}: tập đỉnh khác NGUỒN");
    }
    for (ten, n) in [("cau_mat_L", 514), ("cau_mat_R", 514), ("mong_mat_L", 209), ("mong_mat_R", 209)] {
        assert_eq!(k.tim(ten).unwrap().dinh_goc.len(), n, "{ten}");
    }
    assert!(k.tim("loi").is_none(), "chưa có vật liệu thật thì không có mảnh lợi");
}

#[test]
fn bao_toan_dinh_va_tam() {
    let Some(d) = chung::nap() else { return };
    let k = tach(&d.nv, &d.nhom).unwrap();
    assert_eq!(k.tong_dinh(), SO_DINH);
    let mut dem = vec![0u8; SO_DINH];
    k.manh.iter().flat_map(|m| &m.dinh_goc).for_each(|&i| dem[i as usize] += 1);
    assert!(dem.iter().all(|&c| c == 1), "mỗi đỉnh thuộc đúng một mảnh");
    assert_eq!(k.tong_tam(), SO_TAM);
    let mut dt = vec![0u8; SO_TAM];
    k.manh.iter().flat_map(|m| m.tam_goc.iter().chain(&m.tam_noi)).for_each(|&t| dt[t as usize] += 1);
    assert!(dt.iter().all(|&c| c == 1), "mỗi tam giác thuộc đúng một mảnh");
    // Tam thuần: chỉ số cục bộ trả về đúng tam giác gốc (không nối hai mảnh).
    for m in &k.manh {
        for (t, &g) in m.tam.iter().zip(&m.tam_goc) {
            assert_eq!(t.map(|i| m.dinh_goc[i as usize]), d.nv.tam[g as usize]);
        }
    }
    // Tam nối: số lượng = NGUỒN `tam_tron`; mảnh giữ (đa số) = NGUỒN `manh_tam` cho MỌI tam giác.
    assert_eq!(k.tong_tam_noi(), d.tam_tron);
    let chu = k.chu_tam();
    for (t, c) in chu.iter().enumerate() {
        assert_eq!(k.manh[c.unwrap() as usize].ten, d.ten_manh[d.manh_tam[t]], "tam {t}");
    }
    println!("DO tach_tong_dinh={} dinh", k.tong_dinh());
    println!("DO tach_tong_tam={} tam", k.tong_tam());
    println!("tổng đỉnh {} / tam {} / tam nối {}", k.tong_dinh(), k.tong_tam(), k.tong_tam_noi());
}

#[test]
fn anh_xa_khu_hoi() {
    let Some(d) = chung::nap() else { return };
    let k = tach(&d.nv, &d.nhom).unwrap();
    let nguoc = k.anh_xa_nguoc();
    for (g, x) in nguoc.iter().enumerate() {
        let (m, c) = x.expect("đỉnh không có mảnh");
        assert_eq!(k.manh[m as usize].dinh_goc[c as usize] as usize, g);
    }
    for (m, manh) in k.manh.iter().enumerate() {
        for (c, &g) in manh.dinh_goc.iter().enumerate() {
            assert_eq!(nguoc[g as usize], Some((m as u16, c as u32)));
        }
    }
}
