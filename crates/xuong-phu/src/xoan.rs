//! Xương XOẮN (chữa "giấy gói kẹo") — chuyển từ `bo_xuong/phu.py::them_xoan` (DA-2.4): `so_doan` xương con của
//! `tren`, cùng hướng, nối đuôi dọc `tren`; trọng số của `tren` chia cho hai nút kề theo toạ độ dọc trục
//! (`trong_so::mu` trên so_doan + 1 nút), nên góc vặn tăng đều từ đầu tới đuôi.
//! - `duoi` có (vd bàn tay): nút 0 thuộc `tren`, nút 1..n thuộc xương xoắn, hệ số h = k/n (rải góc vặn của `duoi`).
//! - `duoi` = None: nút 0..n−1 thuộc xương xoắn, nút cuối thuộc `tren`, h = −(1 − k/n) (vặn ngược phần của chính
//!   `tren` để da sát gốc chi không xoay theo).

use std::collections::HashSet;

use xuong_kieu::kieu::{BoKhung, LopXuong, Mat4, NhanVat, TuThe};

use crate::kieu::{GhiPhu, LoiPhu, LuatPhu, XuongPhu};
use crate::trong_so::{bo_ba_thanh_da, da_bo_ba, mu, noi_xuong, thay_cot, xuong_phu_con};

/// Loại xương xoắn. Mặc định như Python: 3 đoạn, không trần số xương/đỉnh.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Xoan {
    pub so_doan: usize,
    pub k_toi_da: Option<usize>,
}

impl Default for Xoan {
    fn default() -> Self {
        Xoan { so_doan: 3, k_toi_da: None }
    }
}

/// Xương mới của một luật (gom lại rồi nối một lần).
#[derive(Default)]
struct Moi {
    ten: Vec<String>,
    cha: Vec<usize>,
    nghi: Vec<Mat4>,
    dai: Vec<f32>,
}

fn vi_tri(kh: &BoKhung, ten: &str) -> Result<usize, LoiPhu> {
    kh.vi_tri(ten).ok_or_else(|| LoiPhu::KhongCoXuong(ten.to_string()))
}

/// Kiểm luật: đúng loại, mỗi xương một luật, xương có trong khung, chưa có xương xoắn.
fn kiem_luat(kh: &BoKhung, ds: &[LuatPhu]) -> Result<(), LoiPhu> {
    let mut da_co = HashSet::new();
    for l in ds {
        if l.loai != "xoan" {
            return Err(LoiPhu::Khac(format!("them_xoan: luật loại '{}' (cần 'xoan')", l.loai)));
        }
        if !da_co.insert(l.tren.as_str()) {
            return Err(LoiPhu::LuatTrung(l.tren.clone()));
        }
        let i = vi_tri(kh, &l.tren)?;
        if let Some(d) = &l.duoi {
            vi_tri(kh, d)?;
        }
        if !xuong_phu_con(kh, i, LopXuong::Xoan).is_empty() {
            return Err(LoiPhu::DaCoXuongPhu(l.tren.clone()));
        }
    }
    Ok(())
}

/// `them_xoan(nv, ds, so_doan, k_toi_da)` của Python. Lưới nghỉ giữ nguyên; xương mới nối vào cuối.
pub fn them_xoan(nv: &NhanVat, ds: &[LuatPhu], so_doan: usize, k_toi_da: Option<usize>)
                 -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
    let kh = &nv.khung;
    let da = nv.da.as_ref().ok_or(LoiPhu::ThieuDa)?;
    if so_doan == 0 {
        return Err(LoiPhu::Khac("them_xoan: so_doan phải ≥ 1".into()));
    }
    kiem_luat(kh, ds)?;
    let (mut bb, mut moi, mut ghi) = (da_bo_ba(da), Moi::default(), Vec::with_capacity(ds.len()));
    let n = so_doan as f64;
    for l in ds {
        let i = vi_tri(kh, &l.tren)?;
        let m0 = kh.xuong[i].nghi.as_dmat4();
        let (truc, goc, dai) = (m0.y_axis.truncate(), m0.w_axis.truncate(), kh.xuong[i].dai as f64);
        let dau = (kh.so_xuong() + moi.ten.len()) as u32;
        let cac_moi: Vec<u32> = (0..so_doan as u32).map(|k| dau + k).collect();
        for k in 0..so_doan {
            let mut m = m0;
            m.w_axis = (goc + truc * dai * k as f64 / n).extend(1.0);
            moi.ten.push(format!("{}_xoan{}", l.tren, k + 1));
            moi.cha.push(i);
            moi.nghi.push(m.as_mat4());
            moi.dai.push((dai / n) as f32);
        }
        let nut: Vec<f64> = (1..=so_doan).map(|k| k as f64 / n).collect();
        let (chu, he_so): (Vec<u32>, Vec<f64>) = match l.duoi {
            None => {
                let mut c = cac_moi.clone();
                c.push(i as u32);
                (c, nut.iter().map(|&x| -(1.0 - (x - 1.0 / n))).collect())
            }
            Some(_) => (std::iter::once(i as u32).chain(cac_moi.iter().copied()).collect(), nut),
        };
        let t: Vec<f64> = nv.dinh.iter().map(|p| (p.as_dvec3() - goc).dot(truc) / dai).collect();
        bb = thay_cot(&bb, i as u32, &chu, &mu(&t, so_doan + 1));
        ghi.push(GhiPhu {
            loai: "xoan".into(),
            tren: l.tren.clone(),
            duoi: l.duoi.clone(),
            ten: moi.ten[moi.ten.len() - so_doan..].to_vec(),
            he_so: he_so.iter().map(|&h| h as f32).collect(),
            ..Default::default()
        });
    }
    let khung = noi_xuong(kh, &moi.ten, &moi.cha, &moi.nghi, &moi.dai, LopXuong::Xoan)?;
    let da = bo_ba_thanh_da(&bb, nv.dinh.len(), k_toi_da);
    Ok((NhanVat { khung, da: Some(da), ..nv.clone() }, ghi))
}

impl XuongPhu for Xoan {
    fn loai(&self) -> &'static str {
        "xoan"
    }
    fn luat_mac_dinh(&self, khung: &BoKhung) -> Vec<LuatPhu> {
        crate::luat::luat_xoan_mac_dinh(khung)
    }
    fn them(&self, nv: &NhanVat, luat: &[LuatPhu]) -> Result<(NhanVat, Vec<GhiPhu>), LoiPhu> {
        them_xoan(nv, luat, self.so_doan, self.k_toi_da)
    }
    fn tinh(&self, ghi: &GhiPhu, khung: &BoKhung, tt: &mut TuThe) -> Result<(), LoiPhu> {
        crate::xoan_tinh::tinh_xoan(ghi, khung, tt)
    }
}
