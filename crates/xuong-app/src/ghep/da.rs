//! GD-7.3 — Ghép tầng da qua trait lõi `GanDa`, bản cài THẬT của DA (`xuong_da::kieu::{GanLbs, GanDqs, GanCor}`).
//! - `Da` (đọc Than, Xuong): chọn cách gắn theo `DuAn::cai_dat.cach_gan` (đổi cách = MỘT lệnh
//!   `DatCachGanDa`, chỉ làm bẩn Da → Vai, GanDa, Ve) rồi `chuan_bi` (CoR: tính tâm
//!   xoay, chậm — chạy ở luồng nền nên UI không chờ). Cùng nhân vật + cùng cách → dùng lại bộ đã chuẩn bị.
//!   Chuyển tiếp nguyên `nhan_vat` cho GanDa.
//! - `GanDa` (đọc Than, Da, Mat, Dong): lưới nghỉ (Than; khác số đỉnh → lưới của nhân vật) + nút gạt (clip, rồi
//!   mặt/chỉnh tay đè theo tên) → `GanDa::gan` với ma trận da của tư thế (Dong; chưa có → tư thế nghỉ) → pháp
//!   tuyến → lưới vẽ (`dong = true`): một lưới, hoặc chia bộ phận theo `mat_mi::BO_PHAN` khi nguồn có `PhanMat`,
//!   hoặc theo `PhanTep::phan` khi thân mở từ GLB.
//! CHƯA nối: xương phụ nướng (DA-2.7, `xuong-phu`) — tầng Xuong chưa thêm xương phụ vào khung.
use crate::ghep::mat_mi::PhanMat;
use crate::ghep::phan_glb::PhanTep;
use crate::kieu::{DuAn, KetQuaTang, LoiApp, LuoiVe, MayTang, TangId};
use crate::kieu_ghep::{cach_gan_cua, CachGan, DuLieuTang, GanDaChung};
use std::sync::Arc;
use xuong_da::kieu::{GanCor, GanDqs, GanLbs};
use xuong_kieu::kieu::{phap_tuyen, GanDa, Mat4, NhanVat, Vec3};

fn loi(t: TangId, s: &str) -> LoiApp {
    LoiApp::Tang { tang: t, noi_dung: s.into() }
}

/// Bộ gắn da `cach` đã chuẩn bị cho `nv`.
pub fn chuan_bi(cach: CachGan, nv: &NhanVat) -> GanDaChung {
    fn lam<G: GanDa + Send + Sync + 'static>(mut g: G, nv: &NhanVat) -> Arc<dyn GanDa + Send + Sync> {
        g.chuan_bi(nv);
        Arc::new(g)
    }
    let bo = match cach {
        CachGan::Lbs => lam(GanLbs::default(), nv),
        CachGan::Dqs => lam(GanDqs::default(), nv),
        CachGan::Cor => lam(GanCor::default(), nv),
    };
    GanDaChung { cach, bo }
}

/// Tầng `TangId::Da`.
#[derive(Default)]
pub struct TangDa {
    /// (nhân vật đã chuẩn bị, bộ gắn) — dùng lại khi nhân vật (cùng Arc) và cách gắn không đổi.
    dem: Option<(Arc<NhanVat>, GanDaChung)>,
}

impl MayTang for TangDa {
    fn tang(&self) -> TangId {
        TangId::Da
    }

    fn tinh(&mut self, du_an: &DuAn, vao: &[&KetQuaTang]) -> Result<KetQuaTang, LoiApp> {
        let nv = vao.get(1).and_then(|k| k.du_lieu.nhan_vat.clone()).ok_or_else(|| loi(TangId::Da, "chưa có khung (tầng Xuong)"))?;
        let cach = cach_gan_cua(du_an);
        let gan = match &self.dem {
            Some((n, g)) if Arc::ptr_eq(n, &nv) && g.cach == cach => g.clone(),
            _ => chuan_bi(cach, &nv),
        };
        self.dem = Some((nv.clone(), gan.clone()));
        let du_lieu = DuLieuTang { nhan_vat: Some(nv), gan_da: Some(gan), ..Default::default() };
        Ok(KetQuaTang { tang: Some(TangId::Da), du_lieu, ..Default::default() })
    }
}

/// Trọng số nút gạt theo thứ tự `nv.hinh`: theo tư thế clip (nếu đủ), rồi đè bằng trọng số theo tên của tầng Mat.
pub fn trong_so_hinh(nv: &NhanVat, tu_the: Option<&[f32]>, theo_ten: &[(String, f32)]) -> Vec<f32> {
    let mut w = match tu_the {
        Some(h) if h.len() == nv.hinh.len() => h.to_vec(),
        _ => vec![0.0; nv.hinh.len()],
    };
    for (ten, v) in theo_ten {
        if let Some(i) = nv.vi_tri_hinh(ten) {
            w[i] = *v;
        }
    }
    w
}

/// Tầng `TangId::GanDa`.
#[derive(Default)]
pub struct TangGanDa {
    /// Chia bộ phận của nhân vật nguồn (`None` = một lưới thân).
    pub phan: Option<Arc<PhanMat>>,
    /// Các phần của thân mở từ GLB.
    pub tep: Option<Arc<PhanTep>>,
}

impl MayTang for TangGanDa {
    fn tang(&self) -> TangId {
        TangId::GanDa
    }

    fn tinh(&mut self, du_an: &DuAn, vao: &[&KetQuaTang]) -> Result<KetQuaTang, LoiApp> {
        let t = TangId::GanDa;
        let [than, da, mat, dong] = vao else { return Err(loi(t, "thiếu đầu vào (cần Than, Da, Mat, Dong)")) };
        let (Some(nv), Some(gan)) = (&da.du_lieu.nhan_vat, &da.du_lieu.gan_da) else {
            return Err(loi(t, "chưa có bộ gắn da (tầng Da)"));
        };
        let n = nv.dinh.len();
        let goc: &[Vec3] = match &than.du_lieu.dinh_nghi {
            Some(d) if d.len() == n => d,
            _ => &nv.dinh,
        };
        let w = trong_so_hinh(nv, dong.du_lieu.tu_the.as_ref().map(|t| t.hinh.as_slice()), mat.du_lieu.hinh_ten.as_deref().map_or(&[], |v| v));
        let mut dinh = goc.to_vec();
        for (h, &g) in nv.hinh.iter().zip(&w) {
            if g != 0.0 {
                for (&i, &d) in h.chi_so.iter().zip(&h.delta) {
                    if let Some(p) = dinh.get_mut(i as usize) {
                        *p += g * d;
                    }
                }
            }
        }
        let so_xuong = nv.khung.so_xuong();
        let don_vi;
        let mtd: &[Mat4] = match &dong.du_lieu.ma_tran_da {
            Some(m) if m.len() == so_xuong => m,
            _ => {
                don_vi = vec![Mat4::IDENTITY; so_xuong];
                &don_vi
            }
        };
        let mut ra = vec![Vec3::ZERO; n];
        gan.bo.gan(mtd, &dinh, &mut ra);
        let mut phap = Vec::new();
        phap_tuyen(&ra, &nv.tam, &mut phap);
        let phan_mat = self.phan.clone().filter(|p| p.uv.len() == n);
        let phan_tep = self.tep.clone().filter(|t| !t.phan.is_empty());
        let luoi = match (&phan_mat, &phan_tep) {
            (Some(p), _) => p.luoi_theo(ra.clone(), phap, du_an.ngoai_hinh.long_mu), // tắt → lưới lông mu rỗng, không gắn da/không tải
            (None, Some(t)) => t.luoi(&ra, &phap, nv.da.as_ref(), mtd),
            (None, None) => vec![LuoiVe { vi_tri: ra.clone(), phap, uv: nv.uv.clone().filter(|u| u.len() == n), tam: nv.tam.clone(), dong: true }],
        };
        let du_lieu = DuLieuTang { dinh_gan: Some(Arc::new(ra)), phan_mat, phan_tep, ..Default::default() };
        Ok(KetQuaTang { tang: Some(t), luoi, du_lieu, ..Default::default() })
    }
}
