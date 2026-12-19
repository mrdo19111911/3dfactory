//! Cổng da: chạy mọi tư thế chuẩn × mọi vùng khớp × mọi chỉ số → `KetQuaCong` (kèm chỉ số toàn cục).
//! Không có hàm Python tương ứng; thước một ô `do_o.rs` (+ `ban_kinh_vung.rs`) cùng định nghĩa với bản Python sinh
//! nền `xuong/vang_py/_sinh_da_do_nen_thuoc.py`. Ngưỡng theo TỪNG Ô: `nen_o::nguong_o` (N = nền Python của chính ô
//! đó, trái/phải riêng; P = bảng A theo tư thế); toàn cục: `nen_o::nguong_chung_o`. Mọi ngưỡng ĐO BẰNG MM (lồi/lõm,
//! lệch T/P, lệch cắt k) nhân tỉ lệ cỡ người s = `ban_kinh_vung::ti_le_co` (luật chung: nhân vật phóng 1,2× giữ kết
//! luận; Antonia s = 1 đúng từng bit) — `nguong::nhan_mm`, `nguong::nhan_mm_chung`.
//!
//! HỢP ĐỒNG `chay_cong(nv, gan, phu, cap)`:
//! - `gan` đã `chuan_bi(nv)` trên ĐÚNG `nv` truyền vào (cổng không cắt k, không chuẩn bị lại).
//! - `phu` rỗng = tắt xương phụ (truyền `nv` gốc). `phu` không rỗng ⇒ `nv` PHẢI ĐÃ có xương phụ
//!   (`xuong_phu::chuoi::them_chuoi`, ghi ở `ghi_chu`); thiếu → ghi "phu: …" vào `chung.truot` (cổng trượt), mỗi tư
//!   thế tính lại xương phụ bằng `chuoi::tinh_ghi`.
//! - Lưới nghỉ = `nv.dinh` (nút gạt = 0). Cắt k toàn cục (khi ngưỡng có `cat_k`) so LBS da cắt với LBS da đủ.
//! Muốn cổng tự cắt k (như nền đo ở `nen_o::NEN_K`): `chay_cong_k` với `CauHinhCong` (mặc định k = `NEN_K`).

pub mod ban_kinh_vung;
pub mod cat;
mod do_o;
pub mod gan_lat;
pub mod tam_cha;
pub mod vung_ke;
pub mod xuong_chu;

pub use do_o::{chuan_bi as chuan_bi_vung, dinh_xa_hon, do_o as do_mot_o, do_o_voi as do_mot_o_voi, VungDo};

use crate::doi_xung::{bang_doi, lech_trai_phai};
use crate::kieu::{CapCong, KetQuaCatK, KetQuaChung, KetQuaCong, KetQuaTuThe, NguongChung, VungKhop};
use crate::nen_o::{nguong_chung_o_voi, nguong_o_voi, v_than_dat, BoNen, NEN_K};
use crate::nguong::{kiem, nhan_mm, nhan_mm_chung};
use crate::the_tich::the_tich_kin;
use crate::the_tich_than::{tam_than_chinh, TI_LE_BO_MAC_DINH};
use crate::tu_the_chuan::{bo_17, TuTheChuan};
use xuong_kieu::kieu::*;
use xuong_phu::kieu::{GhiPhu, XuongPhu};

/// Dung sai ghép cặp đỉnh gương lúc nghỉ (m), như người kiểm (`ban_doi_xung`, tol 1e-5).
pub const DUNG_SAI_GUONG: f32 = 1e-5;

/// Dữ liệu chọn sẵn một lần cho cả bộ tư thế.
struct ChuanBi {
    tam_than: Vec<[u32; 3]>,
    v_than0: f64,
    doi: Vec<Option<u32>>,
    chon_doi: Vec<u32>,
    /// (k, da đã cắt, w bỏ khỏi hàng lớn nhất) khi ngưỡng có cắt k và nhân vật có da.
    cat: Option<(usize, Da, f32)>,
}

fn chuan_bi(nv: &NhanVat, da_du: Option<&Da>, ng: &NguongChung) -> ChuanBi {
    let tam_than = tam_than_chinh(nv, TI_LE_BO_MAC_DINH);
    let v_than0 = the_tich_kin(&nv.dinh, &tam_than);
    let doi = bang_doi(&nv.dinh, DUNG_SAI_GUONG);
    let chon_doi = (0..nv.dinh.len() as u32).filter(|&i| doi[i as usize].is_some() && nv.dinh[i as usize].x > 1e-4).collect();
    let cat = match (ng.cat_k, da_du) {
        (Some(k), Some(da)) => {
            let d = xuong_da::kieu::cat_k(da, &nv.khung, k).0;
            let w = cat::w_bo_max(da, &d);
            Some((k, d, w))
        }
        _ => None,
    };
    ChuanBi { tam_than, v_than0, doi, chon_doi, cat }
}

/// Bộ nhớ một tư thế.
#[derive(Default)]
struct Khung {
    the_gioi: Vec<Mat4>,
    ma_tran_da: Vec<Mat4>,
    dinh: Vec<Vec3>,
}

/// Đặt tư thế (+ xương phụ) và gắn da; lỗi xương phụ → Err(chuỗi).
fn dat_tu_the(nv: &NhanVat, gan: &dyn GanDa, ghi: &[GhiPhu], phu: &[Box<dyn XuongPhu>], t: &TuTheChuan, k: &mut Khung) -> Result<(), String> {
    let mut tt = t.tu_the.clone();
    if !ghi.is_empty() {
        xuong_phu::chuoi::tinh_ghi(&nv.khung, ghi, phu, &mut tt).map_err(|e| format!("phu {}: {e}", t.ten))?;
    }
    the_gioi(&nv.khung, &tt, &mut k.the_gioi);
    ma_tran_da(&nv.khung, &k.the_gioi, &mut k.ma_tran_da);
    k.dinh.clear();
    k.dinh.resize(nv.dinh.len(), Vec3::ZERO);
    gan.gan(&k.ma_tran_da, &nv.dinh, &mut k.dinh);
    Ok(())
}

/// Một tư thế như cổng dùng: (da đã gắn, ma trận thế giới, ma trận da). Xương phụ tính khi `phu` không rỗng và
/// `nv` có ghi xương phụ.
pub fn gan_tu_the(
    nv: &NhanVat,
    gan: &dyn GanDa,
    phu: &[Box<dyn XuongPhu>],
    t: &TuTheChuan,
) -> Result<(Vec<Vec3>, Vec<Mat4>, Vec<Mat4>), String> {
    let mut tr = Vec::new();
    let ghi = doc_ghi(nv, phu, &mut tr);
    let mut k = Khung::default();
    dat_tu_the(nv, gan, &ghi, phu, t, &mut k)?;
    Ok((k.dinh, k.the_gioi, k.ma_tran_da))
}

/// Đọc ghi xương phụ khi `phu` bật; lỗi/thiếu → thêm vào `truot`.
fn doc_ghi(nv: &NhanVat, phu: &[Box<dyn XuongPhu>], truot: &mut Vec<String>) -> Vec<GhiPhu> {
    if phu.is_empty() {
        return Vec::new();
    }
    match GhiPhu::doc_tu(nv) {
        Ok(g) if !g.is_empty() => g,
        Ok(_) => (truot.push("phu: nv chưa có xương phụ (gọi them_chuoi trước)".into()), Vec::new()).1,
        Err(e) => (truot.push(format!("phu: {e}")), Vec::new()).1,
    }
}

/// Cấu hình cổng. `k` = số xương/đỉnh cắt trước khi gắn da (0 = không cắt); mặc định = k mà nền N được đo
/// (`nen_o::NEN_K` = `xuong_da::cat_k::K_MAC_DINH` = 6, người dùng chốt). `nen` = bộ nền cấp N: mặc định v6
/// (đợt 13: xương phụ mặc định #14 + #18 + #16, `nam_tay`/`vai_150` mới; v5 = #14 + tư thế cũ); `v1()` = nền v4 cho nhân vật dựng bằng xương phụ cấu hình V1.
/// `lat_mot_o` (đợt 13, mặc định TẮT): mỗi tam giác lật chỉ tính cho MỘT ô của tư thế (`gan_lat`); tắt = đường cũ
/// từng bit (mỗi ô đếm mọi lật trong vùng của nó, một tam giác có thể bị tính ở nhiều ô). `dem_mot_o` (đợt 13 vòng 2,
/// mặc định TẮT): cùng luật cho xuyên, nếp, giãn2, bẹp. Luật gán: `gan_lat` + `xuong_chu`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CauHinhCong {
    pub k: usize,
    pub nen: BoNen,
    pub lat_mot_o: bool,
    pub dem_mot_o: bool,
}

impl Default for CauHinhCong {
    fn default() -> Self {
        CauHinhCong { k: NEN_K, nen: BoNen::V6, lat_mot_o: false, dem_mot_o: false }
    }
}

impl CauHinhCong {
    /// Cổng cho xương phụ cấu hình V1 (`them_chuoi` / `CauHinhPhu::V1`): k = 6, nền N v4.
    pub fn v1() -> Self {
        CauHinhCong { nen: BoNen::V4, ..Default::default() }
    }
}

/// Cổng có cắt k: cắt da `nv` còn `ch.k` xương/đỉnh (`xuong_da::cat_k`), dựng bộ gắn bằng `tao_gan` (phải
/// `chuan_bi` trên nhân vật được truyền) rồi chạy `chay_cong`. `nv` gốc (da đủ) dùng cho chỉ số cắt k toàn cục.
pub fn chay_cong_k(
    nv: &NhanVat,
    tao_gan: &dyn Fn(&NhanVat) -> Box<dyn GanDa>,
    phu: &[Box<dyn XuongPhu>],
    cap: CapCong,
    ch: &CauHinhCong,
) -> KetQuaCong {
    let nvk = cat::cat_nhan_vat(nv, ch.k);
    let gan = tao_gan(&nvk);
    chay(&nvk, nv.da.as_ref(), gan.as_ref(), phu, cap, ch.nen, gan_lat::chon(ch.lat_mot_o, ch.dem_mot_o))
}

/// `chuan_bi_vung` cho ô (tư thế `tu_the`, vùng `v`): ô thuộc tính `vung_ke` (`nen_o::O_VUNG_KE`, gốc nhẫn + gốc trỏ) bỏ đỉnh chuỗi kề.
/// MỌI đường đo một ô phải dùng hàm này (cổng dùng đúng nó) để cho cùng một số với `chay_cong_k`; `chuan_bi_vung` trần = thước cũ.
pub fn chuan_bi_vung_o(nv: &NhanVat, v: &VungKhop, tu_the: &str) -> VungDo {
    vung_ke::chuan_bi_ke(nv, v, tu_the)
}

/// Chạy cổng `cap` trên `nv` với bộ gắn da `gan` và các loại xương phụ `phu` (rỗng = tắt xương phụ). Xem hợp đồng
/// ở đầu file. Nền N = v6 (mặc định); bộ nền khác: `chay_cong_k` với `CauHinhCong::nen`.
pub fn chay_cong(nv: &NhanVat, gan: &dyn GanDa, phu: &[Box<dyn XuongPhu>], cap: CapCong) -> KetQuaCong {
    chay(nv, nv.da.as_ref(), gan, phu, cap, BoNen::V6, [false; 5])
}

/// Thân cổng; `da_du` = da đủ (chưa cắt) để đo chỉ số cắt k toàn cục; `mot` = chỉ số đếm một lần (`gan_lat::chon`).
fn chay(nv: &NhanVat, da_du: Option<&Da>, gan: &dyn GanDa, phu: &[Box<dyn XuongPhu>], cap: CapCong, bo_nen: BoNen, mot: gan_lat::Chon) -> KetQuaCong {
    let s = ban_kinh_vung::ti_le_co(&nv.dinh);
    let mut c = KetQuaChung { nguong: nhan_mm_chung(&nguong_chung_o_voi(bo_nen, cap), s), ..Default::default() };
    let mut kq = KetQuaCong { cap, ..Default::default() };
    let ghi = doc_ghi(nv, phu, &mut c.truot);
    let bo = match bo_17(nv) {
        Ok(b) => b,
        Err(e) => {
            c.truot.push(format!("tu_the: {e}"));
            kq.chung = c;
            return kq;
        }
    };
    let cb = chuan_bi(nv, da_du, &c.nguong);
    let chinh = if mot.contains(&true) { xuong_chu::bang_chinh(nv) } else { Vec::new() };
    let (mut k, mut x, mut y) = (Khung::default(), Vec::new(), Vec::new());
    let mut cat_lech = 0f32;
    let mut v_than_truot = false; // có tư thế vượt nền (riêng của tư thế nếu có, không thì nền chung) × 1,05
    for t in &bo {
        if let Err(e) = dat_tu_the(nv, gan, &ghi, phu, t, &mut k) {
            c.truot.push(e);
            continue;
        }
        let vds: Vec<VungDo> = t.vung.iter().map(|v| vung_ke::chuan_bi_ke(nv, v, &t.ten)).collect();
        let rieng = mot.contains(&true).then(|| gan_lat::dem_mot_o(nv, &chinh, &vds, &k.ma_tran_da, &k.dinh, mot));
        for (j, (v, vd)) in t.vung.iter().zip(&vds).enumerate() {
            let vrm = nv.khung.vrm_cua(v.xuong).map(|t| t.ten()).unwrap_or("");
            // thuộc tính ô: thước lồi/lõm theo cha CHỈ ở ô trong `nen_o::O_TAM_THEO_CHA` (hai ô vai 150°)
            let cha = crate::nen_o::la_tam_theo_cha(&t.ten, vrm);
            let mut cs = do_o::do_o_voi(nv, vd, &k.ma_tran_da, &k.the_gioi, &k.dinh, cha);
            if let Some(r) = &rieng {
                gan_lat::ghi_de(&mut cs, r[j], mot);
            }
            let ten = nv.khung.xuong.get(v.xuong).map(|x| x.ten.clone()).unwrap_or_default();
            let ng = nhan_mm(&nguong_o_voi(bo_nen, &t.ten, nv.khung.vrm_cua(v.xuong).map(|t| t.ten()).unwrap_or(""), cap), s);
            let truot = kiem(&cs, &ng);
            kq.o.push(KetQuaTuThe { tu_the: t.ten.clone(), vung: ten, chi_so: cs, nguong: ng.clone(), truot });
        }
        let dv = (the_tich_kin(&k.dinh, &cb.tam_than) / cb.v_than0.max(1e-30) - 1.0).abs() as f32;
        c.the_tich_than = c.the_tich_than.max(dv);
        v_than_truot |= !v_than_dat(bo_nen, cap, &t.ten, dv, c.nguong.the_tich_than);
        if t.doi_xung {
            c.lech_trai_phai_mm = c.lech_trai_phai_mm.max(lech_trai_phai(&k.dinh, &cb.doi, &cb.chon_doi) * 1000.0);
        }
        if let (Some((_, da_cat, _)), Some(da)) = (&cb.cat, da_du) {
            cat_lech = cat_lech.max(cat::lech_cat_mm(da, da_cat, &k.ma_tran_da, &nv.dinh, &mut x, &mut y));
        }
    }
    c.cat_k = cb.cat.as_ref().map(|(kk, _, w)| KetQuaCatK { k: *kk, w_cat_max: *w, lech_mm: cat_lech });
    kiem_chung(&mut c, v_than_truot);
    kq.lech_trai_phai_mm = c.lech_trai_phai_mm;
    kq.the_tich_than = c.the_tich_than;
    kq.dat = c.truot.is_empty() && kq.o.iter().all(|o| o.truot.is_empty());
    kq.chung = c;
    kq
}

/// Ghi tên các chỉ số toàn cục trượt ngưỡng vào `c.truot`.
fn kiem_chung(c: &mut KetQuaChung, v_than_truot: bool) {
    let ng = c.nguong.clone();
    let mut xet = |ten: &str, dat: Option<bool>| {
        if dat == Some(false) {
            c.truot.push(ten.to_string());
        }
    };
    xet("lech_trai_phai_mm", ng.lech_trai_phai_mm.map(|m| c.lech_trai_phai_mm <= m));
    xet("the_tich_than", ng.the_tich_than.map(|_| !v_than_truot));
    let ck = c.cat_k.clone();
    xet("cat_k_w_max", ng.cat_k_w_max.map(|m| ck.as_ref().is_some_and(|x| x.w_cat_max <= m)));
    xet("cat_k_lech_mm", ng.cat_k_lech_mm.map(|m| ck.as_ref().is_some_and(|x| x.lech_mm <= m)));
}
