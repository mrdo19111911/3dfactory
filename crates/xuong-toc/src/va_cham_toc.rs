//! Chọn collider đầu/cổ/ngực/vai/cánh tay trên + tham số lò xo theo độ sâu — mục TOC-3.6.
//!
//! Collider: `xuong_va_cham::suy_luoi::suy_tu_luoi` (bao ≥ 90 % da, lồi ≤ 10 mm) trên các xương
//! `XUONG_VA_CHAM`, ở tư thế nghỉ. Hình được phép lồi ra ngoài da tới ~1 cm, nên đầu xương gốc của chuỗi
//! (sát da đầu) có thể bị NUỐT → mặt cầu l0 quanh nó nằm trọn trong collider → ca "bất khả" của
//! `va_cham_khop_d` (chỉ báo cờ); và đuôi khớp lúc nghỉ nằm trong hình → tóc bị đẩy lệch khỏi dáng gốc
//! ngay ở tư thế nghỉ, đỉnh lưới lệch trục cắt vào da. Vì vậy `dung_toc` làm tư thế nghỉ KHÔNG va chạm:
//! `nhuong_goc` co bán kính đúng những hình chứa một điểm khớp tóc (đầu/đuôi xương) cho tới khi mọi điểm
//! cách mặt hình ≥ `HO_GOC`, rồi `gioi_han_r_cham` cắt r_cham từng khớp ≤ khoảng hở lúc nghỉ.
//! Số hình mỗi khớp phải thử được giảm lúc bước bằng pha rộng (`xuong_lo_xo::buoc_loc`: tầm với Σ l0 tính
//! từ gốc chuỗi), không phải ở đây: nhóm giữ theo xương để XUAT ghi colliderGroups đúng nghĩa.

use crate::kieu::{BoVaCham, ChuoiLoXo, KhopLoXo, Mat4, TenVrm, ThamSoLoXoToc, ThanToc, Vec3, Xuong};
use xuong_kieu::kieu::HinhVaCham;
use xuong_va_cham::suy_luoi::suy_tu_luoi;
use xuong_va_cham::the_gioi::{hinh_ra_the_gioi, kc_hinh, ra_the_gioi, ti_le_xuong};

/// Các xương thân được suy collider cho tóc (theo tên VRM). Chest để đuôi tóc dài không lọt vào lưng/ngực.
pub const XUONG_VA_CHAM: [TenVrm; 8] = [
    TenVrm::Head,
    TenVrm::Neck,
    TenVrm::UpperChest,
    TenVrm::Chest,
    TenVrm::LeftShoulder,
    TenVrm::RightShoulder,
    TenVrm::LeftUpperArm,
    TenVrm::RightUpperArm,
];

/// Khoảng hở tối thiểu (m) giữa mọi điểm khớp tóc lúc nghỉ (đầu + đuôi xương) và mặt mọi collider sau
/// `nhuong_goc` ở `dung_toc`: tư thế nghỉ KHÔNG va chạm → tóc không bị đẩy lệch khỏi hình dáng gốc.
pub const HO_GOC: f32 = 0.001;

/// Tham số lò xo đề xuất cho tóc THẬT (đo trên thân A + 2 tệp tóc đã chốt, TOC-3.6): KHÔNG trọng
/// lực. Tóc thật ôm sát da đầu/vai; va chạm chỉ xét đuôi khớp nên mọi độ võng do trọng lực đều làm đỉnh lưới
/// lệch trục xương cắt vào da (luc_trong 0,02–0,05 → 40–165 đỉnh xuyên > 3 mm ngay ở chữ A/T). r_cham bị
/// `gioi_han_r_cham` cắt theo khoảng hở lúc nghỉ. Cứng 2: đi bộ thì ngọn tóc dài nảy ≤ 2,5 cm; cứng 1 nảy 7 cm, chùm trước bay khỏi ngực.
pub const THAM_SO_TOC: ThamSoLoXoToc = ThamSoLoXoToc {
    cung: [2.0, 2.0],
    can: [0.5, 0.5],
    luc_trong: [0.0, 0.0],
    r_cham: [0.01, 0.015],
    huong_trong: Vec3::NEG_Y,
};

/// Cấu hình dựng tóc thật đề xuất: 40 cụm × 8 đốt (= cỡ chuẩn TOC-2.7; 80 cụm giảm xuyên ~30 % nhưng gấp đôi ms/khung), `THAM_SO_TOC`.
pub fn cau_hinh_toc_that() -> crate::kieu::CauHinhToc {
    crate::kieu::CauHinhToc { so_cum: 40, so_dot: 8, lo_xo: THAM_SO_TOC, ..Default::default() }
}

/// Ma trận xương → thế giới lúc nghỉ (`khung.xuong[i].nghi`).
pub fn ma_tran_nghi(than: &ThanToc) -> Vec<Mat4> {
    than.khung.xuong.iter().map(|x| x.nghi).collect()
}

/// Collider tóc của thân (tư thế nghỉ, hệ xương): `suy_tu_luoi` trên `XUONG_VA_CHAM` (xương thiếu bỏ qua).
/// Nhóm: một nhóm mỗi xương, tên = tên xương, theo thứ tự `XUONG_VA_CHAM`.
pub fn chon_va_cham(than: &ThanToc) -> BoVaCham {
    let mt = ma_tran_nghi(than);
    let ten: Vec<&str> = XUONG_VA_CHAM.iter().map(|t| t.ten()).collect();
    suy_tu_luoi(than.khung, &mt, than.dinh, than.tam, than.da, &ten)
}

/// Co bán kính các hình (hệ xương, `mt` = ma trận xương → thế giới của tư thế mà `goc` được cho) sao cho
/// mọi điểm `goc` cách mặt mọi hình ≥ `ho` (m). Hình mà gốc nằm gần lõi hơn `ho` co về bán kính 0 (lõi
/// trần — vẫn hợp lệ trong VRMC_springBone). Trả số hình đã co. Tất định (thứ tự hình rồi thứ tự gốc).
pub fn nhuong_goc(bo: &mut BoVaCham, mt: &[Mat4], goc: &[Vec3], ho: f32) -> u32 {
    let mut so = 0;
    for h in bo.hinh.iter_mut() {
        let xuong = match h {
            HinhVaCham::Cau(c) => c.xuong,
            HinhVaCham::VienNang(v) => v.xuong,
        } as usize;
        let Some(m) = mt.get(xuong) else { continue };
        let s = ti_le_xuong(m);
        if !(s > 0.0) {
            continue;
        }
        let tg = hinh_ra_the_gioi(h, m);
        let r_tg = match tg {
            HinhVaCham::Cau(c) => c.r,
            HinhVaCham::VienNang(v) => v.r,
        };
        // kc tới lõi = kc tới mặt + r; bán kính mới (thế giới) = min(r, kc_lõi − ho).
        let r_moi = goc.iter().fold(r_tg, |r, &g| r.min(kc_hinh(g, &tg).0 + r_tg - ho)).max(0.0);
        if r_moi < r_tg {
            so += 1;
            match h {
                HinhVaCham::Cau(c) => c.r = r_moi / s,
                HinhVaCham::VienNang(v) => v.r = r_moi / s,
            }
        }
    }
    so
}

/// Tham số một khớp ở tỉ lệ độ sâu `ti_le` ∈ [0, 1] (0 = chân, 1 = ngọn; ngoài miền/NaN kẹp về 0): nội suy
/// tuyến tính `ts`, rồi kẹp miền VRMC_springBone 1.0 (`xuat_lo_xo::kep_mien`).
pub fn tham_so_khop(xuong: usize, ti_le: f32, ts: &ThamSoLoXoToc) -> KhopLoXo {
    let t = if ti_le.is_nan() { 0.0 } else { ti_le.clamp(0.0, 1.0) };
    let noi = |a: [f32; 2]| if t <= 0.0 { a[0] } else if t >= 1.0 { a[1] } else { a[0] + (a[1] - a[0]) * t };
    let k = KhopLoXo {
        xuong,
        r_cham: noi(ts.r_cham),
        cung: noi(ts.cung),
        luc_trong: noi(ts.luc_trong),
        huong_trong: ts.huong_trong,
        can: noi(ts.can),
    };
    crate::xuat_lo_xo::kep_mien(&k)
}

/// Mỗi chuỗi xương (chỉ số gộp) → một `ChuoiLoXo`: khớp k có `ti_le = k / (N−1)` (N = 1 → 0), nhóm va
/// chạm = `nhom` (chỉ số vào `BoVaCham::nhom`), `tam = None`. Chuỗi rỗng bị bỏ.
pub fn gan_lo_xo(chuoi: &[Vec<usize>], ts: &ThamSoLoXoToc, nhom: &[u32]) -> Vec<ChuoiLoXo> {
    chuoi
        .iter()
        .filter(|c| !c.is_empty())
        .map(|c| {
            let n = c.len();
            let khop = c
                .iter()
                .enumerate()
                .map(|(k, &x)| tham_so_khop(x, if n > 1 { k as f32 / (n - 1) as f32 } else { 0.0 }, ts))
                .collect();
            ChuoiLoXo { khop, nhom_va_cham: nhom.to_vec(), tam: None }
        })
        .collect()
}

/// Điểm khớp lúc nghỉ của mọi chuỗi: với chuỗi i, `(đầu xương khớp 0, [đuôi khớp k])` — đuôi khớp k = đầu
/// khớp k+1, khớp cuối = đầu + trục Y · dai. `xuong_moi` đánh số từ `so_xuong_than` (như `dung_chuoi`).
pub fn diem_nghi(xuong_moi: &[Xuong], chuoi: &[Vec<usize>], so_xuong_than: usize) -> Vec<(Vec3, Vec<Vec3>)> {
    let dau = |b: usize| xuong_moi[b - so_xuong_than].nghi.w_axis.truncate();
    chuoi
        .iter()
        .filter(|c| !c.is_empty())
        .map(|c| {
            let duoi = (0..c.len())
                .map(|k| match c.get(k + 1) {
                    Some(&b) => dau(b),
                    None => {
                        let x = &xuong_moi[c[k] - so_xuong_than];
                        x.nghi.w_axis.truncate() + x.nghi.y_axis.truncate() * x.dai
                    }
                })
                .collect();
            (dau(c[0]), duoi)
        })
        .collect()
}

/// Giới hạn `r_cham` từng khớp để ĐOẠN xương lúc nghỉ (mẫu `ban_kinh_luoi::MAU`) không chạm collider:
/// r ≤ min kc(điểm mẫu, hợp các hình) − `ho`
/// (≥ 0). Giữ "độ cao" lớp tóc trên mặt collider như lúc nghỉ thay cho một bán kính chung. `chuoi[i]` ứng
/// với `diem[i]` (cùng thứ tự `gan_lo_xo`). Trả số khớp bị giảm.
pub fn gioi_han_r_cham(chuoi: &mut [ChuoiLoXo], diem: &[(Vec3, Vec<Vec3>)], bo: &BoVaCham, mt: &[Mat4], ho: f32) -> u32 {
    let vc = ra_the_gioi(bo, mt);
    let mut so = 0;
    for (c, d) in chuoi.iter_mut().zip(diem) {
        for (j, k) in c.khop.iter_mut().enumerate().take(d.1.len()) {
            let (a, b) = crate::ban_kinh_luoi::doan_khop(d, j);
            let g = crate::ban_kinh_luoi::mau_doan(a, b)
                .flat_map(|p| vc.hinh.iter().map(move |h| kc_hinh(p, h).0))
                .fold(f32::INFINITY, f32::min);
            let r = (g - ho).max(0.0);
            if r < k.r_cham {
                k.r_cham = r;
                so += 1;
            }
        }
    }
    so
}
