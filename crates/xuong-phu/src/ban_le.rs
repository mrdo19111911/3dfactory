//! Xương SỬA KHỚP BẢN LỀ (khuỷu, gối) — bản Rust của `bo_xuong/phu.py::them_sua_khop` và `bo_xuong/_phu_vong.py`
//! (trong_so_vong, o_vong, phan_vong, them_vong; SO_VONG, RONG): SO_VONG vòng × 4 múi, con của `tren`, gốc ở tâm
//! khớp; vòng k xoay k/(SO_VONG+1) góc gập; dải ±RONG·r quanh khớp. Thêm xong đo bảng K trên da (`can::can_bang`),
//! ghi vào `GhiPhu::bang_k` / `hinh`. Tính ở f64 như Python. Toán vòng × múi: `ban_le/vong.rs`.

use xuong_kieu::kieu::{BoKhung, LopXuong, Mat4, NhanVat, TuThe, Vec3};

use crate::kieu::{BoBa, GhiPhu, LoiPhu, LuatPhu, XuongPhu};
use crate::trong_so as ts;

mod vong;

pub use vong::{o_vong, phan_vong, them_vong, them_vong_voi, trong_so_vong, u_doc};

/// Số vòng mỗi khớp (`SO_VONG` của `_phu_vong.py`). Ba hằng này = cấu hình V1; #14 (mặc định DA-5.2) trùng giá trị.
pub const SO_VONG: usize = 3;
/// Bề rộng dải gập h = RONG · r (bản lề / khớp cầu).
pub const RONG_BAN_LE: f64 = 2.0;
pub const RONG_CAU: f64 = 2.0;

/// Loại xương sửa khớp bản lề.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BanLe {
    pub k_toi_da: Option<usize>,
}

/// Kết quả `them_vong` cho một khớp: bộ ba mới, ma trận nghỉ (so_vong·4), phần góc gập của từng xương mới.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KetQuaVong {
    pub bo_ba: BoBa,
    pub nghi: Vec<Mat4>,
    pub phan: Vec<f32>,
}

/// Tên `so` múi bản lề của khớp ở đầu `duoi`.
pub fn ten_sua(duoi: &str, so: usize) -> Vec<String> {
    (1..=so).map(|k| format!("{duoi}_sua{k}")).collect()
}

/// Bán kính chi ở khớp: trung bình khoảng cách đỉnh–trục, trọng số `nhuong` (None nếu không có vùng trộn).
pub fn ban_kinh_khop(r: &[f64], nhuong: &[f64]) -> Option<f64> {
    let tong: f64 = nhuong.iter().sum();
    nhuong.iter().any(|&x| x > 0.0).then(|| r.iter().zip(nhuong).map(|(a, b)| a * b).sum::<f64>() / tong)
}

/// Toạ độ dọc trục `duoi` của từng đỉnh (gốc ở đầu `duoi`).
pub fn doc_truc(khung: &BoKhung, dinh: &[Vec3], i_duoi: usize) -> Vec<f64> {
    let m = khung.xuong[i_duoi].nghi.as_dmat4();
    let (goc, y) = (m.w_axis.truncate(), m.y_axis.truncate());
    dinh.iter().map(|p| (p.as_dvec3() - goc).dot(y)).collect()
}

/// Tham số luật vòng × múi của `them_sua_khop_voi`. `Default` = đúng Python (khuỷu/gối); đốt ngón dùng bộ khác
/// (`ngon.rs`): ít vòng hơn, dải kẹp theo độ dài đốt, chỉ chia lại đỉnh đã dính `duoi`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThamSoVong {
    pub loai: &'static str,
    pub so_vong: usize,
    /// h = rong · r, kẹp ≤ tran_dai · (xương ngắn hơn của khớp).
    pub rong: f64,
    pub tran_dai: f64,
    /// Chỉ nới dải theo mức đỉnh đã dính `duoi` (như khớp cầu) — đỉnh thuần `tren` giữ nguyên.
    pub chi_phia_duoi: bool,
    /// Trần |K| của bảng K (bội r).
    pub k_tran: f64,
}

impl Default for ThamSoVong {
    fn default() -> Self {
        ThamSoVong { loai: "ban_le", so_vong: SO_VONG, rong: RONG_BAN_LE, tran_dai: f64::INFINITY, chi_phia_duoi: false,
                     k_tran: crate::can::K_TRAN }
    }
}

/// `them_sua_khop(nv, ds, k_toi_da, khop_cau=False)` của Python.
pub fn them_sua_khop(nv: &NhanVat, ds: &[LuatPhu], k_toi_da: Option<usize>)
                     -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
    them_sua_khop_voi(nv, ds, k_toi_da, &ThamSoVong::default())
}

/// `them_sua_khop` với tham số vòng × múi `ts_v` (mặc định = Python, kết quả trùng từng bit).
pub fn them_sua_khop_voi(nv: &NhanVat, ds: &[LuatPhu], k_toi_da: Option<usize>, ts_v: &ThamSoVong)
                         -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
    let (kh, n) = (&nv.khung, nv.dinh.len());
    let mut bb = ts::da_bo_ba(nv.da.as_ref().ok_or(LoiPhu::ThieuDa)?);
    let (mut ten, mut cha, mut nghi, mut dai, mut ghi) = (vec![], vec![], vec![], vec![], vec![]);
    for luat in ds {
        let duoi = luat.duoi.as_deref().ok_or_else(|| LoiPhu::Khac(format!("bản lề '{}' thiếu duoi", luat.tren)))?;
        let it = kh.vi_tri(&luat.tren).ok_or_else(|| LoiPhu::KhongCoXuong(luat.tren.clone()))?;
        let idu = kh.vi_tri(duoi).ok_or_else(|| LoiPhu::KhongCoXuong(duoi.into()))?;
        if kh.xuong[idu].cha != Some(it) {
            return Err(LoiPhu::KhongPhaiCon { tren: luat.tren.clone(), duoi: duoi.into() });
        }
        if kh.vi_tri(&ten_sua(duoi, 1)[0]).is_some() {
            return Err(LoiPhu::DaCoXuongPhu(duoi.into()));
        }
        let ho = |i: usize| -> Vec<u32> {
            std::iter::once(i).chain(ts::xuong_phu_con(kh, i, LopXuong::Xoan)).map(|j| j as u32).collect()
        };
        let (ho_t, ho_d) = (ho(it), ho(idu));
        let (w_t, w_d) = (ts::tong_theo_dinh(&bb, &ho_t, n), ts::tong_theo_dinh(&bb, &ho_d, n));
        let nhuong: Vec<f64> = w_t.iter().zip(&w_d).map(|(a, b)| a.min(*b)).collect(); // vùng trộn sẵn có
        let m = ts::mui(kh, &nv.dinh, idu);
        let Some(ban_kinh) = ban_kinh_khop(&m.r, &nhuong) else { continue };
        let h = (ts_v.rong * ban_kinh).min(ts_v.tran_dai * kh.xuong[it].dai.min(kh.xuong[idu].dai) as f64);
        let kq = them_vong_voi(kh, &nv.dinh, &bb, [it, idu], [&ho_t, &ho_d], [&w_t, &w_d], h,
                               kh.so_xuong() + ten.len(), ts_v.so_vong, ts_v.chi_phia_duoi);
        bb = kq.bo_ba;
        let ten_moi = ten_sua(duoi, kq.phan.len());
        ten.extend(ten_moi.iter().cloned());
        cha.extend(std::iter::repeat_n(it, kq.phan.len()));
        dai.extend(std::iter::repeat_n(ban_kinh as f32, kq.phan.len()));
        nghi.extend(kq.nghi);
        ghi.push(GhiPhu { loai: ts_v.loai.into(), tren: luat.tren.clone(), duoi: Some(duoi.into()), ten: ten_moi,
                          he_so: kq.phan, ban_kinh: ban_kinh as f32, rong: h as f32, ..Default::default() });
    }
    let khung = ts::noi_xuong(kh, &ten, &cha, &nghi, &dai, LopXuong::Sua)?;
    let da = ts::bo_ba_thanh_da(&bb, n, k_toi_da);
    let ra = NhanVat { khung, da: Some(da), ..nv.clone() };
    crate::can::can_bang(&ra, &mut ghi, None, ts_v.k_tran)?;
    Ok((ra, ghi))
}

impl XuongPhu for BanLe {
    fn loai(&self) -> &'static str {
        "ban_le"
    }
    fn luat_mac_dinh(&self, khung: &BoKhung) -> Vec<LuatPhu> {
        crate::luat::luat_sua_mac_dinh(khung)
    }
    fn them(&self, nv: &NhanVat, luat: &[LuatPhu]) -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
        them_sua_khop(nv, luat, self.k_toi_da)
    }
    fn them_khong_cat(&self, nv: &NhanVat, luat: &[LuatPhu]) -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
        them_sua_khop(nv, luat, None)
    }
    fn tinh(&self, ghi: &GhiPhu, khung: &BoKhung, tt: &mut TuThe) -> Result<(), LoiPhu> {
        crate::ban_le_tinh::tinh_sua(ghi, khung, tt, false)
    }
}
