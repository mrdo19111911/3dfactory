//! Chạy luồng theo kế hoạch của `kiem`: tuần tự, có bộ nhớ đệm, lỗi nêu id bước.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use xuong_loi::{Buoc, KhoPlugin, Loi, Luong, YeuCau};

use crate::kiem::{gan_buoc, lap_ke_hoach, tim_xem, BuocKiem, Nguon};
use crate::nho::{self, DauVaoKhoa};
use crate::ten_tep::THU_MUC_NHAP;
use crate::the::{the_bien, LoiThe};
use crate::{BaoCao, KetQuaBuoc, TuyChon};

pub(crate) fn chay_luong(kho: &KhoPlugin, luong: &Luong, tc: &TuyChon) -> Result<BaoCao, Loi> {
    let kh = lap_ke_hoach(kho, luong)?;
    let mut bien = luong.bien.clone();
    bien.extend(tc.bien.clone());
    // Thế biến cho MỌI bước trước khi chạy bước nào, để thiếu biến thì báo ngay.
    let mut tham_so = Vec::with_capacity(luong.buoc.len());
    for b in &luong.buoc {
        tham_so.push(the_tham_so(b, &bien)?);
    }
    let goc_ra = tuyet_doi(&tc.thu_muc_ra)?;
    let goc_vao = tuyet_doi(&tc.thu_muc_goc)?;
    tao_thu_muc(&goc_ra)?;
    let tep_ra: Vec<BTreeMap<String, PathBuf>> =
        kh.buoc.iter().map(|k| k.ra.iter().map(|(c, t)| (c.clone(), goc_ra.join(t))).collect()).collect();

    let mut bc = BaoCao::default();
    for &i in &kh.thu_tu {
        let b = &luong.buoc[i];
        let viec = Viec { buoc: b, kiem: &kh.buoc[i], tham_so: &tham_so[i], tep_ra: &tep_ra, vi_tri: i, goc_ra: &goc_ra, goc_vao: &goc_vao };
        bc.buoc.push(chay_buoc(kho, &viec, tc.dung_nho).map_err(|e| gan_buoc(&b.id, e))?);
    }
    for x in &luong.xem {
        let (i, cong) = tim_xem(luong, &kh.buoc, x)?;
        bc.xem.push(tep_ra[i][cong].clone());
    }
    Ok(bc)
}

/// Mọi thứ cần để chạy một bước.
struct Viec<'a> {
    buoc: &'a Buoc,
    kiem: &'a BuocKiem,
    /// tham số của bước, đã thế biến
    tham_so: &'a BTreeMap<String, String>,
    /// file ra (tuyệt đối) của mọi bước, cùng thứ tự với `Luong::buoc`
    tep_ra: &'a [BTreeMap<String, PathBuf>],
    vi_tri: usize,
    goc_ra: &'a Path,
    goc_vao: &'a Path,
}

fn the_tham_so(b: &Buoc, bien: &BTreeMap<String, String>) -> Result<BTreeMap<String, String>, Loi> {
    let mut ra = BTreeMap::new();
    for (ten, gia_tri) in &b.tham_so {
        let moi = the_bien(gia_tri, bien).map_err(|e| {
            let t = match e {
                LoiThe::ThieuBien(v) => format!("tham số `{ten}` dùng biến `${{{v}}}` nhưng luồng không có biến `{v}`"),
                LoiThe::ThieuDong => format!("tham số `{ten}` có `${{` mà thiếu `}}` (viết `$${{` nếu muốn giữ nguyên văn)"),
            };
            gan_buoc(&b.id, Loi::YeuCauSai(t))
        })?;
        ra.insert(ten.clone(), moi);
    }
    Ok(ra)
}

/// Chạy một bước (hoặc lấy từ bộ nhớ đệm). Lỗi trả về CHƯA có tiền tố bước.
fn chay_buoc(kho: &KhoPlugin, v: &Viec, dung_nho: bool) -> Result<KetQuaBuoc, Loi> {
    let nhap = v.goc_ra.join(THU_MUC_NHAP).join(&v.buoc.id);
    tao_thu_muc(&nhap)?;
    let mut vao = BTreeMap::new();
    for (cong, nguon) in &v.kiem.vao {
        let tep = match nguon {
            Nguon::Buoc { buoc, cong } => v.tep_ra[*buoc][cong].clone(),
            Nguon::Tep(t) => v.goc_vao.join(t),
        };
        if !tep.is_file() {
            return Err(Loi::KhongThay(format!("file vào `{cong}` không có: {}", tep.display())));
        }
        vao.insert(cong.clone(), tep);
    }
    let ra = v.tep_ra[v.vi_tri].clone();
    for tep in ra.values() {
        if let Some(cha) = tep.parent() {
            tao_thu_muc(cha)?;
        }
    }
    // Khoá tính trên tham số ĐẦY ĐỦ (kể cả mặc định của lệnh), để đổi mặc định cũng làm bước chạy lại.
    let mut day_du = v.kiem.lenh.tham_so.clone();
    day_du.extend(v.tham_so.clone());
    let khoa = nho::tinh_khoa(&DauVaoKhoa { dung: &v.buoc.dung, tham_so: &day_du, vao: &vao, ten_ra: &v.kiem.ra })?;

    let mut kq = KetQuaBuoc { id: v.buoc.id.clone(), dung: v.buoc.dung.clone(), ra: ra.clone(), ..Default::default() };
    if dung_nho {
        if let Some(van_ban) = nho::doc_nho(&nhap, &khoa, &ra) {
            kq.van_ban = van_ban;
            kq.tu_nho = true;
            return Ok(kq);
        }
    }
    nho::bo_khoa(&nhap)?;
    let yc = YeuCau { vao, ra, tham_so: v.tham_so.clone(), thu_muc_lam_viec: nhap.clone() };
    let ket_qua = kho.chay(&v.buoc.dung, &yc)?;
    if let Some((cong, tep)) = yc.ra.iter().find(|(_, p)| !p.is_file()) {
        return Err(Loi::ChayLoi(format!("`{}` báo xong nhưng không ghi cổng ra `{cong}`: {}", v.buoc.dung, tep.display())));
    }
    nho::ghi_nho(&nhap, &khoa, &ket_qua.van_ban)?;
    kq.van_ban = ket_qua.van_ban;
    kq.thoi_gian_ms = ket_qua.thoi_gian_ms;
    Ok(kq)
}

fn tao_thu_muc(d: &Path) -> Result<(), Loi> {
    fs::create_dir_all(d).map_err(|e| Loi::Dia(format!("tạo thư mục {}: {e}", d.display())))
}

/// `YeuCau` đòi đường dẫn tuyệt đối: đường tương đối thì nối với thư mục hiện tại.
fn tuyet_doi(d: &Path) -> Result<PathBuf, Loi> {
    if d.is_absolute() {
        return Ok(d.to_path_buf());
    }
    let day = std::env::current_dir().map_err(|e| Loi::Dia(format!("không biết thư mục hiện tại: {e}")))?;
    Ok(day.join(d))
}
