//! Nối nguồn "nep" vào luật chọn đích (`thu`): dựng các nguồn (mỗi mức độ mạnh một nguồn "nepNN") + mặt nạ chép
//! riêng từng ô, và luật chặn thêm cho các ứng viên của chúng: |V thân − 1| không vượt ngưỡng chung của cổng ở cấp
//! `CauHinhNep::cap_v_than` (nguồn uốn đổi thể tích toàn thân mà luật theo ô không thấy). Tách khỏi `thu.rs`.

use super::CauHinhNep;
use crate::kieu::Vec3;
use crate::thu::{BoiCanh, Chuan};
use xuong_do_da::the_tich::the_tich_kin;

/// Mặt nạ thưa (đỉnh, trọng số).
pub(crate) type MatNa = Vec<(u32, f32)>;

/// Mặt nạ chép riêng của từng nguồn nep (theo ô) + dữ liệu chặn V thân. Rỗng khi cờ tắt.
#[derive(Default)]
pub(crate) struct Rieng {
    pub ds: Vec<(String, Vec<MatNa>)>,
    pub than: Vec<[u32; 3]>,
    pub v0: f64,
    pub tran: f64,
}

impl Rieng {
    /// Mặt nạ riêng theo ô của ứng viên tên `cach` (None = không phải nguồn nep).
    pub fn cua(&self, cach: &str) -> Option<&Vec<MatNa>> {
        self.ds.iter().find(|r| cach.split('+').next() == Some(r.0.as_str())).map(|r| &r.1)
    }

    /// Lưới `y` vượt max(ngưỡng |V thân − 1|, |V thân − 1| của lưới tắt).
    pub fn qua_v_than(&self, y: &[Vec3]) -> bool {
        (the_tich_kin(y, &self.than) / self.v0 - 1.0).abs() > self.tran
    }
}

/// Nguồn nep của tư thế `c` (tên, lưới) và `Rieng`. Không khớp nào có ô chồng → rỗng.
pub(crate) fn chuan_bi(bc: &BoiCanh, c: &Chuan, ch: &CauHinhNep) -> (Vec<(String, Vec<Vec3>)>, Rieng) {
    let (nv, t) = (bc.nv, c.t);
    let (mut nguon, mut rieng) = (Vec::new(), Rieng::default());
    for &muc in &ch.cac_muc {
        let Some(kq) = super::nguon_nep(nv, &t.vung, &c.d.m, &c.goc, ch, muc) else { continue };
        if std::env::var_os("XUONG_HS_GIO").is_some() {
            kq.khop.iter().for_each(|k| eprintln!("NEP {} muc {muc} xuong {} theta {:.0} r_chong {:.3} k {:.3}/{:.3} dinh {}", t.ten, k.xuong, k.theta_do, k.r_chong, k.k_con, k.k_than, k.mat_na.len()));
        }
        let mn = t.vung.iter().map(|v| kq.khop.iter().find(|k| k.xuong == v.xuong).map_or(Vec::new(), |k| k.mat_na.clone())).collect();
        let ten = format!("nep{:.0}", muc * 100.0);
        nguon.push((ten.clone(), kq.y));
        rieng.ds.push((ten, mn));
    }
    if !rieng.ds.is_empty() {
        rieng.than = xuong_do_da::the_tich_than::tam_than_chinh(nv, xuong_do_da::the_tich_than::TI_LE_BO_MAC_DINH);
        rieng.v0 = the_tich_kin(&nv.dinh, &rieng.than).max(1e-30);
        let tran = xuong_do_da::nen_o::nguong_chung_o(ch.cap_v_than).the_tich_than.map_or(f64::INFINITY, |x| x as f64);
        // không vượt ngưỡng, hoặc (lưới tắt đã vượt) không tệ hơn lưới tắt
        rieng.tran = tran.max((the_tich_kin(&c.goc, &rieng.than) / rieng.v0 - 1.0).abs());
    }
    (nguon, rieng)
}
