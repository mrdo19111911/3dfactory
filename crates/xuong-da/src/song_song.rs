//! Gắn da + pháp tuyến đa luồng: chia khối liền nhau, các khối chạy trên bể luồng thường trú (`be_luong`;
//! luồng gọi cũng tự làm khối). Mỗi phần tử tính độc lập với cùng dãy phép tính như bản một luồng → kết quả
//! trùng bản một luồng TỪNG BIT với mọi số luồng. Lưới nhỏ tự rơi về một luồng (tạo luồng tốn hơn phần lợi).

use crate::lbs::{lbs_csr, lbs_khoi};
use crate::phap::{luoi_cuc_bo, phap_khoi_lat, phap_mat_khoi, phap_tu_mat_khoi, KeTam};
use std::ops::Range;
use xuong_kieu::kieu::{Da, GanDa, Mat4, NhanVat, Vec3};

/// Mỗi luồng cần ít nhất chừng này đỉnh thì mới chia (dưới ngưỡng: chi phí tạo luồng ~20–50 µs/luồng lớn
/// hơn thời gian gắn da của khối).
pub const DINH_MOI_LUONG: usize = 32_768;

/// Chia `n` đỉnh thành tối đa `so_khoi` khoảng liền nhau, phủ đủ `0..n`, chênh nhau ≤ 1 đỉnh.
/// `n == 0` → rỗng; `so_khoi == 0` coi như 1.
pub fn chia_khoi(n: usize, so_khoi: usize) -> Vec<Range<usize>> {
    let k = so_khoi.max(1).min(n);
    (0..k).map(|i| khoang(n, k, i)).collect()
}

/// Khoảng thứ `i` trong `k` khoảng của `0..n` (như `chia_khoi`, không cấp phát).
fn khoang(n: usize, k: usize, i: usize) -> Range<usize> {
    let (co_ban, du) = (n / k, n % k);
    let dau = i * co_ban + i.min(du);
    dau..dau + co_ban + usize::from(i < du)
}

/// Số luồng thật dùng cho `n` đỉnh khi xin `so_luong` (0/1 = một luồng): không quá `n / DINH_MOI_LUONG`.
pub fn so_luong_hieu_luc(n: usize, so_luong: usize) -> usize {
    so_luong.max(1).min((n / DINH_MOI_LUONG).max(1))
}

/// Con trỏ đầu lát cắt, chia cho các luồng của bể (mỗi luồng chỉ dựng lát con RỜI NHAU từ nó).
struct ConTro<T>(*mut T);
// SAFETY: chỉ dùng trong `chia_chay` để dựng các lát `&mut [T]` rời nhau; gửi `&mut [T]` sang luồng khác
// hợp lệ khi `T: Send`.
unsafe impl<T: Send> Sync for ConTro<T> {}
impl<T> ConTro<T> {
    fn lay(&self) -> *mut T {
        self.0
    }
}

/// Chia `ra` thành `so_khoi` khối (như `chia_khoi`) và gọi `f(đầu khối, khối)` song song trên bể luồng
/// thường trú (`be_luong`, không tạo luồng mỗi lần gọi). Không cấp phát; `so_khoi ≤ 1` → gọi thẳng trên
/// luồng hiện tại. Panic trong `f` được ném lại SAU khi mọi khối đã xong.
pub fn chia_chay<T: Send>(ra: &mut [T], so_khoi: usize, f: impl Fn(usize, &mut [T]) + Sync) {
    chia_chay_luong(ra, so_khoi, so_khoi, f);
}

/// Như `chia_chay` nhưng chỉ dùng tối đa `so_luong` luồng (kể cả luồng gọi) cho `so_khoi` khối.
fn chia_chay_luong<T: Send>(ra: &mut [T], so_khoi: usize, so_luong: usize, f: impl Fn(usize, &mut [T]) + Sync) {
    let n = ra.len();
    let k = so_khoi.max(1).min(n);
    if k <= 1 {
        f(0, ra);
        return;
    }
    let con = ConTro(ra.as_mut_ptr());
    crate::be_luong::chay(k, so_luong, &|i| {
        let r = khoang(n, k, i);
        // SAFETY: các `khoang(n, k, i)` rời nhau và nằm trong `0..n`; `be_luong::chay` gọi mỗi `i` đúng một
        // lần và chỉ trả về khi mọi lần gọi đã xong (kể cả khi panic), trong lúc `ra` vẫn bị mượn độc quyền.
        let khoi = unsafe { std::slice::from_raw_parts_mut(con.lay().add(r.start), r.len()) };
        f(r.start, khoi)
    });
}

/// LBS chia đúng `so_khoi` khối (không xét ngưỡng — để kiểm trùng bit với số luồng bất kỳ).
pub fn lbs_chia(da: &Da, ma_tran_da: &[Mat4], dinh: &[Vec3], ra: &mut [Vec3], so_khoi: usize) {
    chia_chay(ra, so_khoi, |dau, khoi| lbs_khoi(da, ma_tran_da, dinh, dau, khoi));
}

/// Số khối mỗi luồng ở đường công khai: khối nhỏ hơn → luồng xong trước giành tiếp, một luồng bị hệ điều
/// hành tạm dừng chỉ giữ lại 1/(4k) việc thay vì 1/k (đỡ đuôi chậm p90 khi máy đông việc).
const KHOI_MOI_LUONG: usize = 4;

/// LBS `so_luong` luồng (lưới nhỏ tự rơi về một luồng); kết quả trùng `lbs_csr` từng bit.
pub fn lbs_song_song(da: &Da, ma_tran_da: &[Mat4], dinh: &[Vec3], ra: &mut [Vec3], so_luong: usize) {
    match so_luong_hieu_luc(ra.len(), so_luong) {
        1 => lbs_csr(da, ma_tran_da, dinh, ra),
        k => chia_chay_luong(ra, k * KHOI_MOI_LUONG, k, |dau, khoi| lbs_khoi(da, ma_tran_da, dinh, dau, khoi)),
    }
}

/// Pháp tuyến đỉnh chia đúng `so_khoi` khối, mỗi khối tính theo lát (`phap::phap_khoi_lat`, một lượt, bộ đệm
/// mặt nhỏ trong cache mỗi luồng). Trùng `phap::phap_tuyen_gather` từng bit. `mat` KHÔNG còn dùng (bản hai
/// lượt cũ cần bộ đệm mặt cả lưới; giữ tham số cho chữ ký cũ).
pub fn phap_chia(dinh: &[Vec3], tam: &[[u32; 3]], ke: &KeTam, mat: &mut Vec<Vec3>, ra: &mut [Vec3], so_khoi: usize) {
    // Đã thử: (1) bản một lượt tính thẳng (mỗi mặt tính 3 lần): 1 luồng chậm gấp ~2 bản hai lượt; (2) hai
    // lượt mặt → đỉnh (DA-1.9 vòng 1–2): 12 MB pháp tuyến mặt ghi rồi đọc lại qua RAM, 500k/8 luồng sát 4 ms.
    let _ = mat;
    chia_chay(ra, so_khoi, |dau, khoi| phap_khoi_lat(dinh, tam, ke, dau, khoi));
}

/// Pháp tuyến đỉnh `so_luong` luồng (lưới nhỏ tự rơi về một luồng). Một luồng hoặc lưới không cục bộ: hai
/// lượt qua `mat` (bộ đệm pháp tuyến mặt, giữ giữa các khung); đa luồng trên lưới cục bộ: theo lát.
/// Mọi đường trùng `phap::phap_tuyen_gather` từng bit.
pub fn phap_song_song(dinh: &[Vec3], tam: &[[u32; 3]], ke: &KeTam, mat: &mut Vec<Vec3>, ra: &mut [Vec3], so_luong: usize) {
    match so_luong_hieu_luc(ra.len(), so_luong) {
        // Một luồng: hai lượt (mỗi mặt tính một lần). Antonia 36k không cục bộ (`luoi_cuc_bo` = false): bản
        // theo lát rơi về tính thẳng, chậm ~2,3 lần (1,70 so với 0,72 ms, đo xen kẽ).
        1 => {
            mat.resize(tam.len(), Vec3::ZERO);
            phap_mat_khoi(dinh, tam, 0, mat);
            phap_tu_mat_khoi(mat, ke, 0, ra);
        }
        k if luoi_cuc_bo(ke) => {
            chia_chay_luong(ra, k * KHOI_MOI_LUONG, k, |dau, khoi| phap_khoi_lat(dinh, tam, ke, dau, khoi))
        }
        // Lưới không cục bộ: hai lượt đa luồng (bản DA-1.9 vòng 1–2).
        k => {
            mat.resize(tam.len(), Vec3::ZERO);
            chia_chay_luong(mat, k * KHOI_MOI_LUONG, k, |dau, khoi| phap_mat_khoi(dinh, tam, dau, khoi));
            let mat = &mat[..];
            chia_chay_luong(ra, k * KHOI_MOI_LUONG, k, |dau, khoi| phap_tu_mat_khoi(mat, ke, dau, khoi));
        }
    }
}

/// Gắn da LBS đa luồng (`so_luong` luồng, 0/1 = một luồng).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GanLbsSongSong {
    pub so_luong: usize,
    pub da: Da,
}

impl GanDa for GanLbsSongSong {
    fn chuan_bi(&mut self, nv: &NhanVat) {
        self.da = nv.da.clone().unwrap_or_default();
    }

    fn gan(&self, ma_tran_da: &[Mat4], dinh_nghi: &[Vec3], ra: &mut [Vec3]) {
        lbs_song_song(&self.da, ma_tran_da, dinh_nghi, ra, self.so_luong);
    }
}

#[cfg(test)]
mod test {
    use super::chia_chay_luong;

    /// `so_luong` luồng cho nhiều khối hơn: mỗi phần tử đúng một lần, không quá `so_luong` luồng khác nhau.
    #[test]
    fn gioi_han_so_luong() {
        for (khoi, luong) in [(32usize, 8usize), (12, 3), (5, 1), (9, 20)] {
            let mut v = vec![(usize::MAX, None); 10_000];
            chia_chay_luong(&mut v, khoi, luong, |dau, k| {
                std::thread::sleep(std::time::Duration::from_micros(300));
                let id = std::thread::current().id();
                k.iter_mut().enumerate().for_each(|(o, x)| *x = (dau + o, Some(id)));
            });
            assert!(v.iter().enumerate().all(|(i, x)| x.0 == i), "mỗi phần tử đúng một lần");
            let mut ids: Vec<_> = v.iter().map(|x| format!("{:?}", x.1)).collect();
            ids.sort();
            ids.dedup();
            assert!(ids.len() <= luong.min(khoi), "{khoi} khối/{luong} luồng: dùng {} luồng", ids.len());
        }
    }
}
