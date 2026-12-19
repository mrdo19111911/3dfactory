//! Màu và ảnh vải có sẵn trong tệp áo (`BoDo::{vat_lieu, anh}`) → màu từng phần của lưới áo.
//! - `MauAo`: dựng MỘT lần mỗi món (ảnh giải mã song song), tầng Vai nhớ theo id và gửi ở `DuLieuTang::mau_ao` (cùng
//!   chỉ số `luoi`). Không phụ thuộc dáng nên kéo thanh vẫn dùng đúng `Arc` cũ.
//! - Lưới món đồ ở `KetQuaTang::luoi` vẫn là MỘT lưới gộp theo thứ tự mảnh (áo đung đưa, xuất dựa vào đó); chỉ khi lên
//!   cảnh mới tách theo phần (`tach_tang`).
//! - Ảnh giải mã xong thì mipmap tính tiếp ở luồng nền và gửi dần qua kênh; luồng chính chỉ ghi lên card (có ngân sách
//!   thời gian mỗi khung) rồi bỏ bản RGBA trong RAM, nên không có khung giật và RAM không giữ ảnh đã lên card.
//! - `AnhVai`: ảnh đang nằm trên bộ vẽ; cùng `Arc` thì không tải lại, món thôi mặc thì bỏ ảnh.
use crate::kieu::{KetQuaTang, LuoiVe};
use std::collections::BTreeSet;
use std::ops::Range;
use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use xuong_anh::mip::thu_nho;
use xuong_anh::png::ra_rgba8;
use xuong_kieu::kieu::{Anh, AnhRgba8};
use xuong_vai::kieu::BoDo;
use xuong_ve::kho_anh::cac_muc_nho;
use xuong_ve::kieu::{BoVe, IdAnh, VlVai};

/// Cạnh dài nhất của ảnh đưa lên bộ vẽ (px).
const CANH_ANH: u32 = 2048;

/// Một mảnh của lưới gộp: đoạn đỉnh, đoạn tam giác và màu của nó.
#[derive(Clone, Debug, PartialEq)]
pub struct PhanAo {
    pub dinh: Range<usize>,
    pub tam: Range<usize>,
    /// Màu tuyến tính, nhân với ảnh màu nếu có.
    pub mau_goc: [f32; 3],
    /// Chỉ số trong `MauAo::anh`.
    pub anh_mau: Option<usize>,
    pub anh_phap: Option<usize>,
}

/// Một ảnh đã giải mã + các mức mipmap 1.. của nó.
pub type AnhSan = (AnhRgba8, Vec<AnhRgba8>);

/// Ngân sách mỗi khung cho việc ghi ảnh vải lên card (ảnh đầu của khung luôn được ghi).
/// Số ảnh giải mã cùng lúc.
const SONG_SONG: usize = 3;

const NGAN_SACH: Duration = Duration::from_millis(6);

/// Màu của một món đồ theo mảnh + ảnh vải.
pub struct MauAo {
    pub phan: Vec<PhanAo>,
    /// Số ảnh đã giải mã được (`PhanAo::anh_*` là chỉ số trong đó).
    pub so_anh: usize,
    /// Ảnh theo thứ tự chỉ số, mipmap tính dần ở luồng nền; mỗi ảnh nhận ra được đúng MỘT lần.
    cho: Mutex<Receiver<AnhSan>>,
}

impl PartialEq for MauAo {
    fn eq(&self, o: &Self) -> bool {
        self.phan == o.phan && self.so_anh == o.so_anh
    }
}

impl std::fmt::Debug for MauAo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MauAo").field("phan", &self.phan.len()).field("so_anh", &self.so_anh).finish()
    }
}

/// Ảnh có phải ảnh pháp tuyến không: hướng trung bình phải gần (0, 0, 1). Tệp áo có khi trỏ nhầm ảnh màu hay ảnh
/// kim loại vào chỗ ảnh pháp tuyến; dùng chúng thì mặt vải gồ ghề sai.
fn la_anh_phap(a: &AnhRgba8) -> bool {
    let n = (a.dl.len() / 4).max(1) as f32;
    let tong = a.dl.chunks_exact(4).fold([0u64; 3], |s, p| [s[0] + p[0] as u64, s[1] + p[1] as u64, s[2] + p[2] as u64]);
    let [x, y, z] = tong.map(|s| s as f32 / n / 127.5 - 1.0);
    x.abs() < 0.2 && y.abs() < 0.2 && z > 0.5
}

/// Giải mã ảnh `a` (`phap` = ảnh pháp tuyến, đọc tuyến tính). Không giải được / không phải ảnh pháp tuyến → `None`.
fn giai(a: &Anh, phap: bool) -> Option<AnhRgba8> {
    let mut r = ra_rgba8(a).map_err(|e| eprintln!("ảnh vải: {e:?}")).ok()?;
    r.srgb = !phap;
    if phap && !la_anh_phap(&r) {
        return None;
    }
    Some(if r.rong.max(r.cao) > CANH_ANH { thu_nho(&r, CANH_ANH) } else { r })
}

/// `f` trên từng phần tử, mỗi phần tử một luồng, giữ thứ tự.
fn song_song<T: Sync, R: Send>(ds: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let f = &f;
    std::thread::scope(|s| {
        let tho: Vec<_> = ds.iter().map(|x| s.spawn(move || f(x))).collect();
        tho.into_iter().filter_map(|t| t.join().ok()).collect()
    })
}

/// Luồng nền của `MauAo`: giải mã + mipmap các ảnh `ds` (từng cặp một), gửi theo thứ tự. Dừng khi món đã cởi.
fn nap_dan(bo: &BoDo, ds: &[(u32, bool)], gui: &SyncSender<AnhSan>) {
    for lo in ds.chunks(2) {
        let xong = song_song(lo, |&(i, phap)| {
            let a = giai(bo.anh.get(i as usize)?, phap)?;
            let nho = cac_muc_nho(&a).unwrap_or_default();
            Some((a, nho))
        });
        for x in xong {
            if x.is_none_or(|x| gui.send(x).is_err()) {
                return;
            }
        }
    }
}

impl MauAo {
    /// Đọc màu của bộ `bo`; phần thứ k = mảnh thứ k của bộ (đúng thứ tự lưới gộp).
    pub fn tu_bo(bo: &Arc<BoDo>) -> MauAo {
        let vl = |k: usize| bo.manh[k].vat_lieu.and_then(|i| bo.vat_lieu.get(i as usize));
        let ds = || (0..bo.manh.len()).filter_map(vl);
        let can: BTreeSet<(u32, bool)> = ds().filter_map(|v| Some((v.anh_mau?, false))).chain(ds().filter_map(|v| Some((v.anh_phap?, true)))).collect();
        // lượt 1: chỉ kiểm ảnh có dùng được không (bỏ điểm ảnh ngay); giải vài ảnh một lượt vì mỗi ảnh 2K tạm tốn ~30 MB
        let ds: Vec<(u32, bool)> = can.into_iter().collect();
        let tot: Vec<bool> = ds.chunks(SONG_SONG).flat_map(|lo| song_song(lo, |&(i, phap)| bo.anh.get(i as usize).and_then(|a| giai(a, phap)).is_some())).collect();
        let dung: Vec<(u32, bool)> = ds.into_iter().zip(tot).filter_map(|(k, t)| t.then_some(k)).collect();
        let cho: std::collections::BTreeMap<(u32, bool), usize> = dung.iter().enumerate().map(|(i, &k)| (k, i)).collect();
        // lượt 2 (luồng nền): giải mã + mipmap tiếp từng cặp ảnh; kênh không đệm nên chỉ vài ảnh nằm trong RAM cùng lúc
        let (gui, nhan) = sync_channel(0);
        let mut ra = MauAo { phan: Vec::new(), so_anh: dung.len(), cho: Mutex::new(nhan) };
        if !dung.is_empty() {
            let bo = bo.clone();
            std::thread::spawn(move || nap_dan(&bo, &dung, &gui));
        }
        let (mut d, mut t) = (0, 0);
        for (k, m) in bo.manh.iter().enumerate() {
            let v = vl(k);
            let anh = |i: Option<u32>, phap: bool| cho.get(&(i?, phap)).copied();
            ra.phan.push(PhanAo {
                dinh: d..d + m.dinh.len(),
                tam: t..t + m.tam.len(),
                mau_goc: v.map_or(VlVai::default().mau_goc, |v| [v.mau_goc[0], v.mau_goc[1], v.mau_goc[2]]),
                anh_mau: anh(v.and_then(|v| v.anh_mau), false),
                anh_phap: anh(v.and_then(|v| v.anh_phap), true),
            });
            (d, t) = (d + m.dinh.len(), t + m.tam.len());
        }
        ra
    }

    /// Lấy ảnh kế tiếp nếu luồng nền đã làm xong (không chờ).
    pub fn nhan_anh(&self) -> Result<AnhSan, TryRecvError> {
        self.cho.lock().map_err(|_| TryRecvError::Disconnected)?.try_recv()
    }

    /// `l` có đúng là lưới gộp của món này không (đủ đỉnh, đủ tam giác).
    fn khop(&self, l: &LuoiVe) -> bool {
        self.phan.last().is_some_and(|p| p.dinh.end == l.vi_tri.len() && p.tam.end == l.tam.len())
    }
}

/// Lưới riêng của phần `p` cắt từ lưới gộp `l`.
fn cat(l: &LuoiVe, p: &PhanAo) -> LuoiVe {
    let dau = p.dinh.start as u32;
    LuoiVe {
        vi_tri: l.vi_tri[p.dinh.clone()].to_vec(),
        phap: l.phap[p.dinh.clone()].to_vec(),
        uv: l.uv.as_ref().map(|u| u[p.dinh.clone()].to_vec()),
        tam: l.tam[p.tam.clone()].iter().map(|t| t.map(|i| i - dau)).collect(),
        dong: l.dong,
    }
}

/// Ảnh vải đang nằm trên bộ vẽ, theo món (đủ khi số id = `MauAo::so_anh`).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct AnhVai(Vec<(Arc<MauAo>, Vec<IdAnh>)>);

impl AnhVai {
    /// Giữ đúng ảnh của các món `moi`: món đã tải thì dùng lại, món mới thì tải dần (mỗi lần gọi trong ngân sách
    /// `NGAN_SACH`), món thôi mặc thì bỏ ảnh. Trả true khi mọi ảnh đã lên bộ vẽ.
    pub(crate) fn dat(&mut self, moi: &[Option<Arc<MauAo>>], bv: &mut dyn BoVe) -> bool {
        let t0 = Instant::now();
        let mut cu = std::mem::take(&mut self.0);
        for m in moi.iter().flatten() {
            if self.0.iter().any(|(c, _)| Arc::ptr_eq(c, m)) {
                continue;
            }
            let e = cu.iter().position(|(c, _)| Arc::ptr_eq(c, m)).map_or_else(|| (m.clone(), Vec::new()), |i| cu.swap_remove(i));
            self.0.push(e);
        }
        cu.iter().flat_map(|(_, id)| id).for_each(|&id| bv.bo_anh(id));
        for (m, ids) in &mut self.0 {
            while ids.len() < m.so_anh {
                if t0.elapsed() >= NGAN_SACH {
                    return false;
                }
                match m.nhan_anh() {
                    Ok((a, nho)) => ids.push(bv.tai_anh_san(&a, &nho)),
                    Err(TryRecvError::Empty) => return false,
                    Err(TryRecvError::Disconnected) => ids.push(0),
                }
            }
        }
        true
    }

    /// Ảnh của `m` đã lên bộ vẽ (có thể chưa đủ).
    pub(crate) fn id(&self, m: &Arc<MauAo>) -> &[IdAnh] {
        self.0.iter().find(|(c, _)| Arc::ptr_eq(c, m)).map_or(&[], |(_, id)| id)
    }
}

/// Kết quả tầng Vai → lưới lên cảnh (mỗi phần một lưới) + vật liệu của từng lưới; `None` = ảnh chưa lên đủ. Đồ lót (lưới đầu, nếu có) và món
/// không có màu thì giữ nguyên một lưới.
pub(crate) fn tach_tang(k: &KetQuaTang, anh: &mut AnhVai, bv: &mut dyn BoVe) -> Option<(Vec<LuoiVe>, Vec<VlVai>)> {
    if !anh.dat(&k.du_lieu.mau_ao, bv) {
        return None; // ảnh còn đang lên bộ vẽ: khung sau làm tiếp, áo chưa hiện
    }
    let (mut luoi, mut vl) = (Vec::new(), Vec::new());
    for (i, l) in k.luoi.iter().enumerate() {
        let mau = k.du_lieu.mau_ao.get(i).and_then(|m| m.as_ref()).filter(|m| m.khop(l));
        let Some(m) = mau else {
            let lot = k.du_lieu.do_lot.filter(|_| i == 0);
            vl.push(lot.map_or_else(VlVai::default, |mau_goc| VlVai { mau_goc, ..VlVai::default() }));
            luoi.push(l.clone());
            continue;
        };
        let id = anh.id(m);
        for p in &m.phan {
            luoi.push(cat(l, p));
            vl.push(VlVai { mau: p.anh_mau.map(|a| id[a]), mau_goc: p.mau_goc, phap: p.anh_phap.map(|a| id[a]), ..VlVai::default() });
        }
    }
    Some((luoi, vl))
}
