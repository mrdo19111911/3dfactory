//! Chia nhỏ tam giác cho TỆP XUẤT. Hợp đồng: `ke_hoach/bao_cao/dot_1812d/GIAO_DIEN_XUAT.md`.
//!
//! Nguồn chia (khớp `chia_nho_canh::duoc_chia` của đường hiển thị): mọi nhóm `LoaiBe::Da` gộp MỘT nguồn (= lưới da GanDa 0),
//! mỗi nhóm `LoaiBe::Vai` một nguồn (= một mảnh áo `mau_ao::cat`); nhóm khác giữ nguyên văn. Mỗi nguồn: `lap_bang` trên lát
//! đỉnh [nhỏ nhất, lớn nhất] mà tam giác của nó dùng (chỉ số dịch về 0), đỉnh mới nối vào CUỐI mảng đỉnh theo thứ tự nguồn.
#[path = "chia_xuat_rap.rs"]
mod rap;

use std::sync::atomic::{AtomicUsize, Ordering};
use xuong_chia::{lap_bang, BangChia, ThamSo};
use xuong_kieu::kieu::{LoaiBe, NhanVat};

/// Số liệu (trước, sau) của một lần chia nhỏ khi xuất.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThongKeChia {
    pub dinh: (usize, usize),
    pub tam: (usize, usize),
    /// Có nguồn nào dừng ở trần của bảng chia (`BangChia::cham_tran`).
    pub cham_tran: bool,
}

/// Một nguồn chia: tam giác (chỉ số toàn cục, tăng dần) và lát đỉnh `lo..hi` chứa mọi đỉnh của chúng.
struct Nguon {
    tam: Vec<u32>,
    lo: u32,
    hi: u32,
}

/// Nguồn đã lập bảng (có chia) + chỉ số toàn cục của đỉnh mới đầu tiên.
struct DaLap {
    nguon: Nguon,
    bang: BangChia,
    dau_moi: u32,
}

/// Chia nhỏ phần da và vải của `nv` (tư thế nghỉ) theo `ts`; nhóm khác (tóc, mắt, lông…) giữ nguyên văn.
/// Không chia được gì ⇒ trả nhân vật GIỐNG NGUYÊN (`==`), thống kê trước = sau.
pub fn chia_nhan_vat(nv: &NhanVat, ts: &ThamSo) -> Result<(NhanVat, ThongKeChia), String> {
    nv.kiem().map_err(|e| format!("chia nhỏ: nhân vật vào không hợp lệ ({e})"))?;
    let (n0, t0) = (nv.dinh.len(), nv.tam.len());
    let mut dau = n0 as u64;
    let mut ds = Vec::new();
    for (nguon, bang) in lap_cac_bang(nv, liet_ke_nguon(nv), ts)? {
        if bang.khong_chia() {
            continue;
        }
        ds.push(DaLap { nguon, dau_moi: dau as u32, bang });
        dau += ds.last().map_or(0, |d| d.bang.cha.len() as u64);
    }
    if dau > u32::MAX as u64 {
        return Err(format!("chia nhỏ: quá nhiều đỉnh ({dau}), giảm Số lượt hoặc tăng Ngưỡng góc"));
    }
    if ds.is_empty() {
        let tk = ThongKeChia { dinh: (n0, n0), tam: (t0, t0), cham_tran: false };
        return Ok((nv.clone(), tk));
    }
    let cham_tran = ds.iter().any(|d| d.bang.cham_tran);
    let ra = rap::rap(nv, &ds)?;
    ra.kiem().map_err(|e| format!("chia nhỏ: nhân vật sau khi chia không hợp lệ ({e})"))?;
    let tk = ThongKeChia { dinh: (n0, ra.dinh.len()), tam: (t0, ra.tam.len()), cham_tran };
    Ok((ra, tk))
}

/// Nguồn theo thứ tự: nguồn da (nếu có) rồi từng nhóm vải theo thứ tự `nhom`. Nguồn không tam giác bị bỏ.
fn liet_ke_nguon(nv: &NhanVat) -> Vec<Nguon> {
    const KHONG: u32 = u32::MAX;
    let mut cua = vec![KHONG; nv.tam.len()];
    let mut so = 0u32;
    for g in nv.nhom_hieu_luc() {
        let id = match g.loai {
            LoaiBe::Da => 0,
            LoaiBe::Vai => {
                so += 1;
                so
            }
            _ => continue,
        };
        cua[g.tam.start as usize..g.tam.end as usize].iter_mut().for_each(|c| *c = id);
    }
    let mut ds: Vec<Nguon> = (0..=so).map(|_| Nguon { tam: Vec::new(), lo: u32::MAX, hi: 0 }).collect();
    for (t, &c) in cua.iter().enumerate().filter(|(_, &c)| c != KHONG) {
        let g = &mut ds[c as usize];
        g.tam.push(t as u32);
        for &i in &nv.tam[t] {
            g.lo = g.lo.min(i);
            g.hi = g.hi.max(i + 1);
        }
    }
    ds.retain(|g| !g.tam.is_empty());
    ds
}

/// Số luồng cho `viec` việc: min(số lõi − 1, viec, 4), tối thiểu 1 (chừa lõi cho giao diện + tóc).
fn so_luong(viec: usize) -> usize {
    let loi = std::thread::available_parallelism().map_or(1, |n| n.get());
    (loi - 1).min(viec).min(4).max(1)
}

/// `lap_bang` cho từng nguồn. Số luồng theo `so_luong`; luồng lấy nguồn theo bộ đếm chung (nguồn da rất lớn, vải
/// nhỏ) và trả kèm chỉ số nguồn, rồi đặt lại đúng thứ tự nguồn: mỗi bảng là hàm thuần của (nguồn, `ts`) nên kết quả
/// KHÔNG phụ thuộc số luồng hay thứ tự lấy. Luồng hỏng → `Err` (đã join hết, không để panic lan ra).
fn lap_cac_bang(nv: &NhanVat, ds: Vec<Nguon>, ts: &ThamSo) -> Result<Vec<(Nguon, BangChia)>, String> {
    let lap = |g: &Nguon| {
        let tam: Vec<[u32; 3]> = g.tam.iter().map(|&t| nv.tam[t as usize].map(|i| i - g.lo)).collect();
        lap_bang(&nv.dinh[g.lo as usize..g.hi as usize], &tam, ts)
    };
    let luong = so_luong(ds.len());
    let dem = AtomicUsize::new(0);
    let kq: Vec<_> = std::thread::scope(|s| {
        let tho: Vec<_> = (0..luong)
            .map(|_| {
                s.spawn(|| {
                    let mut ra = Vec::new();
                    loop {
                        let i = dem.fetch_add(1, Ordering::Relaxed);
                        match ds.get(i) {
                            Some(g) => ra.push((i, lap(g))),
                            None => break ra,
                        }
                    }
                })
            })
            .collect();
        tho.into_iter().map(|t| t.join()).collect()
    });
    let mut bang: Vec<Option<BangChia>> = (0..ds.len()).map(|_| None).collect();
    for r in kq {
        for (i, b) in r.map_err(|_| "chia nhỏ: lập bảng chia bị lỗi giữa chừng (luồng con hỏng)".to_string())? {
            bang[i] = Some(b);
        }
    }
    let bang = bang.into_iter().collect::<Option<Vec<_>>>().ok_or("chia nhỏ: thiếu bảng chia của một nguồn")?;
    Ok(ds.into_iter().zip(bang).collect())
}
