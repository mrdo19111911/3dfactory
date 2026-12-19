//! Test: các đường NHANH của đi bộ (thoát sớm `chac_bi_tu_choi`, đặt chân/đo góc nhanh `dat_nhanh`, dựng nền một
//! lần + bỏ tay ở lần thử bị bỏ của `di_bo_giu_co_chan`) trùng TỪNG BIT đường chậm / bản gốc.
//! `CHAM` bật = đường chậm: không thoát sớm, `dat_chan_khung`/`dat_chan`/`goc_khop` gốc của xuong-dong-ik.

use std::cell::Cell;

use super::{chan, di_bo, di_bo_buoc, di_bo_giu_co_chan};
use crate::kieu::{bang_gioi_han, kiem_chuyen_dong, BoKhung, DongTacRa, LoiDong, ThamSoBuoc, ThamSoDiBo};

thread_local! {
    /// Bật = chạy đường chậm (gốc).
    pub(crate) static CHAM: Cell<bool> = const { Cell::new(false) };
}

const SAI: [f64; 6] = [0.65, 0.70, 0.75, 0.80, 0.85, 0.90];
const NHIP: [(f64, f64); 4] = [(1.2, 30.0), (1.6, 24.0), (1.2, 60.0), (1.0, 24.0)];

fn chay(k: &BoKhung, ts: &ThamSoDiBo, gc: bool, cham: bool) -> Result<DongTacRa, LoiDong> {
    CHAM.with(|c| c.set(cham));
    let r = if gc { di_bo_giu_co_chan(k, ts) } else { di_bo(k, ts) };
    CHAM.with(|c| c.set(false));
    r
}

/// Bản gốc của `di_bo_giu_co_chan` (mỗi lần thử dựng cả clip từ đầu, tay + meta mọi lần), trên đường chậm.
fn giu_co_chan_goc(k: &BoKhung, ts: &ThamSoDiBo) -> Result<DongTacRa, LoiDong> {
    let bang: Vec<_> = bang_gioi_han()
        .into_iter()
        .filter(|g| matches!(g.ten.ten().trim_start_matches("left").trim_start_matches("right"), "UpperLeg" | "LowerLeg" | "Foot" | "Toes"))
        .collect();
    CHAM.with(|c| c.set(true));
    let mut ra = None;
    for phang in [0.30, 0.25, 0.20, 0.15, 0.10, 0.05] {
        let r = di_bo_buoc(k, ts, &ThamSoBuoc { phang, ..chan::tham_so_buoc() });
        let mut r = match r {
            Ok(r) => r,
            Err(e) => {
                CHAM.with(|c| c.set(false));
                return Err(e);
            }
        };
        let vuot = kiem_chuyen_dong(k, &r.cd, &bang).iter().map(|v| v.do_vuot).fold(0.0, f64::max);
        r.cd.meta.insert("ti_le_phang".into(), format!("{phang:?}"));
        r.cd.meta.insert("giu_co_chan_ton".into(), format!("{vuot:?}"));
        ra = Some(r);
        if vuot <= 0.5 {
            break;
        }
    }
    CHAM.with(|c| c.set(false));
    ra.ok_or_else(|| LoiDong::ThamSoSai("không dựng được".into()))
}

/// So hai kết quả: cùng Ok/Err; Ok thì chuyển động + khoảng chạm giống từng bit.
fn giong(a: Result<DongTacRa, LoiDong>, b: Result<DongTacRa, LoiDong>, mo_ta: &str) -> bool {
    assert!(a.is_ok() == b.is_ok(), "{mo_ta}: một đường lỗi");
    match (a, b) {
        (Ok(a), Ok(b)) => {
            assert!(a.cd == b.cd, "{mo_ta}: chuyển động khác");
            assert!(format!("{:?}", a.cham) == format!("{:?}", b.cham), "{mo_ta}: khoảng chạm khác");
            true
        }
        _ => false,
    }
}

fn so_khung(ten: &str, k: &BoKhung) -> usize {
    let mut so_ca = 0;
    // Debug chậm ~6×: chỉ bộ rút gọn (đủ cả hai nhánh); đủ bộ ở `cargo test --release`.
    let (sai, nhip): (&[f64], &[(f64, f64)]) = if cfg!(debug_assertions) { (&[0.65, 0.85], &NHIP[..2]) } else { (&SAI, &NHIP) };
    for &sai in sai {
        for &(toc, fps) in nhip {
            let ts = ThamSoDiBo { toc_do: toc, sai_buoc: sai, fps, tai_cho: true, goi_tru: false };
            for gc in [false, true] {
                let mo_ta = format!("{ten} sải {sai} v {toc} {fps} fps giu_co_chan={gc}");
                so_ca += usize::from(giong(chay(k, &ts, gc, false), chay(k, &ts, gc, true), &mo_ta));
            }
            // bản gốc của vòng thử `giu_co_chan` (không dùng chung nền, không bỏ tay)
            so_ca += usize::from(giong(chay(k, &ts, true, false), giu_co_chan_goc(k, &ts), &format!("{ten} sải {sai} {fps} fps: giu_co_chan khác bản gốc")));
        }
    }
    so_ca
}

/// Khung giả: nhanh = chậm, và `di_bo_giu_co_chan` = vòng thử bản gốc, từng bit.
#[test]
fn nhanh_trung_bit_cham() {
    let mut tong = 0;
    for (ten, k) in crate::gia::cac_khung_gia() {
        tong += so_khung(ten, &k);
    }
    eprintln!("khung giả: {tong} ca trùng bit");
    assert!(tong > 0);
}

/// Khung THẬT (antonia_e từ newcharmorph) cùng bộ ca. Thiếu nguồn → in lý do và bỏ qua (không im lặng).
#[test]
fn khung_that_trung_bit() {
    use xuong_kieu::kieu::TuyChonDung;
    use xuong_nguon::dung::tu_newcharmorph;
    let goc = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..").join("..");
    let tep = xuong_nguon::doc_ncm::tep_mac_dinh(&goc);
    let tham_so = goc.join("newcharmorph").join("du_lieu").join("tham_so_makima.json");
    eprintln!("khung thật: nguồn {} ; tham số {}", tep.display(), tham_so.display());
    let Ok(nv) = xuong_nguon::doc_ncm::nap(&tep) else { return eprintln!("khung thật: BỎ QUA (không nạp được nguồn)") };
    let Ok(ts) = xuong_nguon::tham_so::nap(&tham_so) else { return eprintln!("khung thật: BỎ QUA (không nạp được tham số)") };
    let Ok(kq) = tu_newcharmorph(&nv, &ts, &TuyChonDung { ha_tay_do: 0.0, so_xuong_moi_dinh: 0 }) else { return eprintln!("khung thật: BỎ QUA (không dựng được)") };
    let tong = so_khung("khung thật", &kq.nv.khung);
    eprintln!("khung thật: CHẠY, {tong} ca trùng bit");
    assert!(tong > 0);
}
