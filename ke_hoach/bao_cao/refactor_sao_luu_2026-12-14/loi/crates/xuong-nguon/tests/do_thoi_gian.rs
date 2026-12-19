//! NGUON-6.3: bảng đo thời gian TỔNG của miền NGUỒN, mỗi dòng một ngưỡng ms trong kế hoạch
//! (`xuong/ke_hoach/01_loi_nguon.md` §5): NGUON-1.2/2.2 nạp ≤ 300 ms, 3.2 dat_tham_so ≤ 40 ms + dat_thanh ≤ 1 ms,
//! 3.3 dat_tu_the ≤ 25 ms, 4.5 dung ≤ 150 ms. Chạy: `cargo test -p xuong-nguon --release -- --ignored do_ --nocapture`.
//! Chỉ đọc `newcharmorph/du_lieu/antonia_{d,e}.npz` + `tham_so_makima*.json`; thiếu file → BỎ QUA
//! (`XUONG_VANG_BAT_BUOC=1` → hỏng). Bản debug chỉ in bảng, không so trần.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use xuong_kieu::kieu::TuyChonDung;
use xuong_nguon::kieu::{MayHinh, NcmNhanVat, ThamSo};
use xuong_nguon::{doc_ncm, dung, tham_so, tu_the_ncm};
use xuong_npz::npz::Npz;

/// Một dòng bảng: bước, ms đo được, trần ms.
struct Dong {
    buoc: String,
    ms: f64,
    tran: f64,
}

/// Gốc dự án (`SP4_GOC` hoặc 3 tầng trên crate).
fn goc_du_an() -> PathBuf {
    std::env::var_os("SP4_GOC").map(PathBuf::from).unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.."))
}

/// Đường dẫn `newcharmorph/du_lieu/<ten>`; thiếu → None (in BỎ QUA), bắt buộc → hỏng.
fn tep_du_lieu(ten: &str) -> Option<PathBuf> {
    let p = goc_du_an().join("newcharmorph").join("du_lieu").join(ten);
    if p.is_file() {
        return Some(p);
    }
    assert!(!xuong_vang::nap::bat_buoc_tu_moi_truong(), "thiếu nguồn bắt buộc {}", p.display());
    println!("BỎ QUA: thiếu {}", p.display());
    None
}

/// Chạy `f` `lan` lần, trả các thời gian (ms) đã sắp tăng.
fn do_lap(lan: usize, mut f: impl FnMut()) -> Vec<f64> {
    let mut t: Vec<f64> = (0..lan)
        .map(|_| {
            let t0 = Instant::now();
            f();
            t0.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    t.sort_by(f64::total_cmp);
    t
}

/// Bộ sinh số giả ngẫu nhiên tất định (LCG 64 bit), đủ để chọn thanh/giá trị khi đo.
struct Lcg(u64);

impl Lcg {
    fn so(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// NGUON-1.2 (Npz mở + đọc hết khoá) và NGUON-2.2 (`doc_ncm::nap`): tốt nhất 5 lần, trần 300 ms.
fn do_nap(bang: &mut Vec<Dong>, ten: &str) -> Option<Arc<NcmNhanVat>> {
    let p = tep_du_lieu(ten)?;
    let t = do_lap(5, || {
        let mut z = Npz::mo(&p).unwrap();
        for k in z.khoa() {
            std::hint::black_box(z.doc(&k).unwrap());
        }
    });
    bang.push(Dong { buoc: format!("NGUON-1.2 Npz mở + đọc hết khoá {ten}"), ms: t[0], tran: 300.0 });
    let mut nv = None;
    let t = do_lap(5, || nv = Some(doc_ncm::nap(&p).unwrap()));
    bang.push(Dong { buoc: format!("NGUON-2.2 doc_ncm::nap {ten}"), ms: t[0], tran: 300.0 });
    nv.map(Arc::new)
}

/// NGUON-3.2: dat_tham_so (xen kẽ json makima ↔ mặc định để lần nào cũng phải tính lại, lấy lần LÂU NHẤT trong 10)
/// ≤ 40 ms; 2000 dat_thanh ngẫu nhiên: trung bình và p99 ≤ 1 ms.
fn do_may(bang: &mut Vec<Dong>, nv: &Arc<NcmNhanVat>, ten: &str, p: &ThamSo) {
    let mut may = MayHinh::moi(nv.clone());
    let (mac_dinh, mut lan) = (ThamSo::default(), 0usize);
    let t = do_lap(10, || {
        lan += 1;
        may.dat_tham_so(if lan % 2 == 1 { p } else { &mac_dinh }).unwrap();
    });
    bang.push(Dong { buoc: format!("NGUON-3.2 dat_tham_so {ten} (lâu nhất 10)"), ms: t[t.len() - 1], tran: 40.0 });
    let (mut r, k) = (Lcg(5), nv.thanh.so_thanh());
    let t = do_lap(2000, || {
        let i = ((r.so() * k as f64) as usize).min(k - 1);
        may.dat_thanh(i, r.so());
    });
    let tb = t.iter().sum::<f64>() / t.len() as f64;
    bang.push(Dong { buoc: format!("NGUON-3.2 dat_thanh {ten} (trung bình 2000)"), ms: tb, tran: 1.0 });
    bang.push(Dong { buoc: format!("NGUON-3.2 dat_thanh {ten} (p99)"), ms: t[t.len() * 99 / 100], tran: 1.0 });
}

/// NGUON-3.3: dat_tu_the (khớp + FK + LBS) theo chữ T của json, tốt nhất 10 lần ≤ 25 ms.
fn do_tu_the(bang: &mut Vec<Dong>, nv: &Arc<NcmNhanVat>, ten: &str, p: &ThamSo) {
    let mut may = MayHinh::moi(nv.clone());
    may.dat_tham_so(p).unwrap();
    let x = nv.xuong.as_ref().expect("Antonia phải có bộ xương");
    let t = do_lap(10, || {
        let y = tu_the_ncm::dat_tu_the(x, may.luoi_nghi_py_ref(), may.goc()).unwrap();
        assert_eq!(y.len(), x.n_dinh());
    });
    bang.push(Dong { buoc: format!("NGUON-3.3 dat_tu_the {ten} (chữ T)"), ms: t[0], tran: 25.0 });
}

/// NGUON-4.5: `tu_newcharmorph` makima, (hạ tay, K) ∈ {(0, 0), (45°, 8)}: trung vị 7 lần ≤ 150 ms.
fn do_dung(bang: &mut Vec<Dong>, nv: &NcmNhanVat, ten: &str, p: &ThamSo) {
    for (h, k) in [(0.0f32, 0u32), (45.0, 8)] {
        let tc = TuyChonDung { ha_tay_do: h, so_xuong_moi_dinh: k };
        std::hint::black_box(dung::tu_newcharmorph(nv, p, &tc).unwrap());
        let t = do_lap(7, || {
            std::hint::black_box(dung::tu_newcharmorph(nv, p, &tc).unwrap());
        });
        bang.push(Dong { buoc: format!("NGUON-4.5 dung {ten} makima h{h} K{k} (trung vị)"), ms: t[3], tran: 150.0 });
    }
}

/// In bảng "bước | ms đo được | trần | đạt"; trả số dòng vượt trần.
fn in_bang(bang: &[Dong]) -> usize {
    let rong = bang.iter().map(|d| d.buoc.chars().count()).max().unwrap_or(4).max(4);
    println!("\n{:<rong$} | {:>10} | {:>7} | đạt", "bước", "ms đo được", "trần");
    println!("{}", "-".repeat(rong + 30));
    let mut truot = 0;
    for d in bang {
        let dat = d.ms <= d.tran;
        truot += usize::from(!dat);
        println!("{:<rong$} | {:>10.3} | {:>7.1} | {}", d.buoc, d.ms, d.tran, if dat { "ĐẠT" } else { "TRƯỢT" });
    }
    truot
}

#[test]
#[ignore]
fn do_nguon_tong_hop() {
    let mut bang = Vec::new();
    let nv_d = do_nap(&mut bang, "antonia_d.npz");
    let nv_e = do_nap(&mut bang, "antonia_e.npz");
    let nap_ts = |ten: &str| tep_du_lieu(ten).map(|p| tham_so::nap(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display())));
    let (makima, chu_t) = (nap_ts("tham_so_makima.json"), nap_ts("tham_so_makima_chu_T.json"));
    for (nv, ten) in [(&nv_d, "antonia_d"), (&nv_e, "antonia_e")] {
        let Some(nv) = nv else { continue };
        if let Some(p) = &makima {
            do_may(&mut bang, nv, ten, p);
        }
        if let Some(p) = &chu_t {
            do_tu_the(&mut bang, nv, ten, p);
        }
    }
    if let (Some(nv), Some(p)) = (&nv_e, &makima) {
        do_dung(&mut bang, nv, "antonia_e", p);
    }
    let truot = in_bang(&bang);
    if cfg!(debug_assertions) {
        println!("(bản debug: chỉ in bảng, không so trần — chạy lại với --release)");
        return;
    }
    assert_eq!(truot, 0, "{truot} bước vượt trần ms (xem bảng trên)");
}
