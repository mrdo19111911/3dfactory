//! Test T-3 (a), (b), (d), (e) trên lưới giả dựng tay (nhanh, không cần tệp).
use glam::{Mat4, Vec3};
use std::collections::BTreeMap;
use xuong_chuyen_xuong::{sinh_lai_xuong, LoiChuyen};
use xuong_kieu::da::Da;
use xuong_kieu::gia::nhan_vat_gia;
use xuong_kieu::khung::{BoKhung, LopXuong, Xuong};
use xuong_kieu::luoi::NhanVat;

/// Chỉ lấy lưới (bỏ khung, da, nút gạt) như kết quả công cụ dọn lưới.
fn chi_luoi(nv: &NhanVat) -> NhanVat {
    NhanVat { ten: "moi".into(), dinh: nv.dinh.clone(), tam: nv.tam.clone(), ..Default::default() }
}

/// Hàng da của đỉnh `i` thành bảng xương → trọng số.
fn hang(da: &Da, i: usize) -> BTreeMap<u32, f32> {
    let (x, w) = da.hang(i);
    x.iter().copied().zip(w.iter().copied()).collect()
}

/// Mỗi tam giác chia 4 qua trung điểm cạnh (trung điểm dùng chung giữa hai tam giác kề). Trả (lưới, cặp đầu cạnh
/// của mỗi đỉnh mới; đỉnh cũ có cặp (i, i)).
fn chia_4(nv: &NhanVat) -> (NhanVat, Vec<(u32, u32)>) {
    let mut dinh = nv.dinh.clone();
    let mut cap: Vec<(u32, u32)> = (0..dinh.len() as u32).map(|i| (i, i)).collect();
    let mut giua = BTreeMap::new();
    let mut tam = Vec::new();
    for t in &nv.tam {
        let mut m = [0u32; 3];
        for k in 0..3 {
            let (a, b) = (t[k].min(t[(k + 1) % 3]), t[k].max(t[(k + 1) % 3]));
            m[k] = *giua.entry((a, b)).or_insert_with(|| {
                dinh.push(0.5 * (nv.dinh[a as usize] + nv.dinh[b as usize]));
                cap.push((a, b));
                dinh.len() as u32 - 1
            });
        }
        tam.extend([[t[0], m[0], m[2]], [m[0], t[1], m[1]], [m[2], m[1], t[2]], [m[0], m[1], m[2]]]);
    }
    (NhanVat { ten: "moi".into(), dinh, tam, ..Default::default() }, cap)
}

#[test]
fn a_moi_bang_cu_thi_trong_so_trung() {
    let cu = nhan_vat_gia(12, 25);
    let (ra, bc) = sinh_lai_xuong(&cu, &chi_luoi(&cu)).unwrap();
    assert_eq!(ra.khung, cu.khung);
    assert_eq!(ra.dinh, cu.dinh);
    let (dc, dm) = (cu.da.as_ref().unwrap(), ra.da.as_ref().unwrap());
    for i in 0..cu.dinh.len() {
        let (a, b) = (hang(dc, i), hang(dm, i));
        assert_eq!(a.keys().collect::<Vec<_>>(), b.keys().collect::<Vec<_>>(), "đỉnh {i}");
        for (x, w) in &a {
            assert!((w - b[x]).abs() <= 1e-5, "đỉnh {i} xương {x}: {w} ≠ {}", b[x]);
        }
    }
    // Nút gạt trùng (cùng tên, cùng đỉnh, cùng độ dời).
    assert_eq!(ra.hinh.len(), cu.hinh.len());
    for (h0, h1) in cu.hinh.iter().zip(&ra.hinh) {
        assert_eq!((&h0.ten, &h0.chi_so), (&h1.ten, &h1.chi_so));
        assert!(h0.delta.iter().zip(&h1.delta).all(|(a, b)| a.abs_diff_eq(*b, 1e-6)));
    }
    assert_eq!(bc.so_dinh_xa, 0);
    assert!(bc.lech_max_mm < 1e-3, "{bc:?}");
}

#[test]
fn a_moi_chia_nho_thi_trong_so_bang_noi_suy() {
    let cu = nhan_vat_gia(12, 25);
    let (moi, cap) = chia_4(&cu);
    let (ra, bc) = sinh_lai_xuong(&cu, &moi).unwrap();
    let (dc, dm) = (cu.da.as_ref().unwrap(), ra.da.as_ref().unwrap());
    let k = dc.nhieu_nhat();
    for (i, &(a, b)) in cap.iter().enumerate() {
        // Kỳ vọng: 0,5·(hàng a + hàng b), giữ k xương nặng nhất, chuẩn hoá.
        let mut tron: BTreeMap<u32, f64> = BTreeMap::new();
        for (x, w) in hang(dc, a as usize).into_iter().chain(hang(dc, b as usize)) {
            *tron.entry(x).or_default() += 0.5 * w as f64;
        }
        let mut v: Vec<(u32, f64)> = tron.into_iter().collect();
        v.sort_by(|p, q| q.1.total_cmp(&p.1).then(p.0.cmp(&q.0)));
        v.truncate(k);
        let tong: f64 = v.iter().map(|e| e.1).sum();
        let co = hang(dm, i);
        assert_eq!(co.len(), v.len(), "đỉnh {i}");
        for (x, w) in v {
            assert!(((w / tong) as f32 - co[&x]).abs() <= 1e-5, "đỉnh {i} xương {x}");
        }
    }
    // Nút gạt: trung điểm nhận nửa tổng độ dời hai đầu cạnh.
    let (h0, h1) = (&cu.hinh[0], &ra.hinh[0]);
    let day = |h: &xuong_kieu::luoi::Hinh, n: usize| {
        let mut d = vec![Vec3::ZERO; n];
        h.chi_so.iter().zip(&h.delta).for_each(|(&i, &x)| d[i as usize] = x);
        d
    };
    let (d0, d1) = (day(h0, cu.dinh.len()), day(h1, moi.dinh.len()));
    for (i, &(a, b)) in cap.iter().enumerate() {
        assert!(d1[i].abs_diff_eq(0.5 * (d0[a as usize] + d0[b as usize]), 1e-6), "nút gạt đỉnh {i}");
    }
    assert_eq!(bc.so_dinh_xa, 0);
}

/// Tấm vuông 1 cm trong mặt phẳng y = `y`, `n`×`n` đỉnh, pháp tuyến +y (`len`) hoặc −y.
fn tam_phang(y: f32, n: u32, len: bool, dau: u32) -> (Vec<Vec3>, Vec<[u32; 3]>) {
    let s = 0.01 / (n - 1) as f32;
    let dinh = (0..n * n).map(|i| Vec3::new((i % n) as f32 * s, y, (i / n) as f32 * s)).collect();
    let mut tam = Vec::new();
    for z in 0..n - 1 {
        for x in 0..n - 1 {
            let (a, b, c, d) = (z * n + x, (z + 1) * n + x, z * n + x + 1, (z + 1) * n + x + 1);
            let (t1, t2) = ([a, b, c], [c, b, d]);
            let lat = |t: [u32; 3]| if len { t } else { [t[0], t[2], t[1]] };
            tam.push(lat(t1).map(|i| i + dau));
            tam.push(lat(t2).map(|i| i + dau));
        }
    }
    (dinh, tam)
}

/// Hai tấm: dưới (y = y0, pháp +y, xương 0) và trên (y = y1, pháp −y, xương 1) quay mặt vào nhau.
fn hai_tam(y0: f32, y1: f32, n: u32) -> (Vec<Vec3>, Vec<[u32; 3]>, usize) {
    let (mut d, mut t) = tam_phang(y0, n, true, 0);
    let (d2, t2) = tam_phang(y1, n, false, d.len() as u32);
    let nua = d.len();
    d.extend(d2);
    t.extend(t2);
    (d, t, nua)
}

fn khung_2() -> BoKhung {
    let x = |ten: &str, cha| Xuong { ten: ten.into(), cha, nghi: Mat4::IDENTITY, dai: 0.1, lop: LopXuong::Chinh };
    BoKhung::moi(vec![x("duoi", None), x("tren", Some(0))], vec![]).unwrap()
}

#[test]
fn b_hai_tam_sat_nhau_khong_bam_nham() {
    let (dinh, tam, nua) = hai_tam(0.0, 0.002, 6);
    let n = dinh.len();
    let da_bang: Vec<u32> = (0..n).map(|i| u32::from(i >= nua)).collect();
    let da = Da::tu_bang_k(&da_bang, &vec![1.0; n], 1).unwrap();
    let cu = NhanVat { dinh, tam, khung: khung_2(), da: Some(da), ..Default::default() };
    // Lưới mới chia dày hơn và cố tình dời mỗi tấm VƯỢT quá nửa khe (tấm dưới lên 1,2 mm, tấm trên xuống 0,8 mm):
    // điểm gần nhất bất kỳ nằm ở tấm kia, chỉ lọc pháp tuyến mới giữ đúng.
    let (dinh, tam, nua_moi) = hai_tam(0.0012, 0.0008, 11);
    let moi = NhanVat { dinh, tam, ..Default::default() };
    let (ra, bc) = sinh_lai_xuong(&cu, &moi).unwrap();
    let da = ra.da.unwrap();
    for i in 0..moi.dinh.len() {
        let can = u32::from(i >= nua_moi);
        assert_eq!(da.hang(i), (&[can][..], &[1.0f32][..]), "đỉnh {i} bám nhầm tấm");
    }
    assert_eq!(bc.so_dinh_xa, 0);
}

#[test]
fn d_cu_khong_xuong_hoac_khong_da_thi_loi_ro() {
    let cu = nhan_vat_gia(12, 25);
    let moi = chi_luoi(&cu);
    let khong_da = NhanVat { da: None, ..cu.clone() };
    assert_eq!(sinh_lai_xuong(&khong_da, &moi).unwrap_err(), LoiChuyen::CuKhongDa);
    let khong_xuong = NhanVat { da: None, khung: BoKhung::rong(), ..cu.clone() };
    let e = sinh_lai_xuong(&khong_xuong, &moi).unwrap_err();
    assert_eq!(e, LoiChuyen::CuKhongXuong);
    assert!(e.to_string().contains("không có xương"));
    assert_eq!(sinh_lai_xuong(&cu, &NhanVat::default()).unwrap_err(), LoiChuyen::MoiRong);
    let khong_mat = NhanVat { tam: vec![], ..cu.clone() };
    assert_eq!(sinh_lai_xuong(&khong_mat, &moi).unwrap_err(), LoiChuyen::CuKhongMat);
}

#[test]
fn e_chay_hai_lan_trung_tung_bit() {
    let cu = nhan_vat_gia(24, 60);
    let (moi, _) = chia_4(&cu);
    let (a, _) = sinh_lai_xuong(&cu, &moi).unwrap();
    let (b, _) = sinh_lai_xuong(&cu, &moi).unwrap();
    let bit = |nv: &NhanVat| {
        let da = nv.da.as_ref().unwrap();
        let w: Vec<u32> = da.trong_so.iter().map(|x| x.to_bits()).collect();
        let h: Vec<u32> = nv.hinh.iter().flat_map(|h| h.delta.iter().flat_map(|v| v.to_array().map(f32::to_bits))).collect();
        (da.con_tro.clone(), da.xuong.clone(), w, h)
    };
    assert_eq!(bit(&a), bit(&b));
}
