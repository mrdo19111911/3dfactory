//! Đo ms từng phần của khung, CHỈ khi `XUONG_DO_KHUNG=1` (tắt: mỗi lời gọi chỉ đọc một cờ). Ô cộng dồn (luồng nào
//! cũng ghi được); `het_khung` mỗi 2 s in MỘT dòng stderr: khung/s, ms/khung các pha, rồi tầng nền (ms tổng / số lần).
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

/// Ô 0..9 = tầng nền theo thứ tự `TangId` của app; còn lại = pha của khung.
pub const TEN: [&str; 19] = [
    "Than", "Xuong", "Da", "Mat", "Toc", "Vai", "Dong", "GanDa", "Ve",
    "egui", "giao_dien", "app", "tao_dang", "toc_song", "ao_song", "canh_len", "gpu_ghi", "ve", "cho_man",
];
pub const EGUI: usize = 9;
pub const GIAO_DIEN: usize = 10;
pub const APP: usize = 11;
pub const TAO_DANG: usize = 12;
pub const TOC_SONG: usize = 13;
pub const AO_SONG: usize = 14;
pub const CANH_LEN: usize = 15;
pub const GPU_GHI: usize = 16;
pub const VE: usize = 17;
pub const CHO_MAN: usize = 18;

static NS: [AtomicU64; 19] = [const { AtomicU64::new(0) }; 19];
static LAN: [AtomicU64; 19] = [const { AtomicU64::new(0) }; 19];

pub fn bat() -> bool {
    static B: OnceLock<bool> = OnceLock::new();
    *B.get_or_init(|| std::env::var("XUONG_DO_KHUNG").is_ok_and(|s| s == "1"))
}

/// Cộng thời gian từ `t0` tới giờ vào ô `o`.
pub fn cong(o: usize, t0: Instant) {
    if bat() {
        NS[o].fetch_add(t0.elapsed().as_nanos() as u64, Relaxed);
        LAN[o].fetch_add(1, Relaxed);
    }
}

/// Gọi cuối mỗi khung đã vẽ; đủ 2 s thì in một dòng và đặt lại các ô.
pub fn het_khung() {
    static LUC: Mutex<Option<(Instant, u64)>> = Mutex::new(None);
    if !bat() {
        return;
    }
    let Ok(mut g) = LUC.lock() else { return };
    let (dau, n) = g.get_or_insert((Instant::now(), 0));
    *n += 1;
    let s = dau.elapsed().as_secs_f64();
    if s < 2.0 {
        return;
    }
    let mut d = format!("do_khung: {:.1} khung/s |", *n as f64 / s);
    for o in (EGUI..TEN.len()).chain(0..EGUI) {
        let (ns, lan) = (NS[o].swap(0, Relaxed), LAN[o].swap(0, Relaxed));
        if lan == 0 {
            continue;
        }
        let ms = ns as f64 / 1e6;
        d += &if o >= EGUI { format!(" {} {:.2}", TEN[o], ms / *n as f64) } else { format!(" [{} {:.0}ms/{}]", TEN[o], ms, lan) };
    }
    eprintln!("{d}");
    *g = Some((Instant::now(), 0));
}
