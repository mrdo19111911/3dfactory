//! Nạp lưới tóc từ NhanVat (do xuong-glb đọc GLB) + căn vào đầu thân đích — mục TOC-3.1.
//!
//! Nguồn tóc CHỈ là 2 tệp đã chốt `NGUON_TOC_DA_CHOT` (zHairezt, CC-BY-4.0 — bắt buộc ghi công, xem
//! `NguonToc::ghi_cong`). Crate này không đọc tệp: nơi gọi đọc GLB bằng `xuong_glb::kieu::doc_tep` rồi đưa
//! `NhanVat` vào đây. Hai tệp đó CHỈ có tóc (bộ đọc gán mọi nhóm `LoaiBe::Da`) → dùng `tu_nhom(nv, |_| true)`.
//! Đơn vị/vị trí trong tệp không tin được → căn thô theo hộp bao đầu (`can_theo_hop_dau`), căn tinh đồng
//! dạng vào đầu THẬT (`can_dau::can_tinh`), rồi `day_khoi_da` chỉ xử lý phần dư — gộp ở `can_vao_than`.

use crate::can_dau::{can_tinh, KetQuaCan, ThamSoCan};
use crate::do_can::{day_va_do, DoCan};
use crate::hop_dau::cau_trong_toc;
use crate::kieu::{KetQuaToc, LuoiToc, Mat4, NguonToc, NhanVat, TruongKc, Vec3, NGUON_TOC_DA_CHOT};
use crate::toc_the_kieu::TocThe;
use xuong_kieu::kieu::{LoaiBe, NhomLuoi};

/// Lấy phần tóc của nhân vật: mọi nhóm `NhomLuoi` có `loai == LoaiBe::Toc` (theo `nhom_hieu_luc`), đỉnh
/// đánh số lại liền nhau theo thứ tự xuất hiện, `vat_lieu[t]` = `vat_lieu` của nhóm. Không có tóc → rỗng.
pub fn tu_nhan_vat(nv: &NhanVat) -> LuoiToc {
    tu_nhom(nv, |g| g.loai == LoaiBe::Toc)
}

/// Như `tu_nhan_vat` nhưng chọn nhóm bằng `chon` (tệp chỉ có tóc: `|_| true`). Tam giác trỏ ngoài bị bỏ.
pub fn tu_nhom(nv: &NhanVat, chon: impl Fn(&NhomLuoi) -> bool) -> LuoiToc {
    tu_nhom_goc(nv, chon).0
}

/// Như `tu_nhom` nhưng giữ uv và pháp tuyến của tệp (cùng thứ tự đỉnh). Tệp không có → rỗng.
pub fn the_tu_nhom(nv: &NhanVat, chon: impl Fn(&NhomLuoi) -> bool) -> TocThe {
    let (luoi, goc) = tu_nhom_goc(nv, chon);
    let n = nv.dinh.len();
    let uv = nv.uv.as_ref().filter(|u| u.len() == n).map_or(Vec::new(), |u| goc.iter().map(|&i| u[i as usize]).collect());
    let phap = nv.phap.as_ref().filter(|u| u.len() == n).map_or(Vec::new(), |u| goc.iter().map(|&i| u[i as usize]).collect());
    TocThe { luoi: luoi.into(), uv, phap }
}

/// `tu_nhom` + chỉ số đỉnh gốc (trong `nv`) của từng đỉnh mới.
fn tu_nhom_goc(nv: &NhanVat, chon: impl Fn(&NhomLuoi) -> bool) -> (LuoiToc, Vec<u32>) {
    let mut moi = vec![u32::MAX; nv.dinh.len()];
    let mut goc = Vec::new();
    let mut kq = LuoiToc::default();
    for g in nv.nhom_hieu_luc().iter().filter(|g| chon(g)) {
        let cuoi = (g.tam.end as usize).min(nv.tam.len());
        for f in &nv.tam[(g.tam.start as usize).min(cuoi)..cuoi] {
            if f.iter().any(|&i| i as usize >= nv.dinh.len()) {
                continue;
            }
            let f2 = f.map(|i| {
                if moi[i as usize] == u32::MAX {
                    moi[i as usize] = kq.dinh.len() as u32;
                    kq.dinh.push(nv.dinh[i as usize]);
                    goc.push(i);
                }
                moi[i as usize]
            });
            kq.tam.push(f2);
            kq.vat_lieu.push(g.vat_lieu);
        }
    }
    (kq, goc)
}

/// Nguồn đã chốt ứng với tên/đường dẫn tệp (so phần tên tệp, không phân biệt hoa thường); khác → None
/// (nơi gọi PHẢI từ chối: không dùng tóc từ GLB nào khác).
pub fn nguon_da_chot(duong: &str) -> Option<&'static NguonToc> {
    let ten = |s: &str| s.rsplit(['/', '\\']).next().unwrap_or(s).to_lowercase();
    let t = ten(duong);
    NGUON_TOC_DA_CHOT.iter().find(|n| ten(n.tep) == t)
}

/// Biến đổi tương tự (xoay + dời + tỉ lệ đều, Umeyama, tính f64) đưa `nguon[i]` gần `dich[i]` nhất theo bình
/// phương tối thiểu. Cần ≥ 3 cặp không thẳng hàng; ít hơn → chỉ dời (1–2 cặp) hoặc đơn vị (0 cặp).
/// (Cài bằng quaternion của Horn — cùng nghiệm với Umeyama, xem `tuong_tu`.)
pub fn bien_doi_tuong_tu(nguon: &[Vec3], dich: &[Vec3]) -> Mat4 {
    crate::tuong_tu::tuong_tu(nguon, dich)
}

/// Áp ma trận lên mọi đỉnh (tam giác, vật liệu giữ nguyên).
pub fn ap_ma_tran(t: &LuoiToc, m: Mat4) -> LuoiToc {
    LuoiToc { dinh: t.dinh.iter().map(|&p| m.transform_point3(p)).collect(), ..t.clone() }
}

/// Căn lưới tóc theo các mốc CÙNG TÊN có ở cả hai danh sách (`bien_doi_tuong_tu`), trả (lưới đã căn,
/// ma trận đã áp).
pub fn can_theo_moc(t: &LuoiToc, moc_nguon: &[(String, Vec3)], moc_dich: &[(String, Vec3)]) -> (LuoiToc, Mat4) {
    let (mut a, mut b) = (Vec::new(), Vec::new());
    for (ten, p) in moc_nguon {
        if let Some((_, q)) = moc_dich.iter().find(|(t2, _)| t2 == ten) {
            a.push(*p);
            b.push(*q);
        }
    }
    let m = bien_doi_tuong_tu(&a, &b);
    (ap_ma_tran(t, m), m)
}

/// Căn theo hộp bao đầu (không xoay; cả hai ở hệ glTF y lên, mặt +z): mặt cầu trong của tóc
/// (`hop_dau::cau_trong_toc`, tâm c, bán kính r) → mặt cầu đầu đích bán kính r_d = ¼(Δx + Δz) của
/// `hop_dau_dich`, tâm (giữa x, max y − r_d, giữa z). Tỉ lệ đều r_d / r. Trả (lưới đã căn, ma trận).
pub fn can_theo_hop_dau(t: &LuoiToc, hop_dau_dich: (Vec3, Vec3)) -> (LuoiToc, Mat4) {
    let (c, r) = cau_trong_toc(t);
    let (lo, hi) = hop_dau_dich;
    let r_d = 0.25 * ((hi.x - lo.x) + (hi.z - lo.z));
    let c_d = Vec3::new(0.5 * (lo.x + hi.x), hi.y - r_d, 0.5 * (lo.z + hi.z));
    if !(r > 0.0) || !(r_d > 0.0) {
        let m = Mat4::from_translation(c_d - c);
        return (ap_ma_tran(t, m), m);
    }
    let m = Mat4::from_translation(c_d) * Mat4::from_scale(Vec3::splat(r_d / r)) * Mat4::from_translation(-c);
    (ap_ma_tran(t, m), m)
}

/// Căn đầy đủ vào thân THẬT: thô theo hộp đầu (`can_theo_hop_dau`) → tinh bằng phép đồng dạng vào trường kc
/// `da` của thân (`can_dau::can_tinh`) → đẩy phần dư ra ≥ `toi_thieu` (`do_can::day_va_do`). Trả (lưới đã
/// căn + đẩy, ma trận đồng dạng tổng, kết quả căn tinh, số đo trước/sau đẩy).
pub fn can_vao_than(t: &LuoiToc, hop_dau_dich: (Vec3, Vec3), da: &dyn TruongKc, toi_thieu: f32, ts: &ThamSoCan) -> (LuoiToc, Mat4, KetQuaCan, DoCan) {
    let (tho, m0) = can_theo_hop_dau(t, hop_dau_dich);
    let kq = can_tinh(&tho, da, ts);
    let mut toc = ap_ma_tran(&tho, kq.ma_tran);
    let so = day_va_do(&mut toc.dinh, da, toi_thieu);
    (toc, kq.ma_tran * m0, kq, so)
}

/// Đẩy mọi đỉnh có kc có dấu tới da `< toi_thieu` ra theo pháp tuyến tới `toi_thieu` (≤ 4 lượt đo lại, vì
/// pháp tuyến bên trong lưới chỉ gần đúng). kc NaN → giữ nguyên đỉnh. Trả số đỉnh đã đẩy.
pub fn day_khoi_da(dinh: &mut [Vec3], da: &dyn TruongKc, toi_thieu: f32) -> usize {
    let mut da_day = vec![false; dinh.len()];
    let mut can: Vec<usize> = (0..dinh.len()).collect();
    for _ in 0..4 {
        let mut con = Vec::new();
        for &i in &can {
            let (d, n) = da.kc(dinh[i]);
            if d < toi_thieu && n.is_finite() && n != Vec3::ZERO {
                dinh[i] += n * (toi_thieu - d);
                da_day[i] = true;
                con.push(i);
            }
        }
        if con.is_empty() {
            break;
        }
        can = con;
    }
    da_day.iter().filter(|&&x| x).count()
}

/// Kết quả `toc_co_xuong`: lưới tóc đã căn + đẩy vào đầu thân (đỉnh/tam giác khớp `ket_qua.da`) và phần xương/da/lò xo.
#[derive(Clone, Debug)]
pub struct TocCoXuong {
    pub luoi: LuoiToc,
    pub ket_qua: KetQuaToc,
}

/// GHÉP một lệnh: tóc thô (`tu_nhom(nv_toc, |_| true)`) → `can_vao_than` (hộp đầu `hop_dau`, đẩy ≥ 1 mm,
/// `ThamSoCan::default`) → `them_xuong`. Giống hệt cách ghép của test `day_toc_that`.
pub fn toc_co_xuong(tho: &LuoiToc, nv: &NhanVat, hop_dau: (Vec3, Vec3), cac_tu_the: &[crate::kieu::TuThe]) -> Result<TocCoXuong, String> {
    let kc = xuong_va_cham::kc_hop::KcHop::moi(&nv.dinh, &nv.tam, 1e-6);
    let (luoi, ..) = can_vao_than(tho, hop_dau, &kc, 1e-3, &ThamSoCan::default());
    them_xuong(luoi, nv, cac_tu_the)
}

/// Tóc ĐÃ nằm đúng trên đầu `nv` (đã căn, hoặc kiểu sinh) → `dung_toc` (`cau_hinh_toc_that`) → `nhuong_tu_the` nếu
/// `cac_tu_the` không rỗng (bộ tư thế thử làm collider nhường; app không có thì đưa `&[]`).
pub fn them_xuong(luoi: LuoiToc, nv: &NhanVat, cac_tu_the: &[crate::kieu::TuThe]) -> Result<TocCoXuong, String> {
    let da = nv.da.as_ref().ok_or("thân không có da")?;
    let than = crate::kieu::ThanToc { dinh: &nv.dinh, tam: &nv.tam, khung: &nv.khung, da, moc: &[] };
    let mut ket_qua = crate::dung_toc::dung_toc(&luoi, &than, &crate::va_cham_toc::cau_hinh_toc_that());
    if !cac_tu_the.is_empty() {
        crate::nhuong_tu_the::nhuong_tu_the(&mut ket_qua, &nv.khung, cac_tu_the, crate::va_cham_toc::HO_GOC);
    }
    Ok(TocCoXuong { luoi, ket_qua })
}
