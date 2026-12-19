//! Chạy lưới cấu hình xương phụ qua cổng (DA-2.9). Tối ưu:
//! - xương xoắn (không đổi theo cấu hình) dựng MỘT lần;
//! - bản lề + khớp cầu dựng một lần cho mỗi bộ (K_TRAN, RONG, SO_VONG), các mức nới vùng trộn dùng chung;
//! - cấu hình trùng (vd nới ≤ 0 = tắt) bị bỏ trước khi đo;
//! - các nhóm chạy song song bằng `std::thread::scope` + hàng đợi nguyên tử (như `bvh.rs`; không thêm phụ thuộc).

use super::tong::{tong_hop, TongChiSo};
use crate::cong::{chay_cong_k, CauHinhCong};
use crate::kieu::CapCong;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;
use xuong_kieu::kieu::{GanDa, NhanVat};
use xuong_phu::cau_hinh::{noi_theo, them_sau_xoan, them_xoan, CauHinhPhu};
use xuong_phu::vung_tron::CauHinhNoi;

/// Hàm dựng bộ gắn da (đã `chuan_bi` trên đúng nhân vật truyền vào), dùng được từ nhiều luồng.
pub type TaoGanDong<'a> = &'a (dyn Fn(&NhanVat) -> Box<dyn GanDa> + Sync);

/// Lưới dò: tích Đề-các các giá trị. `rong` áp cho cả bản lề và khớp cầu; `noi` = hệ số nới vùng trộn DA-2.8
/// (`CauHinhNoi::tu_he_so`, ≤ 0 = tắt).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LuoiDo {
    pub k_tran: Vec<f64>,
    pub rong: Vec<f64>,
    pub so_vong: Vec<usize>,
    pub noi: Vec<f64>,
}

/// Khoá so trùng (theo bit) của một cấu hình.
fn khoa(c: &CauHinhPhu) -> [u64; 6] {
    [c.k_tran.to_bits(), c.rong_ban_le.to_bits(), c.rong_cau.to_bits(), c.so_vong as u64, c.noi.dai.to_bits(),
     c.noi.vanh.to_bits()]
}

/// Bỏ cấu hình trùng, giữ thứ tự lần đầu xuất hiện.
pub fn bo_trung(ds: &[CauHinhPhu]) -> Vec<CauHinhPhu> {
    let mut thay = std::collections::HashSet::new();
    ds.iter().filter(|c| thay.insert(khoa(c))).copied().collect()
}

impl LuoiDo {
    /// Mọi cấu hình của lưới (đã bỏ trùng). Thứ tự: k_tran, rong, so_vong, noi (noi đổi nhanh nhất).
    pub fn cau_hinh(&self) -> Vec<CauHinhPhu> {
        let mut ds = Vec::new();
        for &k_tran in &self.k_tran {
            for &rong in &self.rong {
                for &so_vong in &self.so_vong {
                    for &n in &self.noi {
                        let noi = if n > 0.0 { CauHinhNoi { dai: n, vanh: n } } else { CauHinhNoi::default() };
                        ds.push(CauHinhPhu { k_tran, rong_ban_le: rong, rong_cau: rong, so_vong, noi });
                    }
                }
            }
        }
        bo_trung(&ds)
    }
}

/// Kết quả một cấu hình (lỗi dựng xương phụ → Err).
#[derive(Clone, Debug)]
pub struct DongDo {
    pub ch: CauHinhPhu,
    pub kq: Result<TongChiSo, String>,
}

/// Nhóm chỉ số cấu hình theo phần dựng chung (mọi thứ trừ `noi`).
fn nhom(ds: &[CauHinhPhu]) -> Vec<Vec<usize>> {
    let mut ra: Vec<(CauHinhPhu, Vec<usize>)> = Vec::new();
    for (i, c) in ds.iter().enumerate() {
        let goc = CauHinhPhu { noi: CauHinhNoi::default(), ..*c };
        match ra.iter_mut().find(|(g, _)| khoa(g) == khoa(&goc)) {
            Some((_, v)) => v.push(i),
            None => ra.push((goc, vec![i])),
        }
    }
    ra.into_iter().map(|x| x.1).collect()
}

/// Đo một nhóm (cùng phần dựng chung) trên nhân vật đã có xoắn.
fn do_nhom(nv_xoan: &NhanVat, ds: &[CauHinhPhu], nhom: &[usize], tao: TaoGanDong, ms_xoan: f64) -> Vec<(usize, DongDo)> {
    let t0 = Instant::now();
    let chung = them_sau_xoan(nv_xoan, &ds[nhom[0]]);
    let ms_chung = t0.elapsed().as_secs_f64() * 1e3;
    nhom.iter().map(|&i| {
        let ch = ds[i];
        let kq = chung.as_ref().map_err(|e| e.to_string()).and_then(|nvp| {
            let t1 = Instant::now();
            let nvn = noi_theo(nvp, &ch).map_err(|e| e.to_string())?;
            let ms = ms_xoan + ms_chung + t1.elapsed().as_secs_f64() * 1e3;
            let kq = chay_cong_k(&nvn, tao, &xuong_phu::chuoi::mac_dinh(), CapCong::P, &CauHinhCong::default());
            Ok(TongChiSo { ms_dung: ms, ..tong_hop(&kq, &nvn) })
        });
        (i, DongDo { ch, kq })
    }).collect()
}

/// Đo mọi cấu hình `ds` trên `nv` (chưa có xương phụ): dựng xương phụ theo cấu hình, cổng P cắt k = 6, gom chỉ số.
/// `so_luong` luồng (0 = theo số lõi, tối đa 8). Kết quả theo đúng thứ tự `ds` (cấu hình trùng vẫn đo một lần mỗi
/// lần xuất hiện — gọi `bo_trung` trước nếu cần).
pub fn do_cau_hinh(nv: &NhanVat, ds: &[CauHinhPhu], tao: TaoGanDong, so_luong: usize) -> Vec<DongDo> {
    let t0 = Instant::now();
    let nv_xoan = match them_xoan(nv) {
        Ok(x) => x,
        Err(e) => return ds.iter().map(|&ch| DongDo { ch, kq: Err(format!("xoắn: {e}")) }).collect(),
    };
    let ms_xoan = t0.elapsed().as_secs_f64() * 1e3;
    let cac_nhom = nhom(ds);
    let lo = std::thread::available_parallelism().map_or(1, |x| x.get()).min(8);
    let so_luong = if so_luong == 0 { lo } else { so_luong }.clamp(1, cac_nhom.len().max(1));
    let ke_tiep = AtomicUsize::new(0);
    let ra = Mutex::new(Vec::with_capacity(ds.len()));
    std::thread::scope(|s| {
        for _ in 0..so_luong {
            s.spawn(|| loop {
                let k = ke_tiep.fetch_add(1, Ordering::Relaxed);
                let Some(g) = cac_nhom.get(k) else { break };
                let kq = do_nhom(&nv_xoan, ds, g, tao, ms_xoan);
                ra.lock().unwrap_or_else(|e| e.into_inner()).extend(kq);
            });
        }
    });
    let mut ra = ra.into_inner().unwrap_or_else(|e| e.into_inner());
    ra.sort_by_key(|x| x.0);
    ra.into_iter().map(|x| x.1).collect()
}
