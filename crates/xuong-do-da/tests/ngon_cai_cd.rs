//! DA đợt 13 — chẩn đoán da NGÓN CÁI ở nắm tay mới (ô `thumb.01`/`thumb.02` trượt với `GOC_GON`). Chỉ đo, không đổi tư thế,
//! ngưỡng hay cách chấm. Mỗi số in một dòng `DO <khoá>=<số>`.
//! Chạy: `cargo test -p xuong-do-da --release --test ngon_cai_cd -- --ignored --nocapture --test-threads=1`.
#![allow(dead_code)]

mod chung_cong;
#[path = "nam_tay_cd/ctx.rs"]
mod ctx;
#[path = "ngon_cai_cd/dang_cai.rs"]
mod dang_cai;
#[path = "ngon_cai_cd/phan_ra.rs"]
mod phan_ra;

use ctx::Ca;
use dang_cai::{dat_cai, do_cai, in_cai, Goc, NAM};
use xuong_kieu::kieu::NhanVat;
use xuong_phu::kieu::{GhiPhu, LuatPhu};
use xuong_phu::ngon::{khop_ngon_voi, them_ngon, CauHinhNgon, CauHinhNgon2};

fn nvp() -> NhanVat {
    xuong_phu::cau_hinh::them_mac_dinh(&chung_cong::antonia()).unwrap()
}

/// `nvp()` rồi (nếu có `CAI_PR_RO="t0,t1,c0,c1,góc_lệch"`) áp luật rò lên da.
fn nvp_ro() -> NhanVat {
    let nvp = nvp();
    let Ok(s) = std::env::var("CAI_PR_RO") else { return nvp };
    let f: Vec<f64> = s.split(',').map(|x| x.trim().parse().unwrap()).collect();
    let ro = xuong_phu::ngon_cai::ro::CauHinhRo { doc: [f[0], f[1]], chia: [f[2], f[3]], goc_lech: f[4],
                                                  gat: f.get(5).copied().unwrap_or(0.0) };
    xuong_phu::ngon_cai::ro::don_ro(&nvp, &ro).unwrap().0
}

/// `GOC_GON` nhưng bỏ các luật có xương dưới mang tên VRM chứa một trong `bo` (chỉ để đối chứng trong test).
fn goc_gon_bo(nvp: &NhanVat, bo: &[&str]) -> NhanVat {
    let ch = CauHinhNgon::GOC_GON;
    let k = &nvp.khung;
    let vrm = |l: &LuatPhu| l.duoi.as_deref().and_then(|d| k.vi_tri(d)).and_then(|i| k.vrm_cua(i)).map(|t| t.ten()).unwrap_or("");
    let luat: Vec<LuatPhu> = khop_ngon_voi(k, ch.goc).into_iter().filter(|l| !bo.iter().any(|b| vrm(l).contains(b))).collect();
    let (mut ra, moi) = them_ngon(nvp, &luat, None, &ch).unwrap();
    let mut ghi = GhiPhu::doc_tu(nvp).unwrap();
    ghi.extend(moi);
    GhiPhu::ghi_vao(&ghi, &mut ra);
    ra
}

fn ca_ch(nvp: &NhanVat, ch: &CauHinhNgon) -> Ca {
    Ca::moi(nvp, ch)
}

/// Bảng ô ngón cái: cấu hình (tắt / GOC_GON / GOC_GON bỏ xương sửa ngón cái / bỏ từng khớp) × tư thế cổng; DQS.
#[test]
#[ignore = "chẩn đoán: --release -- --ignored --nocapture"]
fn cd_cau_hinh() {
    let nvp = nvp_ro();
    let ds: Vec<(&str, NhanVat)> = vec![
        ("tat", nvp.clone()),
        ("gg", xuong_phu::ngon::them_vao(&nvp, &CauHinhNgon::GOC_GON).unwrap()),
        ("gg_bo_cai", goc_gon_bo(&nvp, &["Thumb"])),
        ("gg_bo_cmc", goc_gon_bo(&nvp, &["ThumbMetacarpal"])),
        ("gg_bo_mcp", goc_gon_bo(&nvp, &["ThumbProximal"])),
        ("gg_bo_ip", goc_gon_bo(&nvp, &["ThumbDistal"])),
        ("gg_bo_cmc_mcp", goc_gon_bo(&nvp, &["ThumbMetacarpal", "ThumbProximal"])),
    ];
    for (ten, nv) in &ds {
        let mut ca = Ca::moi(nv, &CauHinhNgon::default());
        println!("===== {ten}: {} xương, lệch tái tạo tư thế {:.2e}", ca.nv.khung.so_xuong(), dang_cai::lech_tai_tao(&ca));
        in_cai(ten, &do_cai(&ca, &ca.dang(&ca.tt_nam)));
        if *ten == "gg" || *ten == "tat" {
            let mut g = xuong_da::kieu::tao(xuong_da::kieu::CachGan::Dqs);
            g.chuan_bi(&ca.nv);
            ca.gan = g;
            in_cai(&format!("{ten}_dqs"), &do_cai(&ca, &ca.dang(&ca.tt_nam)));
        }
    }
}

/// Tư thế đối chứng: chỉ một khớp cái quay; CMC từng thành phần; (TẮT và GOC_GON).
#[test]
#[ignore = "chẩn đoán: --release -- --ignored --nocapture"]
fn cd_tu_the() {
    let nvp = nvp_ro();
    let z = [0.0; 3];
    let [cmc, mcp, ip] = NAM;
    let ds: [(&str, Goc); 8] = [
        ("nam", NAM), ("chi_cmc", [cmc, z, z]), ("chi_mcp", [z, mcp, z]), ("chi_ip", [z, z, ip]),
        ("cmc_xoan", [[cmc[0], 0.0, 0.0], mcp, ip]), ("cmc_gap", [[0.0, cmc[1], 0.0], mcp, ip]),
        ("cmc_dang", [[0.0, 0.0, cmc[2]], mcp, ip]), ("cmc_khong_dang", [[cmc[0], cmc[1], 0.0], mcp, ip]),
    ];
    for (tc, ch) in [("tat", CauHinhNgon::default()), ("gg", CauHinhNgon::GOC_GON)] {
        let ca = ca_ch(&nvp, &ch);
        for (tt, g) in &ds {
            println!("===== {tc} · {tt}");
            in_cai(&format!("{tc}_{tt}"), &do_cai(&ca, &ca.dang(&dat_cai(&ca, g))));
        }
    }
}

/// Quét dạng CMC 0 → −38,8° (xoắn, gập CMC và MCP/IP như nắm tay) và xoắn CMC 0 → 11,7°.
#[test]
#[ignore = "chẩn đoán: --release -- --ignored --nocapture"]
fn cd_quet() {
    let nvp = nvp();
    let [cmc, mcp, ip] = NAM;
    for (tc, ch) in [("tat", CauHinhNgon::default()), ("gg", CauHinhNgon::GOC_GON)] {
        let ca = ca_ch(&nvp, &ch);
        for f in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let g = [[cmc[0], cmc[1], cmc[2] * f], mcp, ip];
            for (ten, c, _) in do_cai(&ca, &ca.dang(&dat_cai(&ca, &g))).iter().filter(|x| !x.0.starts_with("thumb.03")) {
                println!("DO {tc}_dang{:.1}_{ten}_V={:.4}", cmc[2] * f, c.v_v0);
                println!("DO {tc}_dang{:.1}_{ten}_loi={:.2}", cmc[2] * f, c.loi_mm);
            }
        }
    }
}

/// Quét luật rò (`ngon_cai::ro`): `CAI_RO="nền,t0,t1,c0,c1,góc_lệch[,gắt[,bỏ_lệch]];..."` (nền 0 = tắt ngón, 1 = GOC_GON,
/// 2 = GOC_KE2; bỏ_lệch = số khớp đầu chuỗi lệch bỏ xương sửa). In ô ngón cái + `f_index.01`
/// + tóm tắt 30 ô nắm tay + số đỉnh đổi mỗi chuỗi.
#[test]
#[ignore = "chẩn đoán: --release -- --ignored --nocapture"]
fn cd_ro() {
    use xuong_phu::ngon_cai::{ro::{don_ro, CauHinhRo}, them_vao, CauHinhNgonCai};
    let nvp = nvp();
    let s = std::env::var("CAI_RO").unwrap_or("1,0,0,0,0,0;1,0.5,0.9,0.3,0.6,0".into());
    for c in s.split(';').filter(|x| !x.trim().is_empty()) {
        let f: Vec<f64> = c.split(',').map(|x| x.trim().parse().unwrap()).collect();
        let ro = CauHinhRo { doc: [f[1], f[2]], chia: [f[3], f[4]], goc_lech: f[5], gat: f.get(6).copied().unwrap_or(0.0) };
        let co_so = match f[0] as i32 {
            0 => CauHinhNgon2::default(),
            1 => CauHinhNgon2 { ngon: CauHinhNgon::GOC_GON, ..Default::default() },
            _ => CauHinhNgon2::GOC_KE2,
        };
        let dem = don_ro(&nvp, &ro).unwrap().1;
        let bo_lech = f.get(7).map_or(0, |&x| x as usize);
        let ch = CauHinhNgonCai { co_so, ro, bo_lech, goc_lech: 0.3 };
        let ca = Ca::moi(&them_vao(&nvp, &ch).unwrap(), &CauHinhNgon::default());
        let d = ca.dang(&ca.tt_nam);
        let o = dang_cai::do_loc(&ca, &d, false);
        println!("===== [{c}] đỉnh đổi mỗi chuỗi {dem:?}\n  {}", dang_cai::tom(&o));
        println!("DO ro[{c}]_nam_dat={}", o.iter().filter(|x| x.2.is_empty()).count());
        let muc: Vec<_> = o.into_iter().filter(|x| x.0.starts_with("thumb") || x.0.starts_with("f_index.01")).collect();
        in_cai(&format!("ro[{c}]"), &muc);
    }
}

/// Phân rã V / lồi / giãn2 của ô `thumb.01`, `thumb.02` (hai tay) ở tư thế cổng: TẮT và GOC_GON.
/// `CAI_PR_TT=chi_cmc` dùng tư thế chỉ CMC.
#[test]
#[ignore = "chẩn đoán: --release -- --ignored --nocapture"]
fn cd_phan_ra() {
    let nvp = nvp_ro();
    for (tc, ch) in [("tat", CauHinhNgon::default()), ("gg", CauHinhNgon::GOC_GON)] {
        let ca = ca_ch(&nvp, &ch);
        let d = match std::env::var("CAI_PR_TT").as_deref() {
            Ok("chi_cmc") => ca.dang(&dat_cai(&ca, &[NAM[0], [0.0; 3], [0.0; 3]])),
            Ok("chi_mcp") => ca.dang(&dat_cai(&ca, &[[0.0; 3], NAM[1], [0.0; 3]])),
            _ => ca.dang(&ca.tt_nam),
        };
        for (ten, s, vd) in ca.o.iter().filter(|(t, _, _)| t.starts_with("thumb.01") || t.starts_with("thumb.02")) {
            phan_ra::phan_ra(&ca, &d, *s as usize, ten, vd, &format!("pr_{tc}_{ten}"));
        }
    }
}
