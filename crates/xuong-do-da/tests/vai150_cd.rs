//! DA-5.2 đợt 13 "vai 150°" (chỉ IN). `vai150_chan_doan`: tam giác bẹp/giãn, cạnh max/min theo vùng (nách/đỉnh vai/trước/
//! sau × thân/tay) và trọng số chính; V theo lát; tư thế cổng so với nhịp vai (`vai_150_chia_don`). `vai17_quet`: cổng P+N
//! cho #14, #16, `DE_XUAT_17`, quét `VAI17_RONG`/`VAI17_QUET`. `vai_loi_chan_doan`, `vai90_v_chan_doan`: lồi và V vai 90°.
//! Chạy: `cargo test -p xuong-do-da --release --test vai150_cd -- --ignored --nocapture --test-threads=1`.
mod chung_cong;
#[path = "vai150_cd/hinh.rs"]
mod hinh;
#[path = "vai150_cd/chan_doan.rs"]
mod chan_doan;
#[path = "vai150_cd/quet.rs"]
mod quet;

use chan_doan::{chan_doan, goc_xuong};
use chung_cong::{antonia, lbs};
use hinh::{hai_nv, loai_xuong, tu_the_nv, Hinh, LOAI, VUNG};
use quet::in_bien_the;
use xuong_do_da::cong::cat::cat_nhan_vat;
use xuong_do_da::cong::{chay_cong_k, chuan_bi_vung, gan_tu_the, CauHinhCong};
use xuong_do_da::kieu::{CapCong, VungKhop};
use xuong_phu::kieu::XuongPhu;

#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn vai150_chan_doan() {
    let (phu, khong, [nv14, nv16], nv0) = (xuong_phu::chuoi::mac_dinh(), Vec::<Box<dyn XuongPhu>>::new(), hai_nv(), cat_nhan_vat(&antonia(), 6));
    for phai in [false, true] {
        for ten in ["vai_150", "vai_150_chia_don", "vai_90"] {
            println!("XUONG {ten} {} | {}", if phai { "R" } else { "L" }, goc_xuong(&nv16, &tu_the_nv(&nv16, ten), phai));
        }
        chan_doan("khong_phu", &nv0, &khong, &tu_the_nv(&nv0, "vai_150"), phai);
        chan_doan("#14", &nv14, &phu, &tu_the_nv(&nv14, "vai_150"), phai);
        chan_doan("#16", &nv16, &phu, &tu_the_nv(&nv16, "vai_150"), phai);
        chan_doan("#16 chia_don", &nv16, &phu, &tu_the_nv(&nv16, "vai_150_chia_don"), phai);
        chan_doan("khong chia_don", &nv0, &khong, &tu_the_nv(&nv0, "vai_150_chia_don"), phai);
    }
}

/// `VAI17_QUET="α,β,γ;…"` (mặc định một bộ nhỏ); `VAI17_TOAN=1` → giải K toàn thân thay vì đoạn chi.
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn vai17_quet() {
    use xuong_phu::can::CachCan;
    let goc = antonia();
    let phu = xuong_phu::chuoi::mac_dinh();
    let nv14 = xuong_phu::cau_hinh::them_mac_dinh(&goc).unwrap();
    let n14 = [CapCong::P, CapCong::N].map(|c| chay_cong_k(&nv14, &lbs, &phu, c, &CauHinhCong::default()));
    in_bien_the("#14", &nv14, &n14);
    let nv16 = xuong_phu::cau_hinh_16::them_theo_16(&goc, &xuong_phu::cau_hinh_16::DE_XUAT_16).unwrap();
    in_bien_the("#16", &nv16, &n14);
    let d17 = xuong_phu::cau_hinh_17::them_theo_17(&goc, &xuong_phu::cau_hinh_17::DE_XUAT_17).unwrap();
    in_bien_the("DE_XUAT_17", &d17, &n14);
    for r in std::env::var("VAI17_RONG").unwrap_or_default().split(',').filter_map(|x| x.trim().parse::<f64>().ok()) {
        for doan in [false, true] {
            let co_so = xuong_phu::cau_hinh::CauHinhPhu { rong_cau: r, ..Default::default() };
            let ch = xuong_phu::cau_hinh_16::CauHinhPhu16 { co_so, doi_xung: false, k_doan_chi: doan };
            in_bien_the(&format!("rong_cau {r} doan {doan}"), &xuong_phu::cau_hinh_16::them_theo_16(&goc, &ch).unwrap(), &n14);
        }
    }
    let ds = std::env::var("VAI17_QUET").unwrap_or_else(|_| "0,0,1;0,0.5,1;-0.5,0.5,1;0,0,2".into());
    let cach = if std::env::var("VAI17_TOAN").is_ok() { CachCan::ToanThan } else { CachCan::DoanChi };
    for h in ds.split(';').filter(|s| !s.trim().is_empty()) {
        let v: Vec<f64> = h.split(',').map(|x| x.trim().parse().unwrap()).collect();
        let nv = xuong_phu::cau_hinh_17::dat_hinh_cau(&nv16, [v[0], v[1], v[2]], 0.10, cach).unwrap();
        in_bien_the(&format!("hinh {h} {cach:?}"), &nv, &n14);
    }
}

/// Lồi: đỉnh có r1 − r0 lớn nhất (vùng, t, loại trọng số chính) + số đỉnh vượt `nguong` mm theo vùng — #14 và #16.
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn vai_loi_chan_doan() {
    let (phu, [nv14, nv16]) = (xuong_phu::chuoi::mac_dinh(), hai_nv());
    for (tt, phai, nguong) in [("vai_90", false, 3.25), ("vai_90", true, 0.63), ("vai_150", true, 2.21)] {
        for (ten, nv) in [("#14", &nv14), ("#16", &nv16)] {
            let (i, h) = Hinh::moi(&nv.khung, phai);
            let (dinh, tg, _) = gan_tu_the(nv, lbs(nv).as_ref(), &phu, &tu_the_nv(nv, tt)).unwrap();
            let vd = chuan_bi_vung(nv, &VungKhop::moi(i));
            let (c0, c1) = (vd.tam_nghi.as_dvec3(), tg[i].w_axis.truncate().as_dvec3());
            let loai = loai_xuong(&nv.khung, i);
            let da = nv.da.as_ref().unwrap();
            let lv = |v: usize| { let (x, w) = da.hang(v); let mut s = [0f64; 4];
                x.iter().zip(w).for_each(|(&b, &w)| s[loai[b as usize]] += w as f64); (0..4).max_by(|&a, &b| s[a].total_cmp(&s[b])).unwrap() };
            let mut dem = [0u32; 8];
            let mut best = (f64::MIN, 0usize);
            for &v in &vd.dinh_mom {
                let v = v as usize;
                let p0 = nv.dinh[v].as_dvec3();
                let r0 = (p0 - c0).length();
                if r0 >= vd.ban_kinh_mom as f64 { continue; }
                let d = ((dinh[v].as_dvec3() - c1).length() - r0) * 1000.0;
                if d > nguong { dem[h.vung(p0).0] += 1; }
                if d > best.0 { best = (d, v); }
            }
            let (g, t) = h.vung(nv.dinh[best.1].as_dvec3());
            let ds: Vec<String> = (0..8).filter(|&g| dem[g] > 0).map(|g| format!("{}:{}", VUNG[g], dem[g])).collect();
            println!("LOI {tt} {} {ten} max {:.2} mm tai {} t {t:.2} w {} | dinh > {nguong} mm: {}", if phai { "R" } else { "L" },
                     best.0, VUNG[g], LOAI[lv(best.1)], ds.join(" "));
        }
    }
}

/// Vai 90°: V có nắp (cổng) so với ΔV không nắp theo vùng — #14 và #16.
#[test]
#[ignore = "nặng: --release -- --ignored --nocapture"]
fn vai90_v_chan_doan() {
    let (phu, [nv14, nv16]) = (xuong_phu::chuoi::mac_dinh(), hai_nv());
    for (phai, (ten, nv)) in [false, true].into_iter().flat_map(|p| [(p, ("90 #14", &nv14)), (p, ("90 #16", &nv16))]) {
        chan_doan(ten, nv, &phu, &tu_the_nv(nv, "vai_90"), phai);
    }
}
