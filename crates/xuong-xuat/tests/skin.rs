//! XUAT-2.3: ma trận gắn ngược + JSON skin, so với golden `xuong/vang/xuat/*.npz` (khoá `vao.khung.*`, `ra.ibm`).

use glam::{Mat4, Vec4};
use xuong_kieu::kieu::{BoKhung, LopXuong, Xuong};
use xuong_vang::doc::mat4_thanh_hang;
use xuong_vang::kieu::Vang;
use xuong_vang::nap::nap;
use xuong_xuat::gia::DuLieuGia;
use xuong_xuat::skin;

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

/// Dựng `BoKhung` từ khoá `vao.khung.*` (BoKhung::moi là thân thật).
fn khung_tu_vang(v: &Vang) -> BoKhung {
    let ten = v.chuoi("vao.khung.ten").unwrap();
    let cha = v.i64("vao.khung.cha").unwrap();
    let nghi = v.mat4("vao.khung.nghi").unwrap();
    let dai = v.f64("vao.khung.dai").unwrap();
    let xuong = (0..ten.len())
        .map(|i| Xuong {
            ten: ten[i].clone(),
            cha: (cha[i] >= 0).then_some(cha[i] as usize),
            nghi: nghi[i],
            dai: dai[i] as f32,
            lop: LopXuong::Chinh,
        })
        .collect();
    BoKhung::moi(xuong, Vec::new()).expect("khung golden hợp lệ")
}

fn hang_cuoi_dung(m: &Mat4) -> bool {
    m.row(3) == Vec4::W
}

#[test]
fn ibm_khop_golden_moi_ca() {
    let mut da_chay = 0;
    for ca in CA {
        let Some(v) = nap("xuat", ca).unwrap() else {
            println!("bỏ qua {ca}: thiếu file");
            continue;
        };
        let khung = khung_tu_vang(&v);
        let ibm = skin::ma_tran_gan_nguoc(&khung);
        let vang = v.f64("ra.ibm").unwrap();
        assert_eq!(ibm.len() * 16, vang.len(), "{ca}: số ma trận");
        let mut lech = 0f64;
        let mut lech_don_vi = 0f32;
        for (i, m) in ibm.iter().enumerate() {
            let a = mat4_thanh_hang(m);
            for j in 0..16 {
                lech = lech.max((a[j] - vang[i * 16 + j]).abs());
            }
            assert!(hang_cuoi_dung(m), "{ca}: hàng cuối IBM xương {i} sai: {:?}", m.row(3));
            let tich = khung.xuong[i].nghi * *m;
            let d = (tich - Mat4::IDENTITY).to_cols_array().iter().fold(0f32, |s, x| s.max(x.abs()));
            lech_don_vi = lech_don_vi.max(d);
        }
        println!("DO ibm_{ca}={lech:.3e} (W·IBM−I={lech_don_vi:.3e}, {} xương)", ibm.len());
        assert!(lech <= 1e-6, "{ca}: IBM lệch {lech}");
        assert!(lech_don_vi <= 1e-5, "{ca}: W·IBM lệch đơn vị {lech_don_vi}");
        da_chay += 1;
    }
    println!("đã chạy {da_chay}/{} ca", CA.len());
}

#[test]
fn json_skin_dung_dang() {
    let j = skin::json(4, 0, 7).unwrap();
    assert_eq!(j["name"], "khung");
    assert_eq!(j["joints"], serde_json::json!([0, 1, 2, 3]));
    assert_eq!(j["skeleton"], 0);
    assert_eq!(j["inverseBindMatrices"], 7);
    assert!(skin::json(0, 0, 0).is_err());
}

#[test]
fn json_khop_golden_skin() {
    for ca in CA {
        let Some(v) = nap("xuat", ca).unwrap() else {
            println!("bỏ qua {ca}: thiếu file");
            continue;
        };
        let khop = v.i64("ra.skin.khop_nut").unwrap();
        let sk = v.i64("ra.skin.skeleton").unwrap()[0];
        let j = skin::json(khop.len(), sk as u32, 0).unwrap();
        assert_eq!(j["joints"], serde_json::json!(khop), "{ca}: joints");
        assert_eq!(j["skeleton"], sk, "{ca}: skeleton");
    }
}

#[test]
fn khung_gia_va_nghich_gan_co_san() {
    let mut khung = DuLieuGia::moi().nhan_vat.khung;
    let ibm = skin::ma_tran_gan_nguoc(&khung);
    assert_eq!(ibm.len(), 4);
    assert!(ibm.iter().all(hang_cuoi_dung));
    // nghich_gan có sẵn (GLB lạ) → dùng nguyên, chỉ ép hàng cuối.
    let mut lech = ibm.clone();
    lech[0].x_axis.w = 1e-3;
    khung.dat_nghich_gan(Some(lech)).unwrap();
    let ibm2 = skin::ma_tran_gan_nguoc(&khung);
    assert!(ibm2.iter().all(hang_cuoi_dung));
    assert_eq!(ibm2[1], ibm[1]);
    assert!(skin::ma_tran_gan_nguoc(&BoKhung::rong()).is_empty());
}
