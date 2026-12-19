//! XUAT-2.4: đóng gói da CSR → K cố định. So đáp án `xuong/vang/xuat/*.npz` (khoá `vao.da.*`,
//! `vao.tham_so.so_xuong_moi_dinh`, `ra.da.*`) đủ 11 ca + test đơn vị (K sai, đỉnh rỗng, thứ tự hoà, u8/u16,
//! đường luật miền DA trùng bit `xuong_da::cat_k`).

use xuong_kieu::kieu::{BoKhung, Da, LopXuong, Xuong};
use xuong_vang::kieu::Vang;
use xuong_vang::nap::nap;
use xuong_xuat::cat_da::{dong_goi, dong_goi_luat, k_du_dung, kieu_khop, phan_cat, so_bo};
use xuong_xuat::kieu::{DaK, KieuKhop};

const CA: [&str; 11] = [
    "ng_g1_k4_s4",
    "ng_g3_k8_s4",
    "ng_g1_k8_s8_lat",
    "ng_g3_k12_s0",
    "ng_g1_k12_s8_2cd",
    "ng_g3_k4_s8_lat",
    "ng_g1_b300_k4",
    "ng_g3_b260_k8_s0_2cd",
    "gia",
    "nguoi_k8",
    "nguoi_phu",
];

fn da_tu_vang(v: &Vang) -> Da {
    let u = |k: &str| v.i64(k).unwrap().into_iter().map(|x| x as u32).collect::<Vec<u32>>();
    Da { con_tro: u("vao.da.con_tro"), xuong: u("vao.da.xuong"), trong_so: v.f32("vao.da.trong_so").unwrap() }
}

fn khung_tu_vang(v: &Vang) -> BoKhung {
    let (ten, cha, nghi, dai) =
        (v.chuoi("vao.khung.ten").unwrap(), v.i64("vao.khung.cha").unwrap(), v.mat4("vao.khung.nghi").unwrap(), v.f64("vao.khung.dai").unwrap());
    let xs = (0..ten.len())
        .map(|i| Xuong { ten: ten[i].clone(), cha: (cha[i] >= 0).then_some(cha[i] as usize), nghi: nghi[i], dai: dai[i] as f32, lop: LopXuong::Chinh })
        .collect();
    BoKhung::moi(xs, Vec::new()).unwrap()
}

/// Bất biến: Σw = 1 ± 1e-5 mỗi đỉnh, ô 0 → khớp 0, hàng giảm dần. Trả |Σw − 1| lớn nhất.
fn kiem_bat_bien(d: &DaK, ten: &str) -> f64 {
    let k = d.k as usize;
    let mut lech = 0f64;
    for (i, (w, x)) in d.trong_so.chunks_exact(k).zip(d.khop.chunks_exact(k)).enumerate() {
        let s: f64 = w.iter().map(|&a| a as f64).sum();
        lech = lech.max((s - 1.0).abs());
        assert!((s - 1.0).abs() <= 1e-5, "{ten}: đỉnh {i} Σw = {s}");
        assert!(w.iter().zip(x).all(|(&a, &b)| a != 0.0 || b == 0), "{ten}: đỉnh {i} ô 0 có khớp ≠ 0");
        assert!(w.windows(2).all(|c| c[0] >= c[1]), "{ten}: đỉnh {i} không giảm dần {w:?}");
    }
    lech
}

#[test]
fn khop_golden_moi_ca() {
    let mut da_chay = 0;
    for ca in CA {
        let v = nap("xuat", ca).unwrap().unwrap_or_else(|| panic!("thiếu golden xuat/{ca}"));
        let da = da_tu_vang(&v);
        let k = v.i64("vao.tham_so.so_xuong_moi_dinh").unwrap()[0] as u8;
        let so_xuong = v.chuoi("vao.khung.ten").unwrap().len();
        let d = dong_goi(&da, k, so_xuong).unwrap_or_else(|e| panic!("{ca}: {e}"));
        let kv = v.i64("ra.da.K").unwrap()[0] as u8;
        assert_eq!(d.k, kv, "{ca}: K");
        let kieu = v.chuoi("ra.da.kieu_khop").unwrap()[0].clone();
        assert_eq!(d.kieu_khop, if kieu == "ushort" { KieuKhop::U16 } else { KieuKhop::U8 }, "{ca}: kiểu khớp");
        let khop_v = v.i64("ra.da.khop").unwrap();
        let w_v = v.f32("ra.da.trong_so").unwrap();
        assert_eq!((d.khop.len(), d.trong_so.len()), (khop_v.len(), w_v.len()), "{ca}: cỡ bảng");
        let sai_khop = d.khop.iter().zip(&khop_v).filter(|(&a, &b)| a as i64 != b).count();
        let lech_w = d.trong_so.iter().zip(&w_v).fold(0f64, |m, (&a, &b)| m.max((a as f64 - b as f64).abs()));
        let cat_v = v.f64("ra.da.cat").unwrap()[0];
        let lech_cat = (phan_cat(&da, kv as usize) - cat_v).abs();
        let lech_cat32 = (d.cat_lon_nhat as f64 - cat_v).abs();
        let lech_tong = kiem_bat_bien(&d, ca);
        println!("DO {ca}.khop_sai={sai_khop}/{}", khop_v.len());
        println!("DO {ca}.lech_trong_so={lech_w:.3e}");
        println!("DO {ca}.lech_phan_cat={lech_cat:.3e} (cat={cat_v:.6}, f32 lệch {lech_cat32:.3e})");
        println!("DO {ca}.lech_tong_w={lech_tong:.3e}");
        assert_eq!(sai_khop, 0, "{ca}: chỉ số khớp");
        assert!(lech_w <= 1e-7, "{ca}: trọng số lệch {lech_w}");
        assert!(lech_cat <= 1e-9, "{ca}: phần cắt lệch {lech_cat}");
        assert!(lech_cat32 <= 1e-7, "{ca}: phần cắt f32 lệch {lech_cat32}");
        if k == 0 {
            assert_eq!(k_du_dung(&da), kv, "{ca}: K đủ dùng");
        }
        da_chay += 1;
    }
    assert_eq!(da_chay, CA.len());
}

#[test]
fn k_khong_hop_le_bao_loi() {
    let da = Da { con_tro: vec![0, 1], xuong: vec![0], trong_so: vec![1.0] };
    for k in [1u8, 2, 3, 5, 6, 68, 128, 255] {
        assert!(dong_goi(&da, k, 1).is_err(), "K = {k} phải lỗi");
    }
    for k in [0u8, 4, 8, 12, 64] {
        assert!(dong_goi(&da, k, 1).is_ok(), "K = {k} phải được");
    }
    // Chỉ số xương ngoài khung, CSR hỏng, NaN → Err.
    assert!(dong_goi(&da, 4, 0).is_err());
    assert!(dong_goi(&Da { con_tro: vec![0, 2], xuong: vec![0], trong_so: vec![1.0] }, 4, 1).is_err());
    assert!(dong_goi(&Da { con_tro: vec![0, 1], xuong: vec![0], trong_so: vec![f32::NAN] }, 4, 1).is_err());
}

#[test]
fn dinh_khong_trong_so_gan_xuong_0() {
    // Đỉnh 0 rỗng, đỉnh 1 toàn 0, đỉnh 2 bình thường, đỉnh 3 có w âm (Python kẹp về 0).
    let da = Da { con_tro: vec![0, 0, 2, 4, 6], xuong: vec![3, 4, 5, 2, 7, 1], trong_so: vec![0.0, 0.0, 0.3, 0.7, -0.5, 1.0] };
    let d = dong_goi(&da, 4, 8).unwrap();
    assert_eq!(&d.khop[0..4], &[0, 0, 0, 0]);
    assert_eq!(&d.trong_so[0..4], &[1.0, 0.0, 0.0, 0.0]);
    assert_eq!((&d.khop[4..8], &d.trong_so[4..8]), (&[0u16, 0, 0, 0][..], &[1.0f32, 0.0, 0.0, 0.0][..]));
    assert_eq!(&d.khop[8..12], &[2, 5, 0, 0]);
    assert_eq!((&d.khop[12..16], d.trong_so[12]), (&[1u16, 0, 0, 0][..], 1.0));
    kiem_bat_bien(&d, "rong");
}

#[test]
fn thu_tu_hoa_trung_python() {
    // argsort(−w, kind="stable"): hoà giữ thứ tự CSR; hàng chưa sắp được sắp giảm dần.
    let da = Da {
        con_tro: vec![0, 5, 9],
        xuong: vec![5, 3, 9, 1, 8, 2, 7, 4, 6],
        trong_so: vec![0.2, 0.2, 0.2, 0.2, 0.2, 0.1, 0.4, 0.4, 0.1],
    };
    let d = dong_goi(&da, 4, 10).unwrap();
    assert_eq!(&d.khop[0..4], &[5, 3, 9, 1]);
    assert_eq!(&d.khop[4..8], &[7, 4, 2, 6]);
    assert!(d.trong_so[0..4].iter().all(|&w| (w - 0.25).abs() < 1e-7));
    assert!((phan_cat(&da, 4) - 0.2).abs() < 1e-12 && (d.cat_lon_nhat - 0.2).abs() < 1e-7);
    // K = 0 → đủ dùng = 8, không cắt; đệm 0.
    let d0 = dong_goi(&da, 0, 10).unwrap();
    assert_eq!((d0.k, k_du_dung(&da), d0.cat_lon_nhat), (8, 8, 0.0));
    assert_eq!(&d0.khop[0..8], &[5, 3, 9, 1, 8, 0, 0, 0]);
}

#[test]
fn kieu_khop_u8_u16_va_so_bo() {
    assert_eq!((kieu_khop(1), kieu_khop(255), kieu_khop(256), kieu_khop(300)), (KieuKhop::U8, KieuKhop::U8, KieuKhop::U16, KieuKhop::U16));
    let da = Da { con_tro: vec![0, 2], xuong: vec![299, 3], trong_so: vec![0.6, 0.4] };
    let d = dong_goi(&da, 4, 300).unwrap();
    assert_eq!((d.kieu_khop, &d.khop[..2]), (KieuKhop::U16, &[299u16, 3][..]));
    assert_eq!([0, 1, 4, 5, 6, 8, 9].map(so_bo), [0, 1, 1, 2, 2, 2, 3]);
}

/// Đường luật miền DA: trùng bit `xuong_da::cat_k::cat_k`; K đích 4 → 1 bộ (K = 4), 6 → 2 bộ (K = 8).
#[test]
fn luat_trung_bit_xuong_da() {
    let mut da_chay = 0;
    for ca in ["ng_g3_k8_s4", "ng_g1_k12_s8_2cd"] {
        let v = nap("xuat", ca).unwrap().unwrap_or_else(|| panic!("thiếu golden xuat/{ca}"));
        let (da, khung) = (da_tu_vang(&v), khung_tu_vang(&v));
        for k in [4usize, 6] {
            let d = dong_goi_luat(&da, &khung, k).unwrap();
            let (c, bo) = xuong_da::cat_k::cat_k(&da, &khung, k);
            let kb = so_bo(k) * 4;
            assert_eq!(d.k as usize, kb, "{ca} k={k}");
            assert_eq!(d.cat_lon_nhat.to_bits(), bo.to_bits());
            for i in 0..c.so_dinh() {
                let (xs, ws) = c.hang(i);
                let (dk, dw) = (&d.khop[i * kb..(i + 1) * kb], &d.trong_so[i * kb..(i + 1) * kb]);
                assert!(xs.len() <= k);
                for j in 0..kb {
                    let (x, w) = if j < xs.len() { (xs[j] as u16, ws[j]) } else { (0, 0.0) };
                    assert_eq!((dk[j], dw[j].to_bits()), (if w == 0.0 { 0 } else { x }, w.to_bits()), "{ca} k={k} đỉnh {i}");
                }
            }
            kiem_bat_bien(&d, ca);
            println!("DO {ca}.luat_k{k}_bo_max={bo:.4}");
        }
        da_chay += 1;
    }
    assert_eq!(da_chay, 2);
    let khung = BoKhung::moi(vec![Xuong { ten: "a".into(), cha: None, nghi: Default::default(), dai: 1.0, lop: LopXuong::Chinh }], Vec::new()).unwrap();
    let da = Da { con_tro: vec![0, 1], xuong: vec![0], trong_so: vec![1.0] };
    assert!(dong_goi_luat(&da, &khung, 0).is_err() && dong_goi_luat(&da, &khung, 65).is_err());
}
