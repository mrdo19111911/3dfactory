//! Chuỗi xương phụ (DA-2.7): thứ tự xoắn → bản lề → khớp cầu → ngón; tính 1 khung (trình xem) và nướng cả chuyển
//! động — chuyển phần ghép của `bo_xuong/_phu_nuong.py::nuong`: chép xương chính theo tên (xương phụ chỉ là lá nên
//! ma trận thế giới của xương chính không đổi), rồi xoắn, rồi sửa khớp (khớp cầu mà chi có xương xoắn vặn ngược:
//! chỉ theo phần LẮC).

use std::collections::HashSet;

use xuong_kieu::kieu::{BoKhung, ChuyenDong, LopXuong, NhanVat, Quat, TuThe, Vec3};

use crate::ban_le::BanLe;
use crate::khop_cau::KhopCau;
use crate::kieu::{GhiPhu, LoiPhu, XuongPhu};
use crate::ngon::Ngon;
use crate::xoan::Xoan;

/// Thứ tự loại khi thêm.
pub const THU_TU: [&str; 4] = ["xoan", "ban_le", "khop_cau", "ngon"];

/// Dựng một loại theo tên (tham số mặc định); tên lạ → None.
pub fn tao(loai: &str) -> Option<Box<dyn XuongPhu>> {
    match loai {
        "xoan" => Some(Box::new(Xoan::default())),
        "ban_le" => Some(Box::new(BanLe::default())),
        "khop_cau" => Some(Box::new(KhopCau::default())),
        "ngon" => Some(Box::new(Ngon::default())),
        _ => None,
    }
}

/// Cả 4 loại theo `THU_TU`. LƯU Ý: loại "ngon" (DA-2.10) là TUỲ CHỌN, `Ngon::default()` TẮT (trả 0 ghi) nên
/// cho cùng kết quả với `ba_loai()` (Antonia 174 xương, đáp án Python); vẫn cần có mặt để TÍNH ghi "ngon" nếu nhân
/// vật đã được thêm ngón (`ngon::them_vao`). Mọi phép so với đáp án Python phải dùng `ba_loai()`.
/// `them_chuoi(nv, &mac_dinh())` dựng cấu hình V1 (174 xương, nới tắt); xương phụ MẶC ĐỊNH (DA-5.2, #14, 206 xương)
/// là `cau_hinh::them_mac_dinh`. Danh sách này vẫn là bộ tính theo tư thế cho MỌI cấu hình.
pub fn mac_dinh() -> Vec<Box<dyn XuongPhu>> {
    THU_TU.iter().filter_map(|l| tao(l)).collect()
}

/// 3 loại đã có đáp án Python (xoắn → bản lề → khớp cầu), không có ngón.
pub fn ba_loai() -> Vec<Box<dyn XuongPhu>> {
    THU_TU[..3].iter().filter_map(|l| tao(l)).collect()
}

/// Thêm lần lượt từng loại với luật mặc định. Sau MỖI loại, ghi của nó được nối vào `ghi_chu` (như
/// `khung.meta["phu"]` của Python tích dần) để loại sau (đo bảng K, cờ chỉ-lắc khớp cầu) thấy xương phụ đã có.
/// `k_toi_da` như Python: bản lề mà sau nó còn khớp cầu thì KHÔNG cắt (`them_sua_khop(khop_cau=True)` chỉ cắt sau
/// khớp cầu); bước khác cắt theo tham số của chính nó.
pub fn them_chuoi(nv: &NhanVat, ds: &[Box<dyn XuongPhu>]) -> Result<NhanVat, LoiPhu> {
    let mut cur = nv.clone();
    for (i, x) in ds.iter().enumerate() {
        let luat = x.luat_mac_dinh(&cur.khung);
        let cau_sau = ds[i + 1..].iter().any(|y| y.loai() == "khop_cau");
        let (mut moi, ghi) =
            if x.loai() == "ban_le" && cau_sau { x.them_khong_cat(&cur, &luat)? } else { x.them(&cur, &luat)? };
        let cu = GhiPhu::doc_tu(&cur)?;
        let mut tat_ca = cu;
        tat_ca.extend(ghi);
        GhiPhu::ghi_vao(&tat_ca, &mut moi);
        cur = moi;
    }
    Ok(cur)
}

/// Tính mọi xương phụ đã ghi trong `nv_phu` cho tư thế `tt` (1 khung, xương chính đã đặt sẵn).
/// `tt` ngắn hơn khung (chỉ có xương chính) thì được nối thêm TRS nghỉ cho xương phụ.
pub fn tinh_khung(nv_phu: &NhanVat, ds: &[Box<dyn XuongPhu>], tt: &mut TuThe) -> Result<(), LoiPhu> {
    tinh_ghi(&nv_phu.khung, &GhiPhu::doc_tu(nv_phu)?, ds, tt)
}

/// Như `tinh_khung` nhưng nhận danh sách ghi đã đọc sẵn (`GhiPhu::doc_tu` một lần) — dùng mỗi khung hình.
pub fn tinh_ghi(khung: &BoKhung, ghi: &[GhiPhu], ds: &[Box<dyn XuongPhu>], tt: &mut TuThe) -> Result<(), LoiPhu> {
    for b in tt.cuc_bo.len()..khung.so_xuong() {
        tt.cuc_bo.push(crate::xoan_tinh::nghi_mot(khung, b));
    }
    for g in ghi {
        if let Some(x) = ds.iter().find(|x| x.loai() == g.loai) {
            x.tinh(g, khung, tt)?;
        }
    }
    Ok(())
}

/// Bộ xương gốc = `so` xương ĐẦU của `kp` (xương phụ luôn nối vào cuối).
pub fn khung_goc(kp: &BoKhung, so: usize) -> BoKhung {
    let so = so.min(kp.so_xuong());
    let vrm = kp.ten_vrm.iter().copied().filter(|(_, i)| *i < so).collect();
    let mut k = BoKhung::moi(kp.xuong[..so].to_vec(), vrm).unwrap_or_default();
    if let Some(ng) = &kp.nghich_gan {
        let _ = k.dat_nghich_gan(Some(ng[..so].to_vec()));
    }
    k
}

/// Kiểm giả định của nướng: `so` xương ĐẦU của `kp` đều là xương chính, mọi xương sau là xương phụ (Python tra theo
/// tên; Rust chép theo chỉ số nên khung gốc đổi thứ tự sẽ sai im lặng nếu không kiểm).
pub fn kiem_xuong_chinh_dau(kp: &BoKhung, so: usize) -> Result<(), LoiPhu> {
    if so > kp.so_xuong() {
        return Err(LoiPhu::GhiHong(format!("chuyển động có {so} xương, khung có phụ chỉ có {}", kp.so_xuong())));
    }
    match kp.xuong.iter().enumerate().find(|(i, x)| (x.lop == LopXuong::Chinh) != (*i < so)) {
        Some((i, x)) => Err(LoiPhu::GhiHong(format!(
            "xương chính phải đứng đầu: xương {i} '{}' lớp {:?} (bộ gốc {so} xương)", x.ten, x.lop))),
        None => Ok(()),
    }
}

/// Thông báo lỗi khi gặp ghi kẽ ngón (nướng chưa hỗ trợ kẽ — sẽ lệch im lặng nên bị chặn).
fn loi_ke(g: &GhiPhu) -> String {
    format!("nướng chưa hỗ trợ ghi kẽ ngón (xương '{}'): sẽ lệch im lặng; dùng tinh_ghi từng khung",
            g.ten.first().map_or("?", |s| s.as_str()))
}

/// Như `nuong_chuoi` nhưng trả `LoiPhu` (không panic) khi khung không thoả `kiem_xuong_chinh_dau`, ghi hỏng, hoặc có
/// ghi kẽ ngón (nướng chưa hỗ trợ kẽ). Đây là cổng nên dùng.
pub fn nuong_chuoi_kiem(nv_phu: &NhanVat, cd_goc: &ChuyenDong) -> Result<ChuyenDong, LoiPhu> {
    kiem_xuong_chinh_dau(&nv_phu.khung, cd_goc.so_xuong)?;
    let ghi = GhiPhu::doc_tu(nv_phu)?;
    if let Some(g) = ghi.iter().find(|g| crate::ngon::ke::la_ke(g)) {
        return Err(LoiPhu::Khac(loi_ke(g)));
    }
    Ok(nuong_loi(nv_phu, cd_goc, Some(ghi)))
}

/// Nướng "trần" (không `Result`): chuyển động của bộ xương gốc (`cd_goc.so_xuong` xương đầu của `nv_phu`) →
/// chuyển động cho `nv_phu`. Ghi hỏng hoặc khung không thoả `kiem_xuong_chinh_dau` thì chỉ chép xương chính (xương phụ
/// đứng nghỉ). Đợt 12: gặp ghi kẽ ngón (chỉ có khi bật ứng viên `GOC_KE`) thì PANIC thông báo rõ thay vì nướng lệch
/// im lặng; muốn lỗi có thể bắt thì dùng `nuong_chuoi_kiem`. Mọi ghi khác: kết quả giữ nguyên từng bit.
pub fn nuong_chuoi(nv_phu: &NhanVat, cd_goc: &ChuyenDong) -> ChuyenDong {
    let ghi = GhiPhu::doc_tu(nv_phu).ok();
    if let Some(g) = ghi.as_ref().and_then(|v| v.iter().find(|g| crate::ngon::ke::la_ke(g))) {
        panic!("nuong_chuoi (đợt 12): {}; gọi nuong_chuoi_kiem để nhận LoiPhu", loi_ke(g));
    }
    nuong_loi(nv_phu, cd_goc, ghi)
}

/// Lõi nướng; `ghi_doc` = kết quả đọc ghi (`None` nếu hỏng). Không kiểm kẽ (người gọi đã kiểm).
fn nuong_loi(nv_phu: &NhanVat, cd_goc: &ChuyenDong, ghi_doc: Option<Vec<GhiPhu>>) -> ChuyenDong {
    let kp = &nv_phu.khung;
    let (b, f) = (kp.so_xuong(), cd_goc.so_khung);
    let mut ra = ChuyenDong {
        ten: cd_goc.ten.clone(),
        fps: cd_goc.fps,
        so_khung: f,
        so_xuong: b,
        xoay: vec![Quat::IDENTITY; f * b],
        tinh_tien: vec![Vec3::ZERO; f * b],
        hinh: cd_goc.hinh.clone(),
        lap: cd_goc.lap,
        meta: cd_goc.meta.clone(),
    };
    ra.meta.insert("phu".into(), "true".into());
    let chung = b.min(cd_goc.so_xuong);
    for k in 0..f {
        let (o, oc) = (ra.o(k, 0), cd_goc.o(k, 0));
        ra.xoay[o..o + chung].copy_from_slice(&cd_goc.xoay[oc..oc + chung]);
        ra.tinh_tien[o..o + chung].copy_from_slice(&cd_goc.tinh_tien[oc..oc + chung]);
    }
    let Some(ghi) = ghi_doc else { return ra };
    if kiem_xuong_chinh_dau(kp, cd_goc.so_xuong).is_err() {
        return ra;
    }
    let kg = khung_goc(kp, cd_goc.so_xuong);
    for g in ghi.iter().filter(|g| g.loai == "xoan") {
        crate::xoan_tinh::nuong_xoan(g, &kg, kp, cd_goc, &mut ra);
    }
    let van_nguoc: HashSet<&str> =
        ghi.iter().filter(|g| g.loai == "xoan" && g.duoi.is_none()).map(|g| g.tren.as_str()).collect();
    for g in ghi.iter().filter(|g| g.loai != "xoan") {
        let chi_lac = g.loai == "khop_cau" && g.duoi.as_deref().is_some_and(|d| van_nguoc.contains(d));
        crate::ban_le_tinh::nuong_sua(g, &kg, kp, cd_goc, &mut ra, None, chi_lac);
    }
    ra
}
