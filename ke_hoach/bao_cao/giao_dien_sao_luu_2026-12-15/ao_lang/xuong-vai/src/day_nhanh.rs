//! Đường nhanh `DayAoNhanh` của đẩy áo (VAI-2.7; thuật toán ở đầu `day_ao`). Mỗi khung:
//! 0. Phần chỉ phụ thuộc thân (`than_khung::ThanKhung::chuan_bi`: tam giác tính sẵn, khớp cây hộp bao, đánh dấu
//!    tam giác nguy) — MỘT lần mỗi khung, dùng chung cho mọi mảnh (`day_voi`); `day` tự chuẩn bị cho riêng mảnh.
//! 1. Song song (≤ `LUONG_TOI_DA` luồng, mỗi luồng một đoạn đỉnh liền ≥ `DINH_MOI_LUONG`): đi bộ + đẩy theo mặt
//!    phẳng, ghi kc đi bộ và cờ của mỗi đỉnh.
//! 2. Chỉ khi thân có tam giác nguy (nếp gập / chạm): đỉnh không chứng nhận được an toàn → đẩy chính xác
//!    (`nep_gap`), cũng chia đoạn như pha 1.
//! Mỗi đỉnh độc lập, cùng dãy phép tính → kết quả trùng từng bit với mọi số luồng; đếm cộng theo thứ tự đoạn.

use crate::bam_truot::kiem_luoi;
use crate::day_ao::di_bo;
use crate::ke_tam::ke_canh;
use crate::kieu::{DayAoNhanh, SoDoDay, Vec3};
use crate::nep_gap::{day_chinh_xac, NhoDay};
use crate::than_khung::{khoang_nguy, so_luong, ThanKhung};
use xuong_va_cham::kc_luoi::KcLuoi;

/// Số luồng tối đa của `DayAoNhanh::day_voi`.
pub const LUONG_TOI_DA: usize = 8;
/// Mỗi luồng cần ít nhất chừng này đỉnh áo mới chia (tạo luồng ~20–50 µs).
pub const DINH_MOI_LUONG: usize = 2048;
/// Cờ đỉnh sau pha 1: đã dời / đi bộ phải lùi về điểm gần nhất.
const DA_DOI: u8 = 1;
const DA_LUI: u8 = 2;

impl DayAoNhanh {
    /// Dựng ở tư thế hiện tại: tam giác thân gần nhất của mỗi đỉnh áo (cây hộp bao `KcLuoi`), kề cạnh, cây hộp bao
    /// thân riêng (cho `day`). Lỗi: đỉnh không hữu hạn, chỉ số sai, thân không có tam giác.
    pub fn moi(dinh_ao: &[Vec3], than_dinh: &[Vec3], than_tam: &[[u32; 3]]) -> Result<DayAoNhanh, String> {
        kiem(dinh_ao, than_dinh, than_tam)?;
        let mut d = DayAoNhanh::moi_voi(dinh_ao, than_dinh, than_tam, &KcLuoi::moi(than_dinh, than_tam))?;
        d.nho.than = ThanKhung::moi(than_dinh, than_tam);
        Ok(d)
    }

    /// Như `moi` nhưng dùng `kc` (`KcLuoi` của CHÍNH thân nghỉ này, dựng sẵn một lần cho mọi mảnh) và KHÔNG dựng
    /// cây thân riêng: chỉ dùng được với `day_voi` (thân khung chung).
    pub fn moi_voi(dinh_ao: &[Vec3], than_dinh: &[Vec3], than_tam: &[[u32; 3]], kc: &KcLuoi) -> Result<DayAoNhanh, String> {
        kiem(dinh_ao, than_dinh, than_tam)?;
        let tam_dinh = dinh_ao.iter().map(|&p| kc.diem_gan(p).1).collect();
        let nho = NhoDay { so_luong: so_luong().min(LUONG_TOI_DA), ..Default::default() };
        Ok(DayAoNhanh { ke: ke_canh(than_tam), tam_dinh, nho })
    }

    /// Đẩy `dinh_ao` ra ≥ `offset` khỏi thân `than_dinh` (cùng topology `than_tam` lúc dựng), tự chuẩn bị thân
    /// khung riêng. Nhiều mảnh cùng thân: dùng `ThanKhung::chuan_bi` một lần + `day_voi` (nhanh hơn, trùng bit).
    pub fn day(&mut self, dinh_ao: &mut [Vec3], than_dinh: &[Vec3], than_tam: &[[u32; 3]], offset: f32) -> SoDoDay {
        assert_eq!(than_tam.len(), self.ke.len(), "DayAoNhanh::day: số tam giác thân khác lúc dựng");
        assert!(self.nho.than.co_cay_dung(), "DayAoNhanh::day: dựng bằng moi_voi (không có cây thân riêng) → dùng day_voi");
        let mut than = std::mem::take(&mut self.nho.than);
        than.chuan_bi(than_dinh, than_tam, offset);
        let s = self.day_voi(dinh_ao, &than, than_dinh, than_tam);
        self.nho.than = than;
        s
    }

    /// Đẩy với thân khung `than` đã `chuan_bi(than_dinh, than_tam, offset)`. Đỉnh đủ xa giữ nguyên bit; đỉnh
    /// không hữu hạn giữ nguyên và được đếm.
    pub fn day_voi(&mut self, dinh_ao: &mut [Vec3], than: &ThanKhung, than_dinh: &[Vec3], than_tam: &[[u32; 3]]) -> SoDoDay {
        assert_eq!(dinh_ao.len(), self.tam_dinh.len(), "DayAoNhanh::day: số đỉnh áo khác lúc dựng");
        assert_eq!(than_tam.len(), self.ke.len(), "DayAoNhanh::day: số tam giác thân khác lúc dựng");
        assert_eq!(than.so_tam(), than_tam.len(), "DayAoNhanh::day_voi: thân khung chưa chuẩn bị cho thân này");
        let n = dinh_ao.len();
        let DayAoNhanh { ke, tam_dinh, nho } = self;
        (nho.kc.resize(n, 0.0), nho.co.resize(n, 0));
        let offset = than.offset;
        let k = nho.so_luong.clamp(1, (n / DINH_MOI_LUONG).max(1));
        let co = n.div_ceil(k).max(1);
        let c = Chung { ke, than, dinh: than_dinh, tam: than_tam, offset, m: khoang_nguy(offset) };
        let doan: Vec<_> =
            dinh_ao.chunks_mut(co).zip(tam_dinh.chunks_mut(co)).zip(nho.kc.chunks_mut(co).zip(nho.co.chunks_mut(co))).collect();
        let mut tong = chay_doan(doan, |((d, t), (kc, f))| di_doan(&c, d, t, kc, f));
        if than.co_nguy() {
            let doan: Vec<_> =
                dinh_ao.chunks_mut(co).zip(tam_dinh.chunks_mut(co)).zip(nho.kc.chunks(co).zip(nho.co.chunks(co))).collect();
            let s = chay_doan(doan, |((d, t), (kc, f))| nguy_doan(&c, d, t, kc, f));
            cong(&mut tong, s);
        }
        tong
    }
}

/// Kiểm đầu vào lúc dựng (áo trước, rồi thân, như bản cũ).
fn kiem(dinh_ao: &[Vec3], than_dinh: &[Vec3], than_tam: &[[u32; 3]]) -> Result<(), String> {
    kiem_luoi("áo", dinh_ao, &[])?;
    kiem_luoi("thân", than_dinh, than_tam)?;
    if than_tam.is_empty() {
        return Err("thân không có tam giác".into());
    }
    Ok(())
}

/// Chạy `f` trên từng đoạn (đoạn cuối ở luồng gọi), cộng đếm theo thứ tự đoạn.
fn chay_doan<T: Send, F: Fn(T) -> SoDoDay + Sync>(mut doan: Vec<T>, f: F) -> SoDoDay {
    let mut tong = SoDoDay::default();
    let cuoi = doan.pop();
    std::thread::scope(|s| {
        let f = &f;
        let tay: Vec<_> = doan.into_iter().map(|x| s.spawn(move || f(x))).collect();
        let r = cuoi.map(f);
        tay.into_iter().for_each(|h| cong(&mut tong, h.join().expect("luồng đẩy áo")));
        r.into_iter().for_each(|r| cong(&mut tong, r));
    });
    tong
}

/// Dữ liệu chung (chỉ đọc) cho mọi đoạn đỉnh áo.
struct Chung<'a> {
    ke: &'a [[u32; 3]],
    than: &'a ThanKhung,
    dinh: &'a [Vec3],
    tam: &'a [[u32; 3]],
    offset: f32,
    /// Khoảng xét tam giác nguy (m).
    m: f32,
}

fn cong(a: &mut SoDoDay, b: SoDoDay) {
    a.so_day = a.so_day.wrapping_add(b.so_day);
    a.so_lui = a.so_lui.wrapping_add(b.so_lui);
    a.so_khong_huu_han += b.so_khong_huu_han;
    a.so_chinh_xac += b.so_chinh_xac;
}

/// Pha 1 cho một đoạn: đi bộ + đẩy theo mặt phẳng; ghi kc đi bộ (`kc`) và cờ (`co`).
fn di_doan(c: &Chung, dinh: &mut [Vec3], tam: &mut [u32], kc: &mut [f32], co: &mut [u8]) -> SoDoDay {
    let mut s = SoDoDay::default();
    for (((p, t), kc), f) in dinh.iter_mut().zip(tam.iter_mut()).zip(kc.iter_mut()).zip(co.iter_mut()) {
        (*kc, *f) = (f32::NAN, 0);
        if !p.is_finite() {
            s.so_khong_huu_han += 1;
            continue;
        }
        let (q, d, lui) = di_bo(*p, t, c.ke, &c.than.mat, c.dinh, c.tam, c.offset);
        if !q.is_finite() {
            s.so_khong_huu_han += 1;
            continue;
        }
        (*kc, *f) = (d, if lui { DA_LUI } else { 0 });
        s.so_lui += lui as u32;
        if q != *p {
            (s.so_day, *f, *p) = (s.so_day + 1, *f | DA_DOI, q);
        }
    }
    s
}

/// Pha 2 cho một đoạn: đỉnh gần tam giác nguy (trong 2·kc + m) → đẩy chính xác; trả phần đếm thay đổi.
fn nguy_doan(c: &Chung, dinh: &mut [Vec3], tam: &mut [u32], kc: &[f32], co: &[u8]) -> SoDoDay {
    let mut s = SoDoDay::default();
    for (((p, t), &d), &f) in dinh.iter_mut().zip(tam.iter_mut()).zip(kc).zip(co) {
        // Đỉnh gần (đã đẩy, d ≤ m/2): tam giác sai phải cách ≤ d. Đỉnh xa: có thể nằm trong phần thân khác chồng
        // lên → xét rộng 2d + m.
        let tam_xet = if d <= 0.5 * c.m { d } else { 2.0 * d + c.m };
        if !d.is_finite() || c.than.o.an_toan(*p, tam_xet) {
            continue;
        }
        let (q, lui) = day_chinh_xac(*p, d, t, c.than, c.dinh, c.tam, c.offset);
        s.so_chinh_xac += 1;
        if !q.is_finite() {
            s.so_khong_huu_han += 1;
            continue;
        }
        // Đếm "đã dời"/"lùi" của đỉnh theo kết quả cuối (bù phần pha 1 đã đếm).
        s.so_day = s.so_day.wrapping_add((q != *p && f & DA_DOI == 0) as u32);
        s.so_lui = s.so_lui.wrapping_add(lui as u32).wrapping_sub((f & DA_LUI != 0) as u32);
        *p = q;
    }
    s
}
