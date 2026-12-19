//! Dữ liệu GIẢ của miền xương phụ (hệ glTF): ống chân `ong_thu`, vai `vai_gia`, háng `hang_gia`, bàn tay 15 đốt
//! `ban_tay_gia`. Tính bằng f64 (`Gia64`, trùng bản Python ≤ 1e-9) rồi ép f32 thành `NhanVat`.
//!
//! Chuyển từ (md5 lúc chuyển, 2026-12-10 — đổi md5 thì chạy lại `xuong/vang_py/sinh_da_gia.py` và `tests/gia.rs`):
//! - `bo_xuong/_phu_ong.py`       ce8bb81ffb746affff37ec2b3daed83a  (ong_thu, tu_the)
//! - `bo_xuong/_phu_khop_gia.py`  164a6e8f5a96d79e0f3b3822dd38578b  (ong_khop, _da_chuoi, vai_gia, hang_gia)
//! - `bo_xuong/_dong_gia.py`      d9755a1164c09923bad238ddfeef00ab  (điểm khung tay + _ds_ngon: 15 đốt/tay)
//! - `bo_xuong/dong_hoc.py`       dd866b3dc6e1290d06920f9be2d32160  (khung_xuong_tu_dau_duoi)
//! - `bo_xuong/kieu.py`           a03822b269879b51eeb53636ebf14deb  (BoKhung, Da: argsort(−w), trọng số f32)
//!
//! Python KHÔNG có lưới bàn tay: `_dong_gia` chỉ có khung (roll ngẫu nhiên). `ban_tay_gia` lấy đúng điểm khung đó
//! (roll mặc định của `khung_xuong_tu_dau_duoi`) và tự dựng lưới ống quanh mỗi ngón (xem `gia_tay.rs`).

use glam::{DMat4, DVec3};
use xuong_kieu::kieu::{BoKhung, Da, LopXuong, NhanVat, TenVrm, Xuong};

use crate::gia_toan::{doi_truc_diem, doi_truc_ma_tran};

pub use crate::gia_khop::{hang_gia, hang_gia_f64, vai_gia, vai_gia_f64};
pub use crate::gia_ong::{ong_thu, ong_thu_f64, ong_thu_voi, tu_the_gia, ThamSoOng};
pub use crate::gia_tay::{ban_tay_gia, ban_tay_gia_f64};

/// Bộ giả ở f64, HỆ glTF. Da dạng bảng K cột (như Python): hàng xếp giảm dần ỔN ĐỊNH, ô thừa trọng số 0.
#[derive(Clone, Debug, PartialEq)]
pub struct Gia64 {
    /// Tên nguồn (như `meta["nguon"]` của Python), vd "ong_thu".
    pub nguon: String,
    pub dinh: Vec<DVec3>,
    pub tam: Vec<[u32; 3]>,
    pub ten: Vec<String>,
    pub cha: Vec<Option<usize>>,
    pub nghi: Vec<DMat4>,
    pub dai: Vec<f64>,
    pub ten_vrm: Vec<(TenVrm, usize)>,
    /// Số cột da.
    pub k: usize,
    /// N·k chỉ số xương.
    pub chi_so: Vec<u32>,
    /// N·k trọng số.
    pub trong_so: Vec<f64>,
}

/// Đầu vào hệ PYTHON cho `Gia64::tu_py`.
pub struct GiaPy<'a> {
    pub nguon: &'a str,
    pub dinh: Vec<DVec3>,
    pub tam: Vec<[u32; 3]>,
    pub ten: &'a [&'a str],
    pub cha: &'a [i32],
    pub nghi: Vec<DMat4>,
    pub dai: Vec<f64>,
    /// (tên VRM, tên xương).
    pub vrm: &'a [(&'a str, &'a str)],
    pub k: usize,
    /// N·k xương của từng cột, và N·k trọng số (CHƯA xếp).
    pub cot: Vec<u32>,
    pub w: Vec<f64>,
}

impl Gia64 {
    /// Đổi trục sang glTF và xếp mỗi hàng da giảm dần ổn định (như `np.argsort(−w)` với K nhỏ).
    pub fn tu_py(g: GiaPy<'_>) -> Gia64 {
        let ten: Vec<String> = g.ten.iter().map(|s| s.to_string()).collect();
        let ten_vrm = g
            .vrm
            .iter()
            .map(|(v, x)| {
                let t = TenVrm::tu_ten(v).expect("tên VRM giả hợp lệ");
                (t, ten.iter().position(|y| y == x).expect("xương VRM giả có trong khung"))
            })
            .collect();
        let (mut chi_so, mut trong_so) = (Vec::with_capacity(g.w.len()), Vec::with_capacity(g.w.len()));
        for (c, w) in g.cot.chunks(g.k).zip(g.w.chunks(g.k)) {
            let mut thu_tu: Vec<usize> = (0..g.k).collect();
            // sort_by ổn định; partial_cmp coi −0 = +0 như numpy (total_cmp thì không).
            thu_tu.sort_by(|&a, &b| (-w[a]).partial_cmp(&-w[b]).unwrap_or(std::cmp::Ordering::Equal));
            chi_so.extend(thu_tu.iter().map(|&j| c[j]));
            trong_so.extend(thu_tu.iter().map(|&j| w[j]));
        }
        Gia64 {
            nguon: g.nguon.to_string(),
            dinh: g.dinh.into_iter().map(doi_truc_diem).collect(),
            tam: g.tam,
            ten,
            cha: g.cha.iter().map(|&c| (c >= 0).then_some(c as usize)).collect(),
            nghi: g.nghi.into_iter().map(doi_truc_ma_tran).collect(),
            dai: g.dai,
            ten_vrm,
            k: g.k,
            chi_so,
            trong_so,
        }
    }

    /// Ép f32 thành `NhanVat`: da CSR bỏ ô trọng số (f32) = 0, giữ thứ tự giảm dần; ghi_chu["nguon"].
    pub fn thanh_nhan_vat(&self) -> NhanVat {
        let xuong = (0..self.ten.len())
            .map(|i| Xuong {
                ten: self.ten[i].clone(),
                cha: self.cha[i],
                nghi: self.nghi[i].as_mat4(),
                dai: self.dai[i] as f32,
                lop: LopXuong::Chinh,
            })
            .collect();
        let khung = BoKhung::moi(xuong, self.ten_vrm.clone()).expect("khung giả hợp lệ");
        let mut da = Da { con_tro: vec![0], xuong: Vec::new(), trong_so: Vec::new() };
        for (c, w) in self.chi_so.chunks(self.k).zip(self.trong_so.chunks(self.k)) {
            for (&x, &t) in c.iter().zip(w) {
                if t as f32 > 0.0 {
                    da.xuong.push(x);
                    da.trong_so.push(t as f32);
                }
            }
            da.con_tro.push(da.xuong.len() as u32);
        }
        let mut nv = NhanVat {
            ten: self.nguon.clone(),
            dinh: self.dinh.iter().map(|p| p.as_vec3()).collect(),
            tam: self.tam.clone(),
            khung,
            da: Some(da),
            ..Default::default()
        };
        nv.ghi_chu.insert("nguon".into(), self.nguon.clone());
        nv
    }
}
