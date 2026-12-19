//! XUAT-5.5 — bộ xuất "web" (`BoXuatWeb`, ten "web", duoi "glb"): ráp `nuong_mat` → `go_xuong_mat` → cắt K
//! → `rut_khoa` → `anh_nho`, rồi ghi GLB bằng các module của `xuong-xuat` / `xuong-glb`.
//! Pass (07 mục 5): K=8 phần cắt = 0 với người hiện tại; K=4 báo số và cảnh báo khi > 5 %; cỡ ≤ 6 MB không
//! ảnh, ≤ 15 MB có ảnh 2048; mở ở `viewer/xem_song.html` (K=4) và `xem_song_b.html` (K=8) 0 lỗi console; ≤ 1,5 s.

#[path = "bo_web_buoc.rs"]
mod bo_web_buoc;

use crate::anh_nho::thu_tat_ca;
use crate::kieu::{BoXuat, GoiXuat, KetQuaXuat, LoiXuat, ThongKeWeb, TuyChonWeb, TuyChonXuat};
use xuong_xuat::kieu::{KieuKhop, ThongKeXuat};
use bo_web_buoc::{hoat_anh_web, nuong_va_go};
use std::time::Instant;
use xuong_xuat::bo_glb::{rap_glb, PhanGlb};
use xuong_xuat::{cat_da, cay_nut, hinh, luoi, phap_tuyen, skin, vat_lieu};

/// Ngưỡng phần trọng số bị cắt (K=4) mà vượt thì thêm cảnh báo.
pub const NGUONG_CANH_BAO_CAT: f32 = 0.05;

/// Bộ xuất "web". `tc` quyết định K, ngưỡng nướng, sai số rút khoá, cạnh ảnh.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoXuatWeb {
    pub tc: TuyChonWeb,
}

impl BoXuatWeb {
    pub fn moi(tc: TuyChonWeb) -> Self {
        BoXuatWeb { tc }
    }
}

/// Xuất web đầy đủ, trả cả thống kê riêng của web.
/// - `goi.bieu_cam` = None → không nướng, không gỡ xương mặt (chỉ cắt K, rút khoá, thu ảnh).
/// - Từ `tc_xuat` chỉ dùng `hinh` và `bang_ten`; `so_xuong_moi_dinh` và `anh_canh_toi_da` lấy từ `tc` (web).
/// - `goi.vrm` bị bỏ qua (bản web là GLB thường).
pub fn xuat_web(goi: &GoiXuat, tc_xuat: &TuyChonXuat, tc: &TuyChonWeb) -> Result<(KetQuaXuat, ThongKeWeb), LoiXuat> {
    tc.kiem()?;
    let bat_dau = Instant::now();
    let w = nuong_va_go(goi.nhan_vat, goi.bieu_cam, tc.nguong_delta_m)?;
    let nv = &w.nv;
    let so_xuong = nv.khung.so_xuong();
    if so_xuong == 0 {
        return Err(LoiXuat::DauVaoSai("bộ khung không có xương nào".into()));
    }
    let cay = cay_nut::dung(&nv.khung, tc_xuat.bang_ten)?;
    let ibm = skin::ma_tran_gan_nguoc(&nv.khung);
    // Da K chạy luồng riêng song song với phần còn lại; lỗi báo theo thứ tự tuần tự cũ (da trước).
    let (da, phan) = cat_da::dong_goi_song_song(nv.da.as_ref(), tc.k, so_xuong, || {
        let phap = match &nv.phap {
            Some(p) => p.clone(),
            None => phap_tuyen::tinh(&nv.dinh, &nv.tam),
        };
        let lu = luoi::dung_lay(nv, phap)?;
        let hx = hinh::dung(&nv.hinh, nv.dinh.len(), tc_xuat.hinh)?;
        let hw = hoat_anh_web(goi, &w, &hinh::ten(&hx), tc)?;
        let (anh, so_anh_thu, cb_anh) = thu_tat_ca(goi.anh, tc.anh_canh_toi_da)?;
        let anh_ma = vat_lieu::chuan_bi_anh(&anh, tc.anh_canh_toi_da)?;
        Ok::<_, LoiXuat>((lu, hx, hw, so_anh_thu, cb_anh, anh_ma))
    });
    let da = da?;
    let (lu, hx, hw, so_anh_thu, cb_anh, anh_ma) = phan?;
    let ha = &hw.ha;
    let kq = rap_glb(&PhanGlb {
        ten: goi.ten,
        cay: &cay,
        ibm: &ibm,
        luoi: &lu,
        da: da.as_ref(),
        hinh: &hx,
        hoat_anh: ha,
        vat_lieu: goi.vat_lieu,
        anh: &anh_ma,
    })?;
    let (cat, so_cat) = da.as_ref().map_or((0.0, 0), |d| (d.cat_lon_nhat, so_dinh_cat(nv.da.as_ref(), tc.k)));
    let mut canh_bao = hw.canh_bao.clone();
    canh_bao.extend(cb_anh);
    if cat > NGUONG_CANH_BAO_CAT {
        canh_bao.push(format!("cắt K = {}: phần trọng số bỏ lớn nhất {cat:.4} (> 5 %), {so_cat} đỉnh bị cắt", tc.k));
    }
    let thong_ke_web = ThongKeWeb {
        k: tc.k,
        so_xuong_go: w.so_xuong_go,
        so_hinh_nuong: w.so_hinh_nuong,
        phan_cat: cat,
        so_dinh_bi_cat: so_cat,
        so_khoa_truoc: hw.khoa_truoc,
        so_khoa_sau: hw.khoa_sau,
        so_anh_thu,
        rut_luoi_lech_mm: hw.lech_mm,
        rut_nguong_goc_do: hw.nguong_goc_do,
        rut_nguong_mm: hw.nguong_mm,
    };
    let thong_ke = ThongKeXuat {
        so_nut: kq.so_nut,
        so_xuong: so_xuong as u32,
        so_dinh: nv.dinh.len() as u32,
        so_tam: nv.tam.len() as u32,
        so_hinh: hx.len() as u32,
        so_hoat_anh: ha.len() as u32,
        so_khung: ha.iter().map(|h| h.thong_ke.so_khung).sum(),
        hoat_anh: ha.iter().map(|h| h.thong_ke.clone()).collect(),
        co_tep: kq.byte.len() as u64,
        trong_so_cat_lon_nhat: cat,
        kieu_khop: if so_xuong > 255 { KieuKhop::U16 } else { KieuKhop::U8 },
        bo_qua: Vec::new(),
        mili_giay: bat_dau.elapsed().as_secs_f64() * 1000.0,
    };
    Ok((KetQuaXuat { byte: kq.byte, thong_ke, canh_bao }, thong_ke_web))
}

/// Số đỉnh có ô da bị cắt khi giữ `k` xương (đỉnh có > k ô trọng số dương).
fn so_dinh_cat(da: Option<&xuong_kieu::kieu::Da>, k: u8) -> u32 {
    let Some(d) = da else { return 0 };
    d.con_tro.windows(2).filter(|c| (c[1] - c[0]) as usize > k as usize).count() as u32
}

impl BoXuat for BoXuatWeb {
    fn ten(&self) -> &'static str {
        "web"
    }
    fn duoi(&self) -> &'static str {
        "glb"
    }
    /// = `xuat_web(goi, tc, &self.tc)`, bỏ `ThongKeWeb` (tóm tắt đưa vào `canh_bao` nếu cần).
    fn xuat(&self, goi: &GoiXuat, tc: &TuyChonXuat) -> Result<KetQuaXuat, LoiXuat> {
        xuat_web(goi, tc, &self.tc).map(|(kq, _)| kq)
    }
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn qua_box_dyn() {
        let bo: Box<dyn BoXuat> = Box::new(BoXuatWeb::moi(TuyChonWeb { k: 8, ..Default::default() }));
        assert_eq!((bo.ten(), bo.duoi()), ("web", "glb"));
    }

    #[test]
    fn tuy_chon_mac_dinh() {
        let tc = TuyChonWeb::default();
        assert_eq!((tc.k, tc.anh_canh_toi_da), (4, 2048));
        assert!(tc.kiem().is_ok());
        assert!(TuyChonWeb { k: 6, ..tc }.kiem().is_err());
        assert!(TuyChonWeb { anh_canh_toi_da: 0, ..tc }.kiem().is_err());
    }
}
