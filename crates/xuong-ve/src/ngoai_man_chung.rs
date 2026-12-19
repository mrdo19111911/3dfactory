//! Bộ vẽ chung của `ve_ngoai` (kho riêng cho từng ứng dụng) — con của `ngoai_man` để dùng được các trường riêng của `NgoaiMan`.

use super::*;
use std::sync::Mutex;

/// Số kho ứng dụng `ve_ngoai` giữ tối đa (kể cả kho đang lắp trong bộ vẽ).
pub const SO_KHO_VE_NGOAI_TOI_DA: usize = 8;

/// Bộ vẽ chung của `ve_ngoai`: một `NgoaiMan` + kho riêng cho từng ứng dụng (xem doc đầu tệp).
struct VeChung {
    nm: NgoaiMan,
    /// (địa chỉ ứng dụng, dấu dùng) của kho đang lắp trong `nm`; None = kho trống ban đầu, chưa thuộc ai.
    dang: Option<(usize, DauDung)>,
    /// Kho của các ứng dụng khác: (địa chỉ, kho, dấu dùng).
    cat: Vec<(usize, KhoLuoi, DauDung)>,
    luot: u64,
    /// Id lớn nhất đã cấp ở mọi kho.
    id_max: u32,
}

/// Dấu dùng của một kho: (số lượt đã dùng, lượt dùng cuối). Thu hồi kho có dấu NHỎ NHẤT = ít dùng nhất, hoà thì
/// lâu không dùng nhất (LFU): n > `SO_KHO_VE_NGOAI_TOI_DA` ứng dụng gọi vòng tròn thì LRU tráo hết (mọi lời gọi Err),
/// còn LFU giữ nguyên các kho đã dùng nhiều — chỉ kho mới tạo (1 lượt) bị thu hồi.
type DauDung = (u64, u64);

impl VeChung {
    /// Lắp kho của ứng dụng `dc` vào bộ vẽ (lấy từ chỗ cất, hoặc tạo mới). Đúng ứng dụng đang lắp → không làm gì.
    fn lap_kho(&mut self, dc: usize) {
        self.luot += 1;
        // kể cả lượt trước bị panic giữa chừng (chưa kịp cập nhật id_max)
        self.id_max = self.id_max.max(self.nm.bv.kho.moc_id());
        let so = match self.dang {
            Some((d, (so, _))) if d == dc => so,
            None => {
                self.nm.kho_moi = true;
                0
            }
            Some((d, dau)) => {
                let (kho, so) = match self.cat.iter().position(|e| e.0 == dc) {
                    Some(i) => {
                        let (_, k, (so, _)) = self.cat.swap_remove(i);
                        (k, so)
                    }
                    None => {
                        self.nm.kho_moi = true;
                        (KhoLuoi::moi(&self.nm.may, &self.nm.hang), 0)
                    }
                };
                let cu = std::mem::replace(&mut self.nm.bv.kho, kho);
                self.cat.push((d, cu, dau));
                if self.cat.len() >= SO_KHO_VE_NGOAI_TOI_DA {
                    let i = (0..self.cat.len()).min_by_key(|&i| self.cat[i].2).expect("không rỗng");
                    let (_, bo, _) = self.cat.swap_remove(i);
                    eprintln!("xuong-ve: CẢNH BÁO ve_ngoai: quá {SO_KHO_VE_NGOAI_TOI_DA} ứng dụng — thu hồi kho ít dùng nhất ({} lưới)", bo.so_luoi());
                }
                so
            }
        };
        self.dang = Some((dc, (so + 1, self.luot)));
        self.nm.bv.kho.nang_moc_id(self.id_max);
    }
}

fn ve_chung() -> &'static Mutex<Option<VeChung>> {
    // Để trong biến tĩnh (không bao giờ bị huỷ): huỷ tài nguyên wgpu lúc luồng kết thúc
    // (thread_local) chạm vào thread_local của chính wgpu đã bị huỷ → panic.
    static CHUNG: Mutex<Option<VeChung>> = Mutex::new(None);
    &CHUNG
}

/// (số kho ứng dụng, tổng số lưới, tổng số ảnh) mà `ve_ngoai` đang giữ — để đo, kiểm rò.
pub fn thong_ke_ve_ngoai() -> (usize, usize, usize) {
    let o = ve_chung().lock().unwrap_or_else(|e| e.into_inner());
    let Some(c) = o.as_ref() else { return (0, 0, 0) };
    let khos = std::iter::once(&c.nm.bv.kho).chain(c.cat.iter().map(|e| &e.1));
    let (l, a) = khos.fold((0, 0), |(l, a), k| (l + k.so_luoi(), a + k.anh().so_anh()));
    (c.cat.len() + c.dang.is_some() as usize, l, a)
}

/// Chạy MỘT khung của `u` (tiến `dt` giây) và vẽ ra ảnh `rong × cao` sRGB từ máy quay `may` (xem `NgoaiMan::ve`).
/// Không mở cửa sổ; gọi được từ mọi luồng (kể cả `cargo test`); các luồng gọi cùng lúc thì lần lượt chờ nhau.
/// Thiết bị + ống dẫn được tái dùng giữa các lần gọi; kho lưới/ảnh riêng theo từng ứng dụng (địa chỉ `u`), nên
/// nhiều ứng dụng sống lâu gọi xen kẽ được (tối đa `SO_KHO_VE_NGOAI_TOI_DA`; quá thì kho ít dùng nhất bị thu hồi
/// và ứng dụng đó nhận Err khi cảnh còn dùng lưới cũ — các ứng dụng dùng nhiều vẫn vẽ đúng). Lỗi: không có GPU, cỡ sai, kho đã bị bỏ, hoặc gọi lồng.
pub fn ve_ngoai(u: &mut dyn UngDung, rong: u32, cao: u32, may: &MayQuay, dt: f32) -> Result<AnhRgba8, String> {
    thread_local! {
        static DANG_VE: Cell<bool> = const { Cell::new(false) };
    }
    if DANG_VE.get() {
        return Err("ve_ngoai: gọi lồng trong lúc đang vẽ — không hỗ trợ".into());
    }
    let gpu = gpu_chung()?;
    // ứng dụng panic giữa chừng thì khoá bị "nhiễm độc" — bộ vẽ vẫn dùng được (khung sau ghi đè mọi thứ)
    let mut o = ve_chung().lock().unwrap_or_else(|e| e.into_inner());
    DANG_VE.set(true);
    let _co = CoDangVe(&DANG_VE);
    let c = o.get_or_insert_with(|| VeChung { nm: NgoaiMan::moi(gpu), dang: None, cat: Vec::new(), luot: 0, id_max: 0 });
    c.lap_kho(u as *mut dyn UngDung as *mut () as usize);
    let kq = c.nm.ve(u, rong, cao, may, dt);
    c.nm.kho_moi = false;
    c.id_max = c.id_max.max(c.nm.bv.kho.moc_id());
    kq
}
