//! Đếm MỘT LẦN theo ô trên ANTONIA (#14, + `GOC_GON`, + `GOC_KE`; LBS, k = 6) — chạy release (~1–2 phút):
//! - tắt hai cờ = `chay_cong` đường cũ từng bit; chỉ bật lật → chỉ `lat` đổi; bật cả hai → chỉ 5 số đếm đổi, mỗi số ≤ tắt;
//! - bảo toàn 17 tư thế × 5 chỉ số: Σ bật theo ô = số phần tử khác nhau trong hợp;
//! - bất biến ngón cái (nắm tay): phần tử có xương chủ thuộc chuỗi ngón cái và có ô ngón cái đếm nó → về ô ngón cái;
//! - phá thử: lật thật (phản chiếu một đỉnh) + cấy phần tử (tam giác bẹp, cạnh nếp, cặp xuyên) ở vùng riêng của 5 ô gốc
//!   ngón ×2 bên (cả `thumb.01`) và 2 ô ngoài bàn tay → đúng ô đó tăng.
//!
//! Chạy: `cargo test -p xuong-do-da --release --test dem_mot_o -- --nocapture --test-threads=1`.

mod chung_cong;

use chung_cong::{antonia, lbs};
use xuong_do_da::cong::gan_lat::{chia, chu, dem_mot_o, hop, tap_o, PhanTu, TEN_CHI_SO};
use xuong_do_da::cong::xuong_chu::{bang_chinh, xuong_chu};
use xuong_do_da::cong::{cat::cat_nhan_vat, chay_cong, chay_cong_k, chuan_bi_vung, gan_tu_the, CauHinhCong, VungDo};
use xuong_do_da::kieu::*;
use xuong_do_da::tu_the_chuan;
use xuong_kieu::kieu::*;
use xuong_phu::ngon::{them_vao, CauHinhNgon};

const CA5: [bool; 5] = [true; 5];

struct Tt {
    ten: String,
    vds: Vec<VungDo>,
    moi: Vec<Vec3>,
    m: Vec<Mat4>,
}

fn cau_hinh() -> Vec<(&'static str, NhanVat)> {
    let nvp = xuong_phu::cau_hinh::them_mac_dinh(&antonia()).unwrap();
    let gg = them_vao(&nvp, &CauHinhNgon::GOC_GON).unwrap();
    let gk = them_vao(&nvp, &CauHinhNgon::GOC_KE).unwrap();
    vec![("mac_dinh", nvp), ("goc_gon", gg), ("goc_ke", gk)]
}

fn dung(nvk: &NhanVat) -> Vec<Tt> {
    let g = lbs(nvk);
    let phu = xuong_phu::chuoi::mac_dinh();
    tu_the_chuan::bo_17(nvk).unwrap().iter().map(|t| {
        let (moi, _, m) = gan_tu_the(nvk, g.as_ref(), &phu, t).unwrap();
        Tt { ten: t.ten.clone(), vds: t.vung.iter().map(|v| chuan_bi_vung(nvk, v)).collect(), moi, m }
    }).collect()
}

fn ch(lat: bool, khac: bool) -> CauHinhCong {
    CauHinhCong { lat_mot_o: lat, dem_mot_o: khac, ..Default::default() }
}

fn dem(c: &ChiSo) -> [u32; 5] {
    [c.lat, c.xuyen_them, c.nep_moi, c.gian2, c.bep05]
}

fn khong_dem(c: &ChiSo) -> ChiSo {
    ChiSo { lat: 0, xuyen_them: 0, nep_moi: 0, gian2: 0, bep05: 0, ..c.clone() }
}

fn ten(nvk: &NhanVat, i: usize) -> &str {
    &nvk.khung.xuong[i].ten
}

#[test]
#[cfg_attr(debug_assertions, ignore = "chạy bằng --release")]
fn tat_trung_bit_bat_bao_toan_va_ngon_cai() {
    let phu = xuong_phu::chuoi::mac_dinh();
    for (cfg, nv) in cau_hinh() {
        let nvk = cat_nhan_vat(&nv, 6);
        let g = lbs(&nvk);
        for cap in [CapCong::N, CapCong::P] {
            let tat = chay_cong_k(&nv, &lbs, &phu, cap, &CauHinhCong::default());
            assert_eq!(tat.o, chay_cong(&nvk, g.as_ref(), &phu, cap).o, "{cfg}: tắt ≠ đường cũ");
            let (l, c5) = (chay_cong_k(&nv, &lbs, &phu, cap, &ch(true, false)), chay_cong_k(&nv, &lbs, &phu, cap, &ch(true, true)));
            assert_eq!(tat.chung, c5.chung);
            for ((a, b), c) in tat.o.iter().zip(&l.o).zip(&c5.o) {
                assert_eq!(ChiSo { lat: 0, ..a.chi_so.clone() }, ChiSo { lat: 0, ..b.chi_so.clone() }, "chỉ lật: chỉ số khác đổi");
                assert_eq!(b.chi_so.lat, c.chi_so.lat);
                assert_eq!((khong_dem(&a.chi_so), &a.nguong), (khong_dem(&c.chi_so), &c.nguong));
                assert!(dem(&c.chi_so).iter().zip(dem(&a.chi_so)).all(|(x, y)| *x <= y), "{cfg} {}/{}: bật > tắt", a.tu_the, a.vung);
            }
            if cap == CapCong::N {
                continue;
            }
            let chinh = bang_chinh(&nvk);
            let mut pos = 0;
            for t in dung(&nvk) {
                let n = t.vds.len();
                let h = hop(&nvk, &t.vds, &t.m, &t.moi, CA5);
                for k in 0..5 {
                    let s: u32 = c5.o[pos..pos + n].iter().map(|o| dem(&o.chi_so)[k]).sum();
                    assert_eq!(s as usize, h[k], "{cfg} {}: Σ {} ≠ hợp", t.ten, TEN_CHI_SO[k]);
                }
                if t.ten == "nam_tay" {
                    ngon_cai(&nvk, &chinh, &t, cfg);
                }
                pos += n;
            }
            println!("{cfg}: tắt = đường cũ; bảo toàn 17 tư thế × 5 chỉ số; bất biến ngón cái");
        }
    }
}

/// Phần tử có xương chủ (đã quy về chính) thuộc chuỗi ngón cái + có ô ngón cái trong ứng viên → ô chủ là ngón cái.
fn ngon_cai(nvk: &NhanVat, chinh: &[usize], t: &Tt, cfg: &str) {
    let tap = tap_o(nvk, &t.vds, &t.m, &t.moi, CA5);
    let cai = |i: usize| ten(nvk, i).contains("thumb");
    let (mut so, mut sai) = (0, Vec::new());
    for k in 0..5 {
        let cot: Vec<&[PhanTu]> = tap.iter().map(|r| r[k].as_slice()).collect();
        for (p, j) in chu(nvk, chinh, &t.vds, &cot) {
            let Some(x) = xuong_chu(nvk, chinh, &p) else { continue };
            let co_o_cai = (0..t.vds.len()).any(|q| cai(t.vds[q].vung.xuong) && cot[q].contains(&p));
            if cai(x) && co_o_cai {
                so += 1;
                if !cai(t.vds[j].vung.xuong) {
                    sai.push(format!("{} {} → {}", TEN_CHI_SO[k], ten(nvk, x), ten(nvk, t.vds[j].vung.xuong)));
                }
            }
        }
    }
    println!("  {cfg} nắm tay: {so} phần tử xương chủ ngón cái có ô ngón cái; về ô khác: {}", sai.len());
    assert!(sai.is_empty(), "{cfg}: {:?}", &sai[..sai.len().min(10)]);
}

/// Ô đích phá thử: (tư thế, chỉ số ô).
fn dich(nvk: &NhanVat, tts: &[Tt]) -> Vec<(usize, usize)> {
    let mut d = Vec::new();
    let nam = tts.iter().position(|t| t.ten == "nam_tay").unwrap();
    for (j, v) in tts[nam].vds.iter().enumerate() {
        let s = ten(nvk, v.vung.xuong);
        if s.contains(".01.") {
            d.push((nam, j));
        }
    }
    for ten_tt in ["khuyu_90", "goi_120"] {
        d.push((tts.iter().position(|t| t.ten == ten_tt).unwrap(), 0));
    }
    d
}

/// Tam giác của ô j có trọng số trên xương ô lớn nhất (vùng riêng của ô), không chung đỉnh với `tranh`.
fn tam_rieng(nvk: &NhanVat, chinh: &[usize], vd: &VungDo, tranh: Option<&[u32; 3]>) -> Option<[u32; 3]> {
    let da = nvk.da.as_ref().unwrap();
    let w = |t: &[u32; 3]| t.iter().map(|&v| { let (x, w) = da.hang(v as usize); x.iter().zip(w).filter(|(x, _)| chinh[**x as usize] == vd.vung.xuong).map(|(_, w)| *w as f64).sum::<f64>() }).sum::<f64>();
    vd.tam_nhom.iter().filter(|t| tranh.is_none_or(|u| !t.iter().any(|v| u.contains(v))))
        .filter(|t| xuong_chu(nvk, chinh, &t[..]) == Some(vd.vung.xuong)).max_by(|a, b| w(a).total_cmp(&w(b))).copied()
}

fn phan_chieu(moi: &mut [Vec3], t: &[u32; 3], k: usize) {
    let (p, a, b) = (moi[t[k] as usize].as_dvec3(), moi[t[(k + 1) % 3] as usize].as_dvec3(), moi[t[(k + 2) % 3] as usize].as_dvec3());
    let u = (b - a).normalize();
    moi[t[k] as usize] = (2.0 * (a + u * (p - a).dot(u)) - p).as_vec3();
}

#[test]
#[cfg_attr(debug_assertions, ignore = "chạy bằng --release")]
fn pha_thu_antonia() {
    for (cfg, nv) in cau_hinh() {
        let nvk = cat_nhan_vat(&nv, 6);
        let chinh = bang_chinh(&nvk);
        let tts = dung(&nvk);
        for (it, j) in dich(&nvk, &tts) {
            let t = &tts[it];
            let vd = &t.vds[j];
            let nhan = format!("{cfg} {}/{}", t.ten, ten(&nvk, vd.vung.xuong));
            let t1 = tam_rieng(&nvk, &chinh, vd, None).unwrap_or_else(|| panic!("{nhan}: không có tam giác riêng"));
            // (1) lật thật: phản chiếu một đỉnh của t1 (nếu t1 chưa lật), Δ ô j ≥ 1 và Σ Δ = Δ hợp
            let truoc = dem_mot_o(&nvk, &chinh, &t.vds, &t.m, &t.moi, [true, false, false, false, false]);
            let h0 = hop(&nvk, &t.vds, &t.m, &t.moi, [true, false, false, false, false])[0];
            let lat_sau = (0..3).find_map(|k| {
                let mut m2 = t.moi.clone();
                phan_chieu(&mut m2, &t1, k);
                let l = tap_o(&nvk, std::slice::from_ref(vd), &t.m, &m2, [true, false, false, false, false]);
                let tap0 = tap_o(&nvk, std::slice::from_ref(vd), &t.m, &t.moi, [true, false, false, false, false]);
                (l[0][0].contains(&t1.to_vec()) && !tap0[0][0].contains(&t1.to_vec())).then_some(m2)
            });
            if let Some(m2) = lat_sau {
                let sau = dem_mot_o(&nvk, &chinh, &t.vds, &t.m, &m2, [true, false, false, false, false]);
                let h1 = hop(&nvk, &t.vds, &t.m, &m2, [true, false, false, false, false])[0];
                let ds: i64 = sau.iter().zip(&truoc).map(|(a, b)| a[0] as i64 - b[0] as i64).sum();
                assert_eq!(ds, h1 as i64 - h0 as i64, "{nhan}: Σ Δ ≠ Δ hợp");
                assert!(sau[j][0] > truoc[j][0], "{nhan}: cấy lật nhưng ô không tăng");
            } else {
                println!("  {nhan}: tam giác riêng đã lật sẵn, bỏ phần lật thật");
            }
            // (2) cấy phần tử vào mọi ô có tam giác trong vùng (như đường cũ sẽ đếm)
            let t2 = tam_rieng(&nvk, &chinh, vd, Some(&t1));
            let tap = tap_o(&nvk, &t.vds, &t.m, &t.moi, CA5);
            let co = |q: usize, tt: &[[u32; 3]]| tt.iter().all(|x| t.vds[q].tam_nhom.contains(x));
            let mut cay: Vec<(usize, PhanTu, Vec<[u32; 3]>)> = vec![(4, t1.to_vec(), vec![t1])];
            let canh = (0..3).map(|e| vec![t1[e].min(t1[(e + 1) % 3]), t1[e].max(t1[(e + 1) % 3])])
                .find(|c| xuong_chu(&nvk, &chinh, c) == Some(vd.vung.xuong));
            if let Some(c) = canh {
                cay.push((2, c, vec![t1]));
            }
            if let Some(t2) = t2 {
                let (a, b) = if t1 <= t2 { (t1, t2) } else { (t2, t1) };
                cay.push((1, [a, b].concat(), vec![t1, t2]));
            }
            for (k, p, can) in cay {
                let mut cot: Vec<Vec<PhanTu>> = tap.iter().map(|r| r[k].clone()).collect();
                if cot.iter().any(|c| c.contains(&p)) {
                    continue; // đã có sẵn
                }
                let truoc = chia(&nvk, &chinh, &t.vds, &cot.iter().map(|c| c.as_slice()).collect::<Vec<_>>());
                for (_, c) in cot.iter_mut().enumerate().filter(|(q, _)| co(*q, &can)) {
                    c.push(p.clone());
                }
                let sau = chia(&nvk, &chinh, &t.vds, &cot.iter().map(|c| c.as_slice()).collect::<Vec<_>>());
                let d: Vec<i64> = sau.iter().zip(&truoc).map(|(a, b)| *a as i64 - *b as i64).collect();
                let mut mong = vec![0i64; d.len()];
                mong[j] = 1;
                assert_eq!(d, mong, "{nhan}: cấy {} không về đúng ô", TEN_CHI_SO[k]);
            }
            println!("  PHA {nhan}: đúng ô");
        }
    }
}
