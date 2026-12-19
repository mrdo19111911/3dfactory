//! Nhóm luồng GIỮ SẴN cho lượt uốn song song (gói song song VAI-1.9). Chỉ `std` (thread, sync, atomic).
//!
//! Dữ liệu chung (`DuLieu`: vị trí, gói ràng buộc, λ uốn) nằm sau `RwLock`: luồng chính GHI khi chuẩn bị khung
//! (không lượt nào đang chạy), mọi luồng ĐỌC trong khung. Một lượt uốn: luồng chính tăng `lenh`, đánh thức
//! luồng ngủ, rồi cùng làm như luồng 0. Ràng buộc uốn đã tô màu (`to_mau`); mỗi màu chia đều theo chỉ số cho
//! các luồng, xong màu thì qua RÀO (quay chờ trên atomic). Trong một màu không hai ràng buộc chung đỉnh →
//! kết quả trùng từng bit với một luồng, bất kể số luồng. Nhóm "tuần tự" (quá số màu) luồng chính giải sau.
//! Luồng rảnh quay chờ một lúc rồi `park` (giữa các khung không đốt CPU).

use crate::goi::Goi;
use crate::nhan_uon::quet_uon;
use crate::vi_tri::{Chung, O};
use std::hint::spin_loop;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering::*};
use std::sync::{Arc, RwLock};
use std::thread::{self, JoinHandle, Thread};
use std::time::{Duration, Instant};

/// Thời gian luồng rảnh quay chờ lệnh trước khi ngủ.
const QUAY_CHO: Duration = Duration::from_millis(3);

/// Dữ liệu một khung dùng chung.
#[derive(Debug, Default)]
pub struct DuLieu {
    pub x: Vec<O>,
    pub goi: Goi,
    /// λ uốn (bit f32), cùng thứ tự `goi.uon`.
    pub lu: Vec<AtomicU32>,
}

#[derive(Debug, Default)]
struct ChiaSe {
    du: RwLock<DuLieu>,
    lenh: AtomicU64,
    so: AtomicUsize,
    kep: AtomicU32,
    dat_lai: AtomicBool,
    dung: AtomicBool,
    rao_dem: AtomicUsize,
    rao_the_he: AtomicUsize,
    ngu: Vec<AtomicBool>,
    bo: AtomicU64,
    kep_dem: AtomicU64,
}

/// Nhóm luồng + dữ liệu chung. Luồng phụ chỉ sinh ở `dam_bao` (một lần).
#[derive(Debug, Default)]
pub struct NhomLuong {
    cs: Arc<ChiaSe>,
    tay: Vec<JoinHandle<()>>,
    soi: Vec<Thread>,
}

fn rao(cs: &ChiaSe, so: usize) {
    let th = cs.rao_the_he.load(Acquire);
    if cs.rao_dem.fetch_add(1, AcqRel) + 1 == so {
        cs.rao_dem.store(0, Relaxed);
        cs.rao_the_he.fetch_add(1, Release);
    } else {
        let mut q = 0u32;
        while cs.rao_the_he.load(Acquire) == th {
            q += 1;
            if q < 4096 { spin_loop() } else { thread::yield_now() }
        }
    }
}

/// Phần việc của luồng `t` trong một lượt uốn; trả (bỏ qua, kẹp). Các màu song song + rào sau mỗi màu.
fn lam(cs: &ChiaSe, du: &DuLieu, t: usize, so: usize, kep: f32, dat_lai: bool) -> (u64, u64) {
    let (g, mut dem) = (&du.goi, (0u64, 0u64));
    let so_mau = g.so_mau_song_song();
    for c in 0..so_mau {
        let (a, b) = (g.dau_uon[c], g.dau_uon[c + 1]);
        let (s, e) = (a + (b - a) * t / so, a + (b - a) * (t + 1) / so);
        if dat_lai {
            du.lu[s..e].iter().for_each(|l| l.store(0, Relaxed));
        }
        quet_uon(&mut Chung(&du.x), &g.uon[s..e], &du.lu[s..e], kep, &mut dem);
        if c + 1 == so_mau && t != 0 {
            cs.bo.fetch_add(dem.0, Relaxed);
            cs.kep_dem.fetch_add(dem.1, Relaxed);
        }
        rao(cs, so);
    }
    dem
}

fn chay_luong(cs: Arc<ChiaSe>, t: usize) {
    let mut da = 0u64;
    loop {
        // Quay chờ tối đa ~`QUAY_CHO` (phủ khoảng giữa hai lượt uốn của các bước con — park/unpark tốn hàng
        // chục µs mỗi lần), quá thì ngủ (giữa các khung).
        let (mut q, bat_dau) = (0u32, Instant::now());
        loop {
            let e = cs.lenh.load(Acquire);
            if e != da {
                da = e;
                break;
            }
            q = q.wrapping_add(1);
            if q % 1024 != 0 || bat_dau.elapsed() < QUAY_CHO {
                spin_loop();
            } else {
                cs.ngu[t].store(true, SeqCst);
                if cs.lenh.load(SeqCst) == da && !cs.dung.load(SeqCst) {
                    thread::park();
                }
                cs.ngu[t].store(false, SeqCst);
            }
        }
        if cs.dung.load(Acquire) {
            return;
        }
        let du = cs.du.read().unwrap_or_else(|e| e.into_inner());
        lam(&cs, &du, t, cs.so.load(Relaxed), f32::from_bits(cs.kep.load(Relaxed)), cs.dat_lai.load(Relaxed));
    }
}

impl NhomLuong {
    /// Dữ liệu chung (ghi khi chuẩn bị khung, đọc trong khung).
    pub fn du(&self) -> &RwLock<DuLieu> {
        &self.cs.du
    }

    /// Số luồng (gồm luồng chính); 1 nếu chưa sinh luồng phụ.
    pub fn so_luong(&self) -> usize {
        self.tay.len() + 1
    }

    /// Sinh `so - 1` luồng phụ nếu chưa có (chỉ lần đầu; `so` ≥ 1). Gọi khi KHÔNG giữ khoá `du`.
    pub fn dam_bao(&mut self, so: usize) {
        if !self.tay.is_empty() || so <= 1 {
            return;
        }
        let du = std::mem::take(&mut *self.cs.du.write().unwrap_or_else(|e| e.into_inner()));
        let cs = ChiaSe { du: RwLock::new(du), ngu: (0..so).map(|_| AtomicBool::new(false)).collect(), ..Default::default() };
        cs.so.store(so, Relaxed);
        self.cs = Arc::new(cs);
        for t in 1..so {
            let cs = Arc::clone(&self.cs);
            let h = thread::Builder::new().name(format!("xuong-pbd-{t}")).spawn(move || chay_luong(cs, t)).expect("sinh luồng");
            self.soi.push(h.thread().clone());
            self.tay.push(h);
        }
    }

    /// Một lượt uốn trên `du` (khoá đọc do NGƯỜI GỌI giữ); `dat_lai` = đặt λ = 0 trước khi giải. Trả (bỏ, kẹp).
    pub fn quet_uon(&self, du: &DuLieu, kep: f32, dat_lai: bool) -> (u64, u64) {
        let cs = &self.cs;
        let so = self.so_luong();
        let mut dem = if du.goi.so_mau_song_song() == 0 {
            (0, 0)
        } else if so == 1 {
            lam(cs, du, 0, 1, kep, dat_lai)
        } else {
            cs.kep.store(kep.to_bits(), Relaxed);
            cs.dat_lai.store(dat_lai, Relaxed);
            cs.bo.store(0, Relaxed);
            cs.kep_dem.store(0, Relaxed);
            cs.lenh.fetch_add(1, SeqCst);
            for (t, s) in self.soi.iter().enumerate() {
                if cs.ngu[t + 1].load(SeqCst) {
                    s.unpark();
                }
            }
            let d = lam(cs, du, 0, so, kep, dat_lai);
            (d.0 + cs.bo.load(Relaxed), d.1 + cs.kep_dem.load(Relaxed))
        };
        if du.goi.uon_tuan_tu {
            // Màu cuối = nhóm tuần tự: dau_uon[len − 2]..hết.
            let a = du.goi.dau_uon[du.goi.dau_uon.len() - 2];
            if dat_lai {
                du.lu[a..].iter().for_each(|l| l.store(0, Relaxed));
            }
            quet_uon(&mut Chung(&du.x), &du.goi.uon[a..], &du.lu[a..], kep, &mut dem);
        }
        dem
    }
}

impl Drop for NhomLuong {
    fn drop(&mut self) {
        self.cs.dung.store(true, SeqCst);
        self.cs.lenh.fetch_add(1, SeqCst);
        self.soi.iter().for_each(|s| s.unpark());
        self.tay.drain(..).for_each(|h| {
            let _ = h.join();
        });
    }
}
