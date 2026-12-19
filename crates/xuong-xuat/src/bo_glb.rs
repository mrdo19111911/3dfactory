//! Bộ xuất "glb" (Python: `xuat_glb.ghi_glb`): ráp cây nút, skin, da K, lưới, nút gạt, hoạt ảnh, vật liệu
//! qua `xuong_glb::BoDem`. Bố cục nút: 0..B−1 = xương, B = `goc_chung` (nếu nhiều gốc), cuối = nút lưới
//! (mesh 0, skin 0, ở gốc scene, không TRS). Scene không tên.
//!
//! Hàm ráp công khai dùng lại được (cho "vrm"/"web"): `rap::{PhanGlb, rap_phan, rap_glb}` (re-export ở đây).

#[path = "rap.rs"]
pub mod rap;
pub use rap::{rap_glb, rap_phan, DaRap, GlbRap, PhanGlb};

use crate::kieu::{
    AnhMa, BoXuat, GoiXuat, HinhXuat, HoatAnhXuat, KetQuaXuat, KieuKhop, LoiXuat, LuoiXuat, ThongKeXuat, TuyChonXuat,
};
use crate::{cat_da, cay_nut, hinh, hoat_anh, luoi, phap_tuyen, skin, vat_lieu};
use std::time::Instant;

/// Bộ xuất "glb", đuôi "glb".
#[derive(Clone, Copy, Debug, Default)]
pub struct BoXuatGlb;

impl BoXuat for BoXuatGlb {
    fn ten(&self) -> &'static str {
        "glb"
    }

    fn duoi(&self) -> &'static str {
        "glb"
    }

    /// XUAT-2.11 — Pass: khứ hồi ≤ 0,05 mm mọi khung, 8 ca ngẫu nhiên + người thật; thống kê trùng Python (trừ
    /// co_tep); Python `doc_glb` đọc được bản Dac; người thật 36k đỉnh ghi ≤ 300 ms.
    ///
    /// Thứ tự: cây nút → IBM → da K (`cat_da::dong_goi`, K = `tc.so_xuong_moi_dinh`) → pháp tuyến → lưới → nút gạt
    /// → hoạt ảnh → ảnh → ráp (`rap_glb`). Bỏ qua `goi.vrm`/`goi.bieu_cam`.
    fn xuat(&self, goi: &GoiXuat, tc: &TuyChonXuat) -> Result<KetQuaXuat, LoiXuat> {
        let bat_dau = Instant::now();
        let nv = goi.nhan_vat;
        let so_xuong = nv.khung.so_xuong();
        if so_xuong == 0 {
            return Err(LoiXuat::DauVaoSai("bộ khung không có xương nào".into()));
        }
        let cay = cay_nut::dung(&nv.khung, tc.bang_ten)?;
        let ibm = skin::ma_tran_gan_nguoc(&nv.khung);
        // Da K (nặng nhất) chạy luồng riêng song song với pháp tuyến → lưới → nút gạt → hoạt ảnh → ảnh; báo lỗi theo
        // đúng thứ tự tuần tự cũ (da trước).
        let (da, phan) = cat_da::dong_goi_song_song(nv.da.as_ref(), tc.so_xuong_moi_dinh, so_xuong, || chuan_bi(goi, tc));
        let da = da?;
        let (lu, hx, ha, anh) = phan?;
        let kq = rap_glb(&PhanGlb {
            ten: goi.ten,
            cay: &cay,
            ibm: &ibm,
            luoi: &lu,
            da: da.as_ref(),
            hinh: &hx,
            hoat_anh: &ha,
            vat_lieu: goi.vat_lieu,
            anh: &anh,
        })?;
        let mut canh_bao = Vec::new();
        let cat = da.as_ref().map_or(0.0, |d| d.cat_lon_nhat);
        if cat > 0.0 {
            canh_bao.push(format!("da bị cắt còn {} xương/đỉnh: phần trọng số bỏ lớn nhất {cat:.4}", da.as_ref().map_or(0, |d| d.k)));
        }
        for h in &ha {
            if !h.thong_ke.hinh_bo_qua.is_empty() {
                canh_bao.push(format!("chuyển động '{}': bỏ nút gạt lưới không có: {}", h.ten, h.thong_ke.hinh_bo_qua.join(", ")));
            }
        }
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
        Ok(KetQuaXuat { byte: kq.byte, thong_ke, canh_bao })
    }
}

/// Phần chuẩn bị không phụ thuộc da: pháp tuyến (tự tính nếu thiếu) → lưới → nút gạt → hoạt ảnh → ảnh.
fn chuan_bi(goi: &GoiXuat, tc: &TuyChonXuat) -> Result<(LuoiXuat, Vec<HinhXuat>, Vec<HoatAnhXuat>, Vec<AnhMa>), LoiXuat> {
    let nv = goi.nhan_vat;
    let phap = match &nv.phap {
        Some(p) => p.clone(),
        None => phap_tuyen::tinh(&nv.dinh, &nv.tam),
    };
    let lu = luoi::dung_lay(nv, phap)?;
    let hx = hinh::dung(&nv.hinh, nv.dinh.len(), tc.hinh)?;
    let ten_hinh = hinh::ten(&hx);
    let ha = goi.chuyen_dong.iter().map(|cd| hoat_anh::dung(&nv.khung, cd, &ten_hinh)).collect::<Result<Vec<_>, _>>()?;
    let anh = vat_lieu::chuan_bi_anh(goi.anh, tc.anh_canh_toi_da)?;
    Ok((lu, hx, ha, anh))
}
