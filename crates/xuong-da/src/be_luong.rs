//! Bể luồng thường trú cho `song_song::chia_chay`: tạo luồng MỘT lần (lần gọi đầu), các khung sau chỉ
//! đánh thức → bỏ chi phí tạo luồng lặp lại mỗi khung (~20–50 µs/luồng × 3 lần gọi/khung).
//!
//! Cách chạy một việc `k` khối: người gọi đăng việc (con trỏ tới `Viec` trên ngăn xếp của mình), đánh thức
//! thợ, rồi cùng thợ giành chỉ số khối bằng `fetch_add` cho tới hết; chờ đủ `k` khối xong; gỡ việc; chờ
//! mọi thợ đã cầm con trỏ việc buông ra; rồi mới trả về. Vì người gọi cũng tự làm, việc luôn xong kể cả khi
//! không thợ nào kịp thức (không thể kẹt). Mỗi khối chạy đúng một lần, độc lập → kết quả không phụ thuộc
//! luồng nào làm khối nào (tất định, trùng bit với một luồng).
//!
//! Một việc một lúc (`dang_chay`): bể đang bận (gọi lồng từ trong `ham`, hay hai luồng gọi cùng lúc) →
//! rơi về `chay_tam` (tạo luồng tạm bằng `std::thread::scope`, đúng như bản cũ).

use std::any::Any;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicPtr, AtomicU64, AtomicUsize, Ordering::*};
use std::sync::{Condvar, Mutex, MutexGuard, OnceLock, TryLockError};
use std::time::{Duration, Instant};

/// Hàm khối: gọi với chỉ số khối `0..k`.
pub(crate) type Ham<'a> = dyn Fn(usize) + Sync + 'a;

/// Thợ rảnh quay chờ chừng này trước khi ngủ (các lần gọi trong một khung cách nhau vài µs).
const QUAY_CHO: Duration = Duration::from_micros(200);

struct Viec {
    /// Mượn từ người gọi, xoá đời sống. Chỉ được gọi sau khi giành được khối `i < so_khoi` — lúc đó người
    /// gọi chắc chắn còn chờ (khối `i` chưa xong), nên `ham` còn sống.
    ham: *const Ham<'static>,
    so_khoi: usize,
    /// Số luồng tối đa cùng làm việc này (kể cả người gọi); `tham_gia` đếm số đã vào (người gọi = 1).
    toi_da: usize,
    tham_gia: AtomicUsize,
    tiep: AtomicUsize,
    xong: AtomicUsize,
    loi: Mutex<Option<Box<dyn Any + Send>>>,
}

impl Viec {
    /// Thợ vào làm nếu còn chỗ (chưa đủ `toi_da` luồng), không thì bỏ qua việc này.
    fn vao_lam(&self) {
        if self.tham_gia.fetch_add(1, Relaxed) < self.toi_da {
            self.chay_het();
        }
    }

    /// Giành và chạy khối cho tới hết. Panic của `ham` được bắt và giữ lại (người gọi ném lại sau khi chờ).
    fn chay_het(&self) {
        loop {
            let i = self.tiep.fetch_add(1, Relaxed);
            if i >= self.so_khoi {
                return;
            }
            // SAFETY: xem chú thích trường `ham`.
            let ham = unsafe { &*self.ham };
            if let Err(e) = catch_unwind(AssertUnwindSafe(|| ham(i))) {
                khoa(&self.loi).get_or_insert(e);
            }
            self.xong.fetch_add(1, Release);
        }
    }
}

struct Be {
    dang_chay: Mutex<()>,
    /// Việc đang đăng (null = không có). Trỏ vào ngăn xếp người gọi.
    viec: AtomicPtr<Viec>,
    /// Số việc đã đăng (thợ nhớ số đã làm để khỏi vào lại cùng việc).
    so_viec: AtomicU64,
    /// Số thợ đang cầm con trỏ `viec` (người gọi chờ về 0 trước khi trả về → `Viec` hết được dùng).
    dang_dung: AtomicUsize,
    ngu: Mutex<u64>,
    danh_thuc: Condvar,
}

fn khoa<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn be() -> &'static Be {
    static BE: OnceLock<&'static Be> = OnceLock::new();
    BE.get_or_init(|| {
        let be: &'static Be = Box::leak(Box::new(Be {
            dang_chay: Mutex::new(()),
            viec: AtomicPtr::new(std::ptr::null_mut()),
            so_viec: AtomicU64::new(0),
            dang_dung: AtomicUsize::new(0),
            ngu: Mutex::new(0),
            danh_thuc: Condvar::new(),
        }));
        let so_tho = std::thread::available_parallelism().map_or(1, |n| n.get()).clamp(1, 64) - 1;
        for i in 0..so_tho {
            let _ = std::thread::Builder::new().name(format!("xuong-da-{i}")).spawn(move || tho(be));
        }
        be
    })
}

/// Vòng đời một thợ: quay chờ ngắn → ngủ trên condvar → làm việc mới.
fn tho(be: &'static Be) {
    let (mut da_lam, mut the_he) = (0u64, 0u64);
    loop {
        let bat_dau = Instant::now();
        let mut vong = 0u32;
        while be.so_viec.load(SeqCst) == da_lam {
            std::hint::spin_loop();
            vong = vong.wrapping_add(1);
            if vong % 64 == 0 && bat_dau.elapsed() > QUAY_CHO {
                let mut g = khoa(&be.ngu);
                while *g == the_he && be.so_viec.load(SeqCst) == da_lam {
                    g = be.danh_thuc.wait(g).unwrap_or_else(|e| e.into_inner());
                }
                the_he = *g;
            }
        }
        da_lam = be.so_viec.load(SeqCst);
        be.dang_dung.fetch_add(1, SeqCst);
        let p = be.viec.load(SeqCst);
        if !p.is_null() {
            // SAFETY: `dang_dung > 0` được đặt TRƯỚC khi đọc `p` (SeqCst); người gọi gỡ `viec` rồi mới chờ
            // `dang_dung == 0`, nên nếu ta đọc được `p` khác null thì `Viec` còn sống tới khi ta giảm đếm.
            unsafe { (*p).vao_lam() };
        }
        be.dang_dung.fetch_sub(1, SeqCst);
    }
}

/// Quay chờ tới khi `xong()`; sau một lúc nhường CPU (máy đông việc, thợ có thể bị hệ điều hành tạm dừng).
fn cho(xong: impl Fn() -> bool) {
    let mut vong = 0u32;
    while !xong() {
        vong = vong.saturating_add(1);
        if vong < 4096 {
            std::hint::spin_loop();
        } else {
            std::thread::yield_now();
        }
    }
}

/// Gọi `ham(i)` cho mỗi `i` trong `0..so_khoi`, đúng một lần mỗi `i`, có thể song song trên tối đa
/// `so_luong` luồng (kể cả luồng gọi; khối nhiều hơn luồng → luồng xong trước giành khối tiếp, đỡ chờ một
/// luồng bị hệ điều hành tạm dừng); chỉ trả về khi MỌI lần gọi đã xong (kể cả khi có lần panic — panic đầu
/// tiên được ném lại sau khi chờ đủ).
pub(crate) fn chay(so_khoi: usize, so_luong: usize, ham: &Ham<'_>) {
    let so_luong = so_luong.clamp(1, so_khoi.max(1));
    if so_khoi <= 1 {
        (0..so_khoi).for_each(ham);
        return;
    }
    let be = be();
    let giu = match be.dang_chay.try_lock() {
        Ok(g) => g,
        Err(TryLockError::Poisoned(e)) => e.into_inner(),
        Err(TryLockError::WouldBlock) => return chay_tam(so_khoi, so_luong, ham),
    };
    let viec = Viec {
        // SAFETY: chỉ xoá đời sống; hàm này không trả về trước khi mọi khối xong và không thợ nào còn cầm
        // con trỏ (xem `chay_het`, `tho`).
        ham: unsafe { std::mem::transmute::<*const Ham<'_>, *const Ham<'static>>(ham) },
        so_khoi,
        toi_da: so_luong,
        tham_gia: AtomicUsize::new(1),
        tiep: AtomicUsize::new(0),
        xong: AtomicUsize::new(0),
        loi: Mutex::new(None),
    };
    be.viec.store(&viec as *const Viec as *mut Viec, SeqCst);
    be.so_viec.fetch_add(1, SeqCst);
    *khoa(&be.ngu) += 1;
    be.danh_thuc.notify_all();
    viec.chay_het();
    cho(|| viec.xong.load(Acquire) >= so_khoi);
    be.viec.store(std::ptr::null_mut(), SeqCst);
    cho(|| be.dang_dung.load(SeqCst) == 0);
    drop(giu);
    if let Some(e) = viec.loi.into_inner().unwrap_or_else(|e| e.into_inner()) {
        resume_unwind(e);
    }
}

/// Đường dự phòng khi bể bận: `so_luong − 1` luồng tạm (`std::thread::scope`) cùng luồng gọi giành khối.
fn chay_tam(so_khoi: usize, so_luong: usize, ham: &Ham<'_>) {
    let tiep = AtomicUsize::new(0);
    let lam = || loop {
        let i = tiep.fetch_add(1, Relaxed);
        if i >= so_khoi {
            return;
        }
        ham(i);
    };
    std::thread::scope(|s| {
        for _ in 1..so_luong {
            s.spawn(lam);
        }
        lam();
    });
}
