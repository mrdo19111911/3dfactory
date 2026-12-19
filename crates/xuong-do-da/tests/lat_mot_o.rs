//! Đếm MỘT LẦN theo ô (`cong::gan_lat` + `cong::xuong_chu`, DA đợt 13) trên LƯỚI GIẢ (nhanh): bảo toàn, tất định, hoà,
//! phá thử khi không da (rơi về tâm khớp gần nhất), quy xương phụ → xương chính (sửa khớp, kẽ, xoắn), luật D (xương chủ
//! thắng khoảng cách), phá thử từng loại phần tử (tam giác, cạnh, cặp). Antonia: `tests/dem_mot_o.rs`.
//! Chạy: `cargo test -p xuong-do-da --release --test lat_mot_o`.

use std::collections::BTreeMap;
use xuong_do_da::cong::gan_lat::{chia, chu, lat_hop, lat_mot_o, PhanTu};
use xuong_do_da::cong::xuong_chu::{bang_chinh, xuong_chu};
use xuong_do_da::cong::VungDo;
use xuong_do_da::kieu::*;
use xuong_do_da::lat;
use xuong_kieu::kieu::*;
use xuong_phu::kieu::GhiPhu;
use xuong_phu::ngon::ke::KHOA_KE;

const CANH: f32 = 0.004;

/// Lưới rời (mỗi tam giác 3 đỉnh riêng) trong mặt z = 0, tam giác i có góc tại `goc[i]`.
fn soup(goc: &[(f32, f32)]) -> NhanVat {
    let mut nv = NhanVat::default();
    for (i, &(x, y)) in goc.iter().enumerate() {
        nv.dinh.extend([Vec3::new(x, y, 0.0), Vec3::new(x + CANH, y, 0.0), Vec3::new(x, y + CANH, 0.0)]);
        let b = 3 * i as u32;
        nv.tam.push([b, b + 1, b + 2]);
    }
    nv
}

/// Lưới mới: tam giác trong `lat` bị lật (đổi chỗ 2 đỉnh cuối → pháp tuyến đảo).
fn lat_bo(nv: &NhanVat, lat: &[usize]) -> Vec<Vec3> {
    let mut d = nv.dinh.clone();
    for &i in lat {
        d.swap(3 * i + 1, 3 * i + 2);
    }
    d
}

fn o(xuong: usize, tam: Vec3, tam_nhom: Vec<[u32; 3]>) -> VungDo {
    VungDo { vung: VungKhop::moi(xuong), tam_nghi: tam, ban_kinh: 0.07, tam_nhom, dinh_mom: vec![], ban_kinh_mom: 0.0 }
}

/// Bàn tay giả KHÔNG da: 4 ô "gốc ngón" + "cổ tay" có vùng = cả bàn, "khuỷu" vùng riêng ở x ≈ 1.
fn ban_tay() -> (NhanVat, Vec<VungDo>, usize) {
    let mut goc = Vec::new();
    for iy in 0..20 {
        for ix in 0..16 {
            goc.push((-0.01 + ix as f32 * 0.005, -0.08 + iy as f32 * 0.005));
        }
    }
    let n_ban = goc.len();
    for iy in 0..4 {
        for ix in 0..4 {
            goc.push((1.0 + ix as f32 * 0.005, iy as f32 * 0.005));
        }
    }
    let nv = soup(&goc);
    let ban: Vec<[u32; 3]> = nv.tam[..n_ban].to_vec();
    let mut vds: Vec<VungDo> = (0..4).map(|k| o(0, Vec3::new(0.02 * k as f32, 0.0, 0.0), ban.clone())).collect();
    vds.push(o(0, Vec3::new(0.03, -0.07, 0.0), ban));
    vds.push(o(0, Vec3::new(1.005, 0.005, 0.0), nv.tam[n_ban..].to_vec()));
    (nv, vds, n_ban)
}

fn lat_cu(nv: &NhanVat, vds: &[VungDo], moi: &[Vec3]) -> Vec<u32> {
    vds.iter().map(|v| lat::dem_lat(nv, &[], moi, &v.tam_nhom)).collect()
}

fn ngau(n: usize, so: usize, hat: u64) -> Vec<usize> {
    let mut s = hat;
    let mut v: Vec<usize> = (0..so).map(|_| { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (s >> 33) as usize % n }).collect();
    v.sort_unstable();
    v.dedup();
    v
}

#[test]
fn bao_toan_tong_va_tat_dinh() {
    let (nv, vds, _) = ban_tay();
    for hat in 1..20u64 {
        let ds = ngau(nv.tam.len(), 40, hat);
        let moi = lat_bo(&nv, &ds);
        let bat = lat_mot_o(&nv, &vds, &[], &moi);
        let tong: u32 = bat.iter().sum();
        assert_eq!(tong, lat_hop(&nv, &vds, &[], &moi), "hạt {hat}: Σ ô ≠ số lật khác nhau trong hợp");
        assert_eq!(tong as usize, ds.len(), "hạt {hat}: mọi tam giác lật đều thuộc một vùng");
        assert_eq!(bat, lat_mot_o(&nv, &vds, &[], &moi), "hạt {hat}: không tất định");
        assert!(bat.iter().zip(lat_cu(&nv, &vds, &moi)).all(|(a, b)| *a <= b), "bật phải ≤ tắt ở mọi ô");
    }
}

#[test]
fn hoa_theo_thu_tu_o() {
    let nv = soup(&[(0.0, 0.0), (0.01, 0.0)]);
    let vds = vec![o(0, Vec3::ZERO, nv.tam.clone()), o(0, Vec3::ZERO, nv.tam.clone())];
    assert_eq!(lat_mot_o(&nv, &vds, &[], &lat_bo(&nv, &[0, 1])), vec![2, 0]);
}

#[test]
fn pha_thu_khong_da_ve_tam_khop_gan_nhat() {
    let (nv, vds, n_ban) = ban_tay();
    assert!(lat_mot_o(&nv, &vds, &[], &nv.dinh).iter().all(|&x| x == 0));
    for (j, vd) in vds.iter().enumerate() {
        let c = |i: usize| (nv.dinh[3 * i] + nv.dinh[3 * i + 1] + nv.dinh[3 * i + 2]) / 3.0;
        let ung: Vec<usize> = if j < 5 { (0..n_ban).collect() } else { (n_ban..nv.tam.len()).collect() };
        let i = *ung.iter().min_by(|&&a, &&b| c(a).distance(vd.tam_nghi).total_cmp(&c(b).distance(vd.tam_nghi))).unwrap();
        let moi = lat_bo(&nv, &[i]);
        let mut mong = vec![0u32; vds.len()];
        mong[j] = 1;
        assert_eq!(lat_mot_o(&nv, &vds, &[], &moi), mong, "cấy lật ở vùng ô {j}: chỉ ô {j} tăng 1");
        let so_o_cu = lat_cu(&nv, &vds, &moi).iter().filter(|&&x| x > 0).count();
        assert_eq!(so_o_cu, if j < 5 { 5 } else { 1 }, "đường cũ: lật ở bàn bị đếm ở cả 5 ô bàn");
    }
}

// ---------- khung giả có xương phụ ----------
// 0 tay · 1 cai1 · 2 cai2 · 3 tro1 · 4 tro2 · 5 khuyu (gốc riêng) · 6 cai2_sua1 (Sua, ghi ngon cai1→cai2)
// 7 ke0, 8 ke1 (Sua, ghi KẼ tren tay, A = cai1, B = tro1, t = 0,25 / 0,75) · 9 tro1_xoan (Xoan, ghi xoan tren tro1)
const TEN: [&str; 10] = ["tay", "cai1", "cai2", "tro1", "tro2", "khuyu", "cai2_sua1", "ke0", "ke1", "tro1_xoan"];
const CHA: [Option<usize>; 10] = [None, Some(0), Some(1), Some(0), Some(3), None, Some(1), Some(0), Some(0), Some(3)];

/// Soup `n` tam giác; tam giác i đặt ở `goc[i]`, cả 3 đỉnh trọng số 1 trên xương `xuong[i]`.
fn nv_khung(goc: &[(f32, f32)], xuong: &[usize]) -> NhanVat {
    let mut nv = soup(goc);
    let x = (0..10)
        .map(|i| Xuong { ten: TEN[i].into(), cha: CHA[i], nghi: Mat4::from_translation(Vec3::new(0.01 * i as f32, 0.0, 0.0)), dai: 0.02,
                         lop: match i { 6..=8 => LopXuong::Sua, 9 => LopXuong::Xoan, _ => LopXuong::Chinh } })
        .collect();
    nv.khung = BoKhung::moi(x, vec![]).unwrap();
    let n = nv.dinh.len();
    nv.da = Some(Da { con_tro: (0..=n as u32).collect(), xuong: (0..n).map(|v| xuong[v / 3] as u32).collect(), trong_so: vec![1.0; n] });
    let s = |x: &str| x.to_string();
    let ds = vec![
        GhiPhu { loai: s("ngon"), tren: s("cai1"), duoi: Some(s("cai2")), ten: vec![s("cai2_sua1")], ..Default::default() },
        GhiPhu { loai: s("ngon"), tren: s("tay"), duoi: Some(s("cai1")), ten: vec![s("ke0"), s("ke1")], he_so: vec![0.25, 0.75],
                 bo_sung: BTreeMap::from([(KHOA_KE.to_string(), s("tro1"))]), ..Default::default() },
        GhiPhu { loai: s("xoan"), tren: s("tro1"), ten: vec![s("tro1_xoan")], ..Default::default() },
    ];
    GhiPhu::ghi_vao(&ds, &mut nv);
    nv
}

#[test]
fn quy_xuong_phu_ve_xuong_chinh() {
    let nv = nv_khung(&[(0.0, 0.0)], &[0]);
    assert_eq!(bang_chinh(&nv), vec![0, 1, 2, 3, 4, 5, 2, 1, 3, 3], "sửa → duoi; kẽ t ≤ ½ → A, t > ½ → B; xoắn → tren");
    let ch = bang_chinh(&nv);
    let mut ve = nv_khung(&[(0.0, 0.0)], &[0]);
    // đỉnh trộn: 0,3 cai2 + 0,3 cai2_sua1 (cùng về cai2) + 0,4 tro1 → xương chủ cai2 (0,6)
    ve.da = Some(Da { con_tro: vec![0, 3, 3, 3], xuong: vec![2, 6, 3], trong_so: vec![0.3, 0.3, 0.4] });
    assert_eq!(xuong_chu(&ve, &ch, &[0]), Some(2), "trọng số xương phụ cộng vào xương chính");
}

/// Ba ô (cai1, cai2, tro1), cùng chứa mọi tam giác; mọi tam giác nằm SÁT tâm ô tro1 (luật cũ sẽ giao hết cho tro1).
fn ba_o(nv: &NhanVat) -> Vec<VungDo> {
    let t = nv.tam.clone();
    vec![o(1, Vec3::new(0.05, 0.0, 0.0), t.clone()), o(2, Vec3::new(0.08, 0.0, 0.0), t.clone()), o(3, Vec3::new(0.0, 0.05, 0.0), t)]
}

fn khoa(t: &[u32; 3]) -> PhanTu {
    t.to_vec()
}

#[test]
fn xuong_chu_thang_khoang_cach() {
    // T0 cai2_sua1, T1 ke0, T2 ke1, T3 tro1_xoan, T4 tay (không ô) , T5 cai2 — mọi tam giác sát tâm ô tro1
    let nv = nv_khung(&[(0.0, 0.05); 6], &[6, 7, 8, 9, 0, 2]);
    let (ch, vds) = (bang_chinh(&nv), ba_o(&nv));
    let moi: Vec<PhanTu> = nv.tam.iter().map(khoa).collect();
    let c = chu(&nv, &ch, &vds, &[&moi, &moi, &moi]);
    let mong = [1, 0, 2, 2, 2, 1]; // ô: 0 = cai1, 1 = cai2, 2 = tro1; T4 (tay, không ô tổ tiên) → tâm gần nhất = tro1
    for (i, t) in nv.tam.iter().enumerate() {
        assert_eq!(c[&khoa(t)], mong[i], "tam giác {i}");
    }
    // ô cai2 KHÔNG đếm T5 → về tổ tiên cai1, không về tro1 dù tro1 gần hơn
    let it: Vec<PhanTu> = vec![khoa(&nv.tam[5])];
    assert_eq!(chu(&nv, &ch, &vds, &[&it, &[], &it])[&it[0]], 0);
    assert_eq!(chu(&nv, &ch, &vds, &[&moi, &moi, &moi]), c, "tất định");
}

#[test]
fn pha_thu_tung_loai_phan_tu() {
    // nền: 3 tam giác "tro1" (ô 2) mà cả 3 ô đều đếm; cấy thêm một phần tử thuộc xương của ô j → chỉ ô j tăng 1
    let nv = nv_khung(&[(0.0, 0.05), (0.01, 0.05), (0.02, 0.05), (0.03, 0.05), (0.04, 0.05), (0.05, 0.05)], &[3, 3, 3, 1, 2, 3]);
    let (ch, vds) = (bang_chinh(&nv), ba_o(&nv));
    let t = &nv.tam;
    let nen: Vec<PhanTu> = t[..3].iter().map(khoa).collect();
    let cap = |a: usize, b: usize| [t[a], t[b]].concat();
    let canh = |a: usize| vec![t[a][0], t[a][1]];
    // (tên, phần tử cấy, ô mong): tam giác/cạnh/cặp thuộc cai1 → ô 0, cai2 → ô 1, tro1 → ô 2
    let thu: Vec<(&str, PhanTu, usize)> = vec![
        ("tam cai1", khoa(&t[3]), 0), ("tam cai2", khoa(&t[4]), 1), ("tam tro1", khoa(&t[5]), 2),
        ("canh cai1", canh(3), 0), ("canh cai2", canh(4), 1), ("canh tro1", canh(5), 2),
        ("cap cai1+cai1", [t[3], t[3]].concat(), 0), ("cap cai2+tro1 (hoà 3/3 → xương nhỏ = cai2)", cap(4, 5), 1),
        ("cap tro1+tro1", cap(0, 5), 2),
    ];
    let truoc = chia(&nv, &ch, &vds, &[&nen, &nen, &nen]);
    assert_eq!(truoc, vec![0, 0, 3]);
    for (ten, p, j) in thu {
        let mut moi = nen.clone();
        moi.push(p);
        let sau = chia(&nv, &ch, &vds, &[&moi, &moi, &moi]);
        let d: Vec<i64> = sau.iter().zip(&truoc).map(|(a, b)| *a as i64 - *b as i64).collect();
        let mut mong = vec![0i64; 3];
        mong[j] = 1;
        assert_eq!(d, mong, "{ten}");
    }
}
