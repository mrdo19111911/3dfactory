//! Kéo thanh thân vượt mức thường (tối đa 2 lần), số hiện theo phần trăm, thanh `giu_muc` không vượt, nút Hoàn tác.
mod chung;
use chung::*;
use xuong_bang::kieu::*;
use xuong_bang::tao_than::BangTaoThan;
use xuong_bang::ten_viet::{muc_vuot, MUC_VUOT};
use xuong_bang::thanh_keo::{gia_tri_keo, phan_tram};
use xuong_bang::thanh_tren::BangThanhTren;

const TRAI: f32 = 100.0;
const RONG: f32 = 120.0;

/// Bộ giả ngẫu nhiên tất định (xorshift).
fn ngau(s: &mut u64) -> f32 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    (*s >> 40) as f32 / (1u64 << 24) as f32
}

#[test]
fn trong_muc_thuong_trung_tung_bit_voi_cong_thuc_cu() {
    let mut s = 0x9E37_79B9_7F4A_7C15u64;
    for _ in 0..20_000 {
        let (a, b) = (-5.0 * ngau(&mut s), 0.5 + 5.0 * ngau(&mut s));
        let x = TRAI + RONG * (ngau(&mut s) * 1.4 - 0.2);
        let cu = a + ((x - TRAI) / RONG).clamp(0.0, 1.0) * (b - a);
        // vuot = 1: luôn như cũ (kể cả ngoài rãnh); vuot = 2: như cũ khi chuột còn trong rãnh
        assert_eq!(gia_tri_keo(x, (TRAI, RONG), (a, b), 1.0).to_bits(), cu.to_bits());
        if (TRAI..=TRAI + RONG).contains(&x) {
            assert_eq!(gia_tri_keo(x, (TRAI, RONG), (a, b), 2.0).to_bits(), cu.to_bits());
        }
    }
}

#[test]
fn keo_qua_dau_len_dung_2_lan_roi_dung_ca_hai_chieu() {
    for (a, b) in [(-2.0f32, 2.0f32), (-1.5, 3.5), (0.0, 1.0)] {
        let f = |x: f32| gia_tri_keo(x, (TRAI, RONG), (a, b), 2.0);
        assert_eq!(f(TRAI + RONG), b);
        assert_eq!(f(TRAI), a);
        assert!((f(TRAI + RONG * 5.0) - 2.0 * b).abs() < 1e-6 && f(TRAI + RONG * 50.0) == f(TRAI + RONG * 5.0));
        let duoi = f(TRAI - RONG * 50.0);
        assert!((duoi - 2.0 * a).abs() < 1e-6, "({a},{b}) → {duoi}");
        // liên tục + đơn điệu khi đi từ −1 rãnh tới +2 rãnh (kéo ngược vào cũng đi đúng đường đó)
        let mut truoc = f(TRAI - RONG * 2.0);
        for k in 1..=3000 {
            let v = f(TRAI + RONG * (-2.0 + 4.0 * k as f32 / 3000.0));
            assert!(v >= truoc && v - truoc < 0.02, "nhảy {truoc} → {v}");
            truoc = v;
        }
    }
}

#[test]
fn phan_tram_moi_chieu_theo_dau_cua_chieu_do() {
    assert_eq!(phan_tram(0.0, -2.0, 3.5), 0.0);
    assert_eq!(phan_tram(3.5, -2.0, 3.5), 100.0);
    assert_eq!(phan_tram(7.0, -2.0, 3.5), 200.0);
    assert_eq!(phan_tram(-2.0, -2.0, 3.5), -100.0);
    assert_eq!(phan_tram(-4.0, -2.0, 3.5), -200.0);
    assert_eq!(phan_tram(1.0, 0.0, 0.0), 0.0);
}

#[test]
fn muc_vuot_theo_ten() {
    for k in ["Old", "Old body only", "Old head only", "Young", "Young body only", "Young head only", "Face old", "Face young", "Head big"] {
        assert_eq!(muc_vuot(k), 1.0, "{k}");
    }
    for k in ["Breast big", "Waist narrow", "Hip wide", "MR rong vai", "Athletic", "Chubby", "Thin", "Chân dài", "Tay dài", "MR dai dui L"] {
        assert_eq!(muc_vuot(k), MUC_VUOT, "{k}");
    }
}

fn xem_hai() -> XemTaoThan {
    let t = |ten: &str| ThanhXem { ten: ten.into(), nhom: "Khác".into(), min: -2.0, max: 2.0, mac_dinh: 0.0, gia_tri: 0.0 };
    XemTaoThan { thanh: vec![t("Hip wide"), t("Head big")], ..Default::default() }
}

/// Kéo hàng `i` từ giữa tới `toi_x` (điểm màn hình); trả giá trị cuối.
fn keo_den(i: usize, toi_x: f32) -> Vec<f32> {
    let xem = xem_hai();
    let mut p = Phien::moi(1280.0, 800.0);
    let mut b = TrongDai(BangTaoThan::default());
    p.khung(&mut b, &xem, vec![]);
    let o = b.0.ds.o_hang(i).unwrap();
    let l = p.keo(&mut b, &xem, egui::pos2(o.left() + o.width() * 0.5, o.center().y), egui::pos2(toi_x, o.center().y));
    l.iter().filter_map(|l| if let Lenh::DatThanh { moi, .. } = l { *moi } else { None }).collect()
}

#[test]
fn keo_that_hip_wide_len_2_lan_con_head_big_dung_o_mot() {
    let hip = keo_den(0, 5000.0);
    assert_eq!(*hip.last().unwrap(), 4.0, "{hip:?}");
    assert!(hip.iter().all(|v| v.is_finite() && v.abs() <= 4.0));
    let dau = keo_den(1, 5000.0);
    assert_eq!(*dau.last().unwrap(), 2.0, "{dau:?}");
    let hip_am = keo_den(0, -5000.0);
    assert_eq!(*hip_am.last().unwrap(), -4.0, "{hip_am:?}");
}

#[test]
fn nut_hoan_tac_bam_duoc_va_mo_khi_het_buoc() {
    let bam = |n: usize| {
        let mut x = XemBoCuc::default();
        x.thong_tin.so_buoc_lui = n;
        let mut p = Phien::moi(1280.0, 800.0);
        let mut b = BangThanhTren::default();
        p.khung(&mut b, &x, vec![]);
        p.khung(&mut b, &x, vec![]);
        let o = b.vi_tri.lay("Hoàn tác").expect("thiếu nút Hoàn tác");
        assert!(o.left() > b.vi_tri.lay("Lưu").unwrap().right(), "Hoàn tác phải đứng ngay sau Lưu");
        p.bam(&mut b, &x, o.center())
    };
    assert_eq!(bam(3), [Lenh::Xem(LenhXem::HoanTac)]);
    assert!(bam(0).is_empty(), "hết bước thì bấm không phát lệnh");
}
