//! MAT-6.1 — khớp bảng lái theo L3: tìm tư thế xương (dời + xoay, 6 bậc/xương) mà LBS của mặt gốc sát hình L3 nhất.
//!
//! Luồng: `dich_cua_nut` (núm → hình đích từ công thức `cong_thuc_goc`) → `chon_xuong` (xương nào được dời) →
//! `khop_hinh` (Levenberg–Marquardt, xem `giai_khop`) → `bang_tu_khop` (dòng bảng lái). Bản theo vùng: `khop_vung`;
//! nhiều hình song song + ép gương cặp L/R: `nhieu`.
//! Độ phức tạp mỗi núm: chọn xương O(nnz(da)); mỗi vòng O(N·(6k)²) + O((6B)³/3), N đỉnh dư, k ≤ 8, B xương chọn.

use crate::bai_khop::{delta_day, dung_bai, kiem_vao, Bai, TuThe};
use crate::giai_khop::giai;
use crate::guong::Guong;
use crate::kieu::{BangLai, Hinh, KhopXuong, LoiMat, NutArkit, Trs, TuyChonKhop, VaoKhop, Vec3};
use xuong_mat::cong_thuc::{cong_thuc_goc, CongThuc};

/// Các núm có công thức thuần hình L3 (đích của MAT-6.1), theo thứ tự ARKit.
pub fn nut_co_l3() -> Vec<NutArkit> {
    NutArkit::tat_ca().filter(|&n| matches!(cong_thuc_goc(n), Some(CongThuc::Hinh(_)))).collect()
}

/// Hình đích của núm ở giá trị 1 = Σ hệ số × hình L3 theo công thức (vd mouthPucker = NarrowLeft + NarrowRight).
/// Núm không có công thức hình, hoặc thiếu hình L3 cần → `Err`.
pub fn dich_cua_nut(nut: NutArkit, l3: &[Hinh]) -> Result<Hinh, LoiMat> {
    let Some(CongThuc::Hinh(ds)) = cong_thuc_goc(nut) else {
        return Err(LoiMat::ThieuDuLieu(format!("{} không có công thức hình L3", nut.ten())));
    };
    let mut dich = Hinh { ten: nut.ten().to_string(), chi_so: Vec::new(), delta: Vec::new() };
    for (ten, he_so) in &ds {
        let h = l3.iter().find(|h| &h.ten == ten).ok_or_else(|| LoiMat::ThieuDuLieu(format!("hình L3 {ten}")))?;
        dich.chi_so.extend_from_slice(&h.chi_so);
        dich.delta.extend(h.delta.iter().map(|d| *d * *he_so as f32));
    }
    Ok(dich)
}

/// Mặt nạ xương được dời cho hình `dich`, hai bước: (1) xương `duoc_doi` có phần trọng số rơi vào vùng đích
/// ≥ `tc.ty_le_chon` × tổng trọng số của nó (xương rộng như `head` bị loại nên không kéo cả đầu); (2) đỉnh dời nhiều
/// (≥ `tc.ty_le_chu` × max) mà chưa nghe xương nào được chọn thì thêm xương chủ (trọng số lớn nhất) của nó — không
/// thì đỉnh ấy đứng yên (vd môi dưới chỉ nghe một xương phủ rộng).
pub fn chon_xuong(vao: &VaoKhop, dich: &Hinh, tc: &TuyChonKhop) -> Result<Vec<bool>, LoiMat> {
    kiem_vao(vao, dich)?;
    let (d, ho_tro) = delta_day(vao.nen.len(), dich, tc.ty_le_ho_tro);
    let (mut trong, mut tong) = (vec![0.0f64; vao.dau.len()], vec![0.0f64; vao.dau.len()]);
    for (i, &h) in ho_tro.iter().enumerate() {
        let (xs, ws) = vao.da.hang(i);
        for (&x, &w) in xs.iter().zip(ws) {
            tong[x as usize] += w.abs() as f64;
            if h {
                trong[x as usize] += w.abs() as f64;
            }
        }
    }
    let nguong = tc.ty_le_chon as f64;
    let mut chon: Vec<bool> = (0..vao.dau.len()).map(|b| vao.duoc_doi[b] && trong[b] > 0.0 && trong[b] >= nguong * tong[b]).collect();
    let lon = d.iter().map(|v| v.length()).fold(0.0, f64::max);
    for i in (0..d.len()).filter(|&i| lon > 0.0 && d[i].length() >= tc.ty_le_chu as f64 * lon) {
        let (xs, ws) = vao.da.hang(i);
        if xs.iter().any(|&x| chon[x as usize]) {
            continue;
        }
        let duoc = xs.iter().zip(ws).filter(|(&x, _)| vao.duoc_doi[x as usize]);
        if let Some((&x, _)) = duoc.max_by(|a, b| a.1.total_cmp(b.1)) {
            chon[x as usize] = true;
        }
    }
    Ok(chon)
}

/// Bài khớp của hình `dich` với mặt nạ xương `chon` (độ dài = số xương; xương không `duoc_doi` bị bỏ qua).
fn chuan_bi(vao: &VaoKhop, dich: &Hinh, chon: &[bool], tc: &TuyChonKhop) -> Result<Bai, LoiMat> {
    kiem_vao(vao, dich)?;
    if chon.len() != vao.dau.len() {
        return Err(LoiMat::KichThuoc { vat: "mặt nạ xương chọn".into(), can: vao.dau.len(), co: chon.len() });
    }
    let chon: Vec<bool> = chon.iter().zip(vao.duoc_doi).map(|(a, b)| *a && *b).collect();
    let (d, ho_tro) = delta_day(vao.nen.len(), dich, tc.ty_le_ho_tro);
    Ok(dung_bai(vao, &d, &ho_tro, &chon, tc.nang_ngoai))
}

/// Đóng gói tư thế `tt` của bài thành kết quả (kèm sai số tự báo).
fn ket_qua(bai: &Bai, tt: &TuThe, so_vong: usize, lat_guong: bool) -> KhopXuong {
    let s = bai.sai_so(tt);
    let xuong = (0..bai.xuong.len())
        .map(|o| (bai.xuong[o], Trs { t: tt.t[o].as_vec3(), r: tt.r[o].as_quat().normalize(), s: Vec3::ONE }))
        .collect();
    KhopXuong { xuong, so_vong, rms_mm: s.rms, max_mm: s.max, rms_moi_mm: s.rms_moi, ro_mm: s.ro, so_dinh_ro: s.so_ro, lat_guong }
}

/// Khớp hình `dich` bằng các xương `chon` (độ dài = số xương; xương không `duoc_doi` bị bỏ qua).
pub fn khop_hinh(vao: &VaoKhop, dich: &Hinh, chon: &[bool], tc: &TuyChonKhop) -> Result<KhopXuong, LoiMat> {
    let mut bai = chuan_bi(vao, dich, chon, tc)?;
    let (tt, so_vong) = giai(&mut bai, tc)?;
    Ok(ket_qua(&bai, &tt, so_vong, false))
}

/// Nghiệm của `dich` bằng cách lật gương nghiệm `nguon` của núm đối bên (không giải); xương thiếu gương → `Ok(None)`.
/// Sai số tự báo đo trên chính `dich`.
pub fn khop_lat(vao: &VaoKhop, dich: &Hinh, nguon: &KhopXuong, g: &Guong, tc: &TuyChonKhop) -> Result<Option<KhopXuong>, LoiMat> {
    let Some(ds) = g.lat(nguon, vao) else { return Ok(None) };
    let mut chon = vec![false; vao.dau.len()];
    ds.iter().for_each(|&(b, _)| chon[b as usize] = true);
    let bai = chuan_bi(vao, dich, &chon, tc)?;
    let mut tt = TuThe::don_vi(bai.xuong.len());
    for (o, b) in bai.xuong.iter().enumerate() {
        if let Some((_, trs)) = ds.iter().find(|x| x.0 == *b) {
            (tt.t[o], tt.r[o]) = (trs.t.as_dvec3(), trs.r.as_dquat());
        }
    }
    Ok(Some(ket_qua(&bai, &tt, 0, true)))
}

/// Dòng bảng lái của núm từ kết quả khớp (bỏ xương gần như đứng yên: |t| < 1 µm và góc < 1e-5 rad).
pub fn bang_tu_khop(nut: NutArkit, k: &KhopXuong) -> Result<BangLai, LoiMat> {
    let mut bang = BangLai::default();
    for &(b, trs) in &k.xuong {
        let b16 = u16::try_from(b).map_err(|_| LoiMat::Khac(format!("chỉ số xương {b} vượt u16")))?;
        if trs.t.length() >= 1e-6 || trs.r.to_axis_angle().1.abs() >= 1e-5 {
            bang.dong.push((nut, b16, trs));
        }
    }
    Ok(bang)
}

#[cfg(test)]
mod thu {
    use super::*;

    #[test]
    fn hai_muoi_bon_nut_co_l3() {
        let ds = nut_co_l3();
        assert_eq!(ds.len(), 24, "{:?}", ds.iter().map(|n| n.ten()).collect::<Vec<_>>());
        assert!(ds.contains(&NutArkit::MouthPucker) && ds.contains(&NutArkit::BrowInnerUp));
        assert!(!ds.contains(&NutArkit::JawOpen));
    }

    #[test]
    fn dich_ghep_hai_hinh_va_bao_thieu() {
        let h = |t: &str, i: u32| Hinh { ten: t.into(), chi_so: vec![i], delta: vec![Vec3::X] };
        let l3 = [h("NarrowLeft", 1), h("NarrowRight", 2)];
        let d = dich_cua_nut(NutArkit::MouthPucker, &l3).unwrap();
        assert_eq!(d.chi_so, vec![1, 2]);
        assert!(dich_cua_nut(NutArkit::MouthSmileLeft, &l3).is_err());
        assert!(dich_cua_nut(NutArkit::JawOpen, &l3).is_err());
    }
}
