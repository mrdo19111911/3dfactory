//! Nhóm luồng GIỮ SẴN cho các pha song song của một khung vải (uốn, va chạm, đẩy lưới hiển thị). Chỉ `std`.
//!
//! `chay(viec)`: luồng gọi tăng `lenh`, đánh thức luồng ngủ, rồi mọi luồng cùng gọi `viec(t)` (t = 0 là luồng gọi); về khi
//! tất cả đã xong. `chia`: hai mảng cắt khúc, luồng rảnh lấy khúc kế. Việc nào cũng phải cho kết quả KHÔNG phụ thuộc số
//! luồng (mỗi phần tử một luồng chạm; uốn tô màu thì qua `Rao` sau mỗi màu) → trùng từng bit với một luồng.
//! Luồng rảnh quay chờ một lúc rồi `park` (giữa các khung không đốt CPU).

use std::hint::spin_loop;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::*};
use std::sync::{Arc, Mutex, RwLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

/// Thời gian luồng rảnh quay chờ lệnh trước khi ngủ.
const QUAY_CHO: Duration = Duration::from_millis(3);
/// Số phần tử mỗi khúc của `chia`.
const KHUC: usize = 128;

type Viec<'a> = dyn Fn(usize) + Sync + 'a;

#[derive(Default)]
struct ChiaSe {
    viec: RwLock<Option<&'static Viec<'static>>>,
    lenh: AtomicU64,
    xong: AtomicUsize,
    hoang: AtomicBool,
    dung: AtomicBool,
    ngu: Vec<AtomicBool>,
}

/// Nhóm luồng. Luồng phụ chỉ sinh ở `dam_bao` (một lần); chưa sinh thì mọi việc chạy ở luồng gọi.
#[derive(Default)]
pub struct NhomLuong {
    cs: Arc<ChiaSe>,
    tay: Vec<JoinHandle<()>>,
}

impl std::fmt::Debug for NhomLuong {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "NhomLuong({})", self.so_luong())
    }
}

/// Quay chờ tới khi `dk` đúng.
fn cho(dk: impl Fn() -> bool) {
    let mut q = 0u32;
    while !dk() {
        q += 1;
        if q < 4096 { spin_loop() } else { thread::yield_now() }
    }
}

/// Rào: `so` luồng cùng tới mới đi tiếp.
#[derive(Default)]
pub struct Rao {
    dem: AtomicUsize,
    the_he: AtomicUsize,
}

impl Rao {
    pub fn qua(&self, so: usize) {
        let th = self.the_he.load(Acquire);
        if self.dem.fetch_add(1, AcqRel) + 1 == so {
            self.dem.store(0, Relaxed);
            self.the_he.fetch_add(1, Release);
        } else {
            cho(|| self.the_he.load(Acquire) != th);
        }
    }
}

fn chay_luong(cs: Arc<ChiaSe>, t: usize) {
    let mut da = 0u64;
    loop {
        // Quay chờ tối đa ~`QUAY_CHO` (phủ khoảng giữa hai pha song song của một khung — park/unpark tốn hàng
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
        let viec = *cs.viec.read().unwrap_or_else(|e| e.into_inner());
        if viec.is_some_and(|v| catch_unwind(AssertUnwindSafe(|| v(t))).is_err()) {
            cs.hoang.store(true, Relaxed);
        }
        cs.xong.fetch_add(1, Release);
    }
}

impl NhomLuong {
    /// Số luồng (gồm luồng chính); 1 nếu chưa sinh luồng phụ.
    pub fn so_luong(&self) -> usize {
        self.tay.len() + 1
    }

    /// Sinh `so - 1` luồng phụ nếu chưa có (chỉ lần đầu; `so` ≥ 1).
    pub fn dam_bao(&mut self, so: usize) {
        if !self.tay.is_empty() || so <= 1 {
            return;
        }
        self.cs = Arc::new(ChiaSe { ngu: (0..so).map(|_| AtomicBool::new(false)).collect(), ..Default::default() });
        for t in 1..so {
            let cs = Arc::clone(&self.cs);
            self.tay.push(thread::Builder::new().name(format!("xuong-pbd-{t}")).spawn(move || chay_luong(cs, t)).expect("sinh luồng"));
        }
    }

    /// Mọi luồng cùng gọi `viec(t)`, t ∈ 0..`so_luong()`; về khi tất cả xong.
    pub fn chay(&mut self, viec: &Viec) {
        if self.tay.is_empty() {
            return viec(0);
        }
        let cs = &self.cs;
        // SAFETY: luồng phụ chỉ dùng `viec` giữa lúc `lenh` tăng và lúc nó cộng `xong`; hàm này không thoát trước khi đủ
        // `xong` (việc của luồng gọi bọc `catch_unwind`) và giữ `&mut self` → tham chiếu còn sống suốt thời gian đó.
        let v = unsafe { std::mem::transmute::<&Viec<'_>, &'static Viec<'static>>(viec) };
        *cs.viec.write().unwrap_or_else(|e| e.into_inner()) = Some(v);
        cs.xong.store(0, Relaxed);
        cs.lenh.fetch_add(1, SeqCst);
        for (h, _) in self.tay.iter().zip(&cs.ngu[1..]).filter(|(_, n)| n.load(SeqCst)) {
            h.thread().unpark();
        }
        let ra = catch_unwind(AssertUnwindSafe(|| viec(0)));
        cho(|| cs.xong.load(Acquire) == self.tay.len());
        if let Err(e) = ra {
            resume_unwind(e);
        }
        assert!(!cs.hoang.swap(false, Relaxed), "luồng vải hoảng");
    }

    /// `a` ở luồng gọi cùng lúc với `b` ở một luồng phụ (chưa sinh luồng phụ: lần lượt).
    pub fn hai(&mut self, a: impl FnOnce() + Send, b: impl FnOnce() + Send) {
        let (a, b, mot) = (Mutex::new(Some(a)), Mutex::new(Some(b)), self.tay.is_empty());
        self.chay(&|t| {
            if let Some(a) = a.lock().ok().filter(|_| t == 0).and_then(|mut a| a.take()) { a() }
            if let Some(b) = b.lock().ok().filter(|_| t == 1 || mot).and_then(|mut b| b.take()) { b() }
        });
    }

    /// Cắt `a`, `b` thành khúc `KHUC` phần tử, luồng rảnh lấy khúc kế: `viec(chỉ số đầu, khúc a, khúc b)`.
    pub fn chia<A: Send, B: Send>(&mut self, a: &mut [A], b: &mut [B], viec: impl Fn(usize, &mut [A], &mut [B]) + Sync) {
        let khuc = Mutex::new(a.chunks_mut(KHUC).zip(b.chunks_mut(KHUC)).enumerate());
        self.chay(&|_| loop {
            let k = khuc.lock().unwrap_or_else(|e| e.into_inner()).next();
            let Some((k, (a, b))) = k else { return };
            viec(k * KHUC, a, b);
        });
    }
}

impl Drop for NhomLuong {
    fn drop(&mut self) {
        self.cs.dung.store(true, SeqCst);
        self.cs.lenh.fetch_add(1, SeqCst);
        self.tay.iter().for_each(|h| h.thread().unpark());
        self.tay.drain(..).for_each(|h| _ = h.join());
    }
}
