//! Dữ liệu giả TẤT ĐỊNH cho mọi bảng: 60 thanh thân (6 nhóm, có "Chiều cao"), 52 núm ARKit, 8 kiểu tóc,
//! 12 món đồ (4 lớp), 5 clip, cây 20 xương, 10 nút gạt, tám bảng màu (`bang_mau`). Bản RỖNG của mỗi `Xem*` = `Default::default()`
//! (có sẵn `bo_cuc_rong()` gom tất cả).
use crate::kieu::*;
use crate::ngoai_hinh::{BangMau, OMau};
use std::sync::Arc;
use std::collections::{BTreeMap, BTreeSet};

/// 52 tên núm ARKit chuẩn (thứ tự bảng chữ cái như tài liệu Apple).
pub const ARKIT: [&str; 52] = [
    "browDownLeft", "browDownRight", "browInnerUp", "browOuterUpLeft", "browOuterUpRight", "cheekPuff",
    "cheekSquintLeft", "cheekSquintRight", "eyeBlinkLeft", "eyeBlinkRight", "eyeLookDownLeft", "eyeLookDownRight",
    "eyeLookInLeft", "eyeLookInRight", "eyeLookOutLeft", "eyeLookOutRight", "eyeLookUpLeft", "eyeLookUpRight",
    "eyeSquintLeft", "eyeSquintRight", "eyeWideLeft", "eyeWideRight", "jawForward", "jawLeft", "jawOpen", "jawRight",
    "mouthClose", "mouthDimpleLeft", "mouthDimpleRight", "mouthFrownLeft", "mouthFrownRight", "mouthFunnel",
    "mouthLeft", "mouthLowerDownLeft", "mouthLowerDownRight", "mouthPressLeft", "mouthPressRight", "mouthPucker",
    "mouthRight", "mouthRollLower", "mouthRollUpper", "mouthShrugLower", "mouthShrugUpper", "mouthSmileLeft",
    "mouthSmileRight", "mouthStretchLeft", "mouthStretchRight", "mouthUpperUpLeft", "mouthUpperUpRight",
    "noseSneerLeft", "noseSneerRight", "tongueOut",
];

/// 6 nhóm × 10 thanh thân.
const NHOM_THAN: [(&str, [&str; 10]); 6] = [
    ("Tổng thể", ["Chiều cao", "Cân nặng", "Cơ bắp", "Tuổi", "Tỉ lệ đầu", "Tỉ lệ chân", "Vai rộng", "Hông rộng", "Mỡ", "Dáng đứng"]),
    ("Đầu cổ", ["Cỡ đầu", "Dài cổ", "Cổ to", "Cằm", "Gò má", "Trán", "Tai", "Hàm rộng", "Sọ sau", "Cổ nghiêng"]),
    ("Thân trên", ["Ngực", "Eo", "Lưng", "Bụng", "Xương sườn", "Vai dày", "Lưng cong", "Ngực rộng", "Eo cao", "Bụng nhỏ"]),
    ("Tay", ["Dài tay", "Bắp tay", "Cẳng tay", "Cổ tay", "Bàn tay", "Ngón dài", "Vai tròn", "Khuỷu", "Tay thon", "Nách"]),
    ("Thân dưới", ["Mông", "Hông", "Đùi trong", "Xương chậu", "Bụng dưới", "Mông cao", "Hông thấp", "Háng", "Eo sau", "Mông rộng"]),
    ("Chân", ["Dài chân", "Đùi", "Bắp chân", "Đầu gối", "Mắt cá", "Bàn chân", "Ngón chân", "Chân thon", "Gót", "Cổ chân"]),
];

/// 20 xương kiểu VRM (tên, chỉ số cha), cha trước con.
const XUONG: [(&str, Option<usize>); 20] = [
    ("hips", None), ("spine", Some(0)), ("chest", Some(1)), ("upperChest", Some(2)), ("neck", Some(3)),
    ("head", Some(4)), ("leftShoulder", Some(3)), ("leftUpperArm", Some(6)), ("leftLowerArm", Some(7)),
    ("leftHand", Some(8)), ("rightShoulder", Some(3)), ("rightUpperArm", Some(10)), ("rightLowerArm", Some(11)),
    ("rightHand", Some(12)), ("leftUpperLeg", Some(0)), ("leftLowerLeg", Some(14)), ("leftFoot", Some(15)),
    ("rightUpperLeg", Some(0)), ("rightLowerLeg", Some(17)), ("rightFoot", Some(18)),
];

fn thanh(ten: &str, nhom: &str, min: f32, max: f32, mac_dinh: f32, gia_tri: f32) -> ThanhXem {
    ThanhXem { ten: ten.into(), nhom: nhom.into(), min, max, mac_dinh, gia_tri }
}

pub fn thong_tin() -> XemThongTin {
    XemThongTin {
        tep: "gia.glb".into(),
        trang_thai: "dữ liệu giả".into(),
        so_dinh: 36_030,
        so_tam: 70_000,
        so_xuong: XUONG.len(),
        so_nut_gat: 10,
        so_hoat_anh: 5,
        xuong_moi_dinh: 4,
        ms_gan_da: 0.9,
        so_buoc_lui: 3,
        so_buoc_toi: 2,
    }
}

pub fn goc_nhin() -> XemGocNhin {
    XemGocNhin { khung_day: false, hien_xuong: true, lech_phap_tuyen: None, tach: Default::default(), anh_sang: "deu".into(), ds_anh_sang: ds_anh_sang(), tham_so: Vec::new() }
}

/// Danh sách gói đèn giả (mã, tên) như ba gói mặc định của app.
pub fn ds_anh_sang() -> Vec<(String, String)> {
    [("deu", "Đều"), ("mot_den", "1 đèn"), ("hai_den", "2 đèn")].map(|(m, t)| (m.to_string(), t.to_string())).to_vec()
}

/// 10 nút gạt; nút chẵn chỉnh tay.
pub fn nut_gat() -> XemNutGat {
    let nut = (0..10)
        .map(|k| NutGatXem { ten: format!("nut_gat_{k:02}"), gia_tri: k as f32 / 10.0, tay: (k % 2 == 0).then_some(0.5) })
        .collect();
    XemNutGat { nut }
}

pub fn cay_xuong() -> XemCayXuong {
    let xuong =
        XUONG.iter().map(|&(ten, cha)| XuongXem { ten: ten.into(), cha, xoay_tay: Quat::IDENTITY }).collect();
    XemCayXuong { xuong, chon: Some(5) }
}

/// 60 thanh thân; "Chiều cao" là thanh đầu, min −1, max 1.
pub fn tao_than() -> XemTaoThan {
    let mut v = Vec::with_capacity(60);
    for (i, (nhom, ten)) in NHOM_THAN.iter().enumerate() {
        for (k, t) in ten.iter().enumerate() {
            v.push(thanh(t, nhom, -1.0, 1.0, 0.0, ((i * 10 + k) % 7) as f32 * 0.1 - 0.3));
        }
    }
    XemTaoThan { thanh: v, bang_mau: Arc::new(bang_mau()), ..Default::default() }
}

fn o(ds: &[(&str, [f32; 3])]) -> Vec<OMau> {
    ds.iter().map(|&(t, c)| (t.to_string(), c)).collect()
}

/// Tám bảng màu giả = đúng tám gói nhúng `mau/<mã>` của app (tên, RGB, thứ tự).
pub fn bang_mau() -> BangMau {
    BangMau {
        da: o(&[
            ("Rất sáng", [0.78, 0.53, 0.42]),
            ("Sáng", [0.66, 0.40, 0.29]),
            ("Vừa", [0.52, 0.29, 0.19]),
            ("Bánh mật", [0.35, 0.18, 0.105]),
            ("Nâu", [0.18, 0.085, 0.048]),
            ("Nâu đậm", [0.085, 0.039, 0.024]),
        ]),
        mat: o(&[
            ("Nâu đậm", [0.055, 0.025, 0.012]),
            ("Nâu hạt dẻ", [0.125, 0.056, 0.022]),
            ("Xanh dương", [0.085, 0.165, 0.28]),
            ("Xanh lá", [0.10, 0.15, 0.066]),
            ("Xám", [0.19, 0.22, 0.24]),
        ]),
        may: o(&[("Đen", [0.012, 0.010, 0.009]), ("Nâu đen", [0.035, 0.021, 0.014]), ("Nâu", [0.10, 0.055, 0.03]), ("Vàng sẫm", [0.24, 0.15, 0.07])]),
        moi: o(&[("Hồng nhạt", [0.60, 0.24, 0.23]), ("Hồng đào", [0.62, 0.17, 0.14]), ("Đỏ", [0.48, 0.035, 0.04]), ("Nâu đất", [0.30, 0.10, 0.075])]),
        mong: o(&[("Hồng", [0.70, 0.30, 0.32]), ("Đỏ", [0.45, 0.02, 0.03]), ("Trắng", [0.80, 0.77, 0.74]), ("Đen", [0.02, 0.02, 0.022])]),
        nguc: o(&[("Hồng nhạt", [0.52, 0.26, 0.22]), ("Hồng nâu", [0.40, 0.17, 0.13]), ("Nâu", [0.26, 0.11, 0.075]), ("Nâu đậm", [0.13, 0.055, 0.04])]),
        toc: o(&[
            ("Đen", [0.012, 0.010, 0.010]),
            ("Nâu đậm", [0.045, 0.026, 0.016]),
            ("Nâu hạt dẻ", [0.13, 0.055, 0.028]),
            ("Vàng", [0.48, 0.30, 0.13]),
            ("Đỏ", [0.27, 0.05, 0.022]),
            ("Bạch kim", [0.72, 0.66, 0.55]),
        ]),
        do_lot: o(&[
            ("Trắng", [0.80, 0.78, 0.75]),
            ("Đen", [0.02, 0.02, 0.025]),
            ("Hồng", [0.80, 0.30, 0.42]),
            ("Đỏ", [0.55, 0.03, 0.05]),
            ("Xanh dương", [0.06, 0.16, 0.55]),
            ("Xanh lá", [0.05, 0.40, 0.18]),
            ("Tím", [0.30, 0.10, 0.50]),
            ("Be", [0.70, 0.52, 0.40]),
        ]),
    }
}

/// 52 núm ARKit (0..1) + 12 thanh hình mặt theo 4 vùng.
pub fn tao_mat() -> XemTaoMat {
    let num = ARKIT.iter().enumerate().map(|(k, t)| thanh(t, "ARKit", 0.0, 1.0, 0.0, (k % 5) as f32 * 0.1)).collect();
    let mut hinh = Vec::new();
    for vung in ["Mắt", "Mũi", "Miệng", "Cằm"] {
        for p in ["rộng", "cao", "sâu"] {
            hinh.push(thanh(&format!("{vung} {p}"), vung, -1.0, 1.0, 0.0, 0.0));
        }
    }
    XemTaoMat { num, hinh }
}

/// 8 kiểu tóc; kiểu 0 có ảnh nhỏ 4×4.
pub fn chon_toc() -> XemChonToc {
    let kieu = (0..8)
        .map(|k| KieuTocXem {
            id: format!("toc_{k}"),
            ten: format!("Tóc {k}"),
            anh_nho: (k == 0).then(|| AnhRgba8 { rong: 4, cao: 4, dl: vec![200; 64], srgb: true }),
        })
        .collect();
    XemChonToc { kieu, dang_chon: Some("toc_1".into()), tham_so: Vec::new(), nang_mm: 0.0 }
}

/// 12 món đồ thuộc 4 lớp (trong, ngoài, giày, phụ kiện); món 0 (trong) và 5 (ngoài) đang mặc.
pub fn chon_do() -> XemChonDo {
    let lop = ["trong", "ngoai", "giay", "phu_kien"];
    let mon = (0..12)
        .map(|k| MonDoXem { id: format!("do_{k:02}"), ten: format!("Đồ {k}"), lop: lop[k % 4].into(), dang_mac: k == 0 || k == 5 })
        .collect();
    XemChonDo { mon }
}

/// 5 clip.
pub fn chuyen_dong() -> XemChuyenDong {
    let ten = [("di_bo", 1.2), ("tho", 4.0), ("dung_nghi", 6.0), ("chay", 0.8), ("ngoi", 2.5)];
    let clip = ten.iter().map(|&(t, d)| ClipXem { ten: t.into(), dai: d }).collect();
    XemChuyenDong { clip, dang_chon: Some("di_bo".into()), giay: 0.3, dang_phat: true, toc_do: 1.0 }
}

pub fn dong_thoi_gian() -> XemDongThoiGian {
    XemDongThoiGian { dai: 1.2, giay: 0.3, fps: 30.0, dang_phat: true, khoa: vec![0.0, 0.4, 0.8, 1.2], lap: Some((0.0, 1.2)) }
}

/// 5 mẫu, mỗi loại một mẫu.
pub fn thu_vien() -> XemThuVien {
    let than: BTreeMap<String, f32> = [("Chiều cao".to_string(), 0.5)].into();
    let mau = vec![
        mau("mau_than", "than", DuAnTomTat { than: Some(than), ..Default::default() }),
        mau("mau_mat", "mat", DuAnTomTat { mat: Some([("jawOpen".to_string(), 0.3)].into()), ..Default::default() }),
        mau("mau_toc", "toc", DuAnTomTat { toc: Some(Some("toc_3".into())), ..Default::default() }),
        mau("mau_do", "do", DuAnTomTat { do_mac: Some(BTreeSet::from(["do_01".to_string()])), ..Default::default() }),
        mau("mau_dong", "dong", DuAnTomTat { clip: Some(Some("chay".into())), ..Default::default() }),
    ];
    XemThuVien { mau, hien_tai: DuAnTomTat { toc: Some(Some("toc_1".into())), ..Default::default() } }
}

fn mau(id: &str, loai: &str, noi_dung: DuAnTomTat) -> MauXem {
    MauXem { id: id.into(), ten: id.into(), loai: loai.into(), anh_nho: None, noi_dung }
}

pub fn bao_loi() -> XemBaoLoi {
    let loi = vec![
        DongLoi { tang: Some(TangId::Da), noi_dung: "tầng giả panic".into(), lan: 3 },
        DongLoi { tang: None, noi_dung: "không mở được tệp gia.xuong.json".into(), lan: 1 },
    ];
    XemBaoLoi { loi }
}

/// Dữ liệu giả của MỌI bảng gom lại.
pub fn bo_cuc() -> XemBoCuc {
    XemBoCuc {
        de_dung: Default::default(),
        thong_tin: thong_tin(),
        goc_nhin: goc_nhin(),
        cai_dat: XemCaiDat::default(),
        nut_gat: nut_gat(),
        cay_xuong: cay_xuong(),
        tao_than: tao_than(),
        tao_mat: tao_mat(),
        chon_toc: chon_toc(),
        chon_do: chon_do(),
        do_lot: Default::default(),
        chuyen_dong: chuyen_dong(),
        dong_thoi_gian: dong_thoi_gian(),
        thu_vien: thu_vien(),
        bao_loi: bao_loi(),
        cong_cu: XemCongCu::default(),
    }
}

/// Bản rỗng của mọi bảng.
pub fn bo_cuc_rong() -> XemBoCuc {
    XemBoCuc::default()
}

/// Bốn tham số gói giả (chưa dùng trong `bo_cuc()`): số nguyên, số có bước (đang ghi đè), bật-tắt.
pub fn tham_so() -> Vec<ThamSoXem> {
    let so = |min, max, buoc, nguyen| KieuThamSoXem::So { min, max, buoc, nguyen };
    let ts = |khoa: &str, ten: &str, kieu, mac_dinh, gia_tri| ThamSoXem { khoa: khoa.into(), ten: ten.into(), kieu, mac_dinh, gia_tri };
    vec![
        ts("toc/toc_1/so_lon", "Số lọn", so(4.0, 64.0, None, true), 24.0, None),
        ts("toc/toc_1/phong", "Độ phồng", so(0.0, 2.0, Some(0.05), false), 1.0, None),
        ts("toc/toc_1/y_ngon", "Ngọn tóc cao thấp", so(-1.0, 1.0, None, false), 0.0, Some(0.35)),
        ts("anh_sang/mot_den/den.0.bong", "Đổ bóng", KieuThamSoXem::BatTat, 1.0, None),
    ]
}

/// Ba công cụ giả (chưa dùng trong `bo_cuc()`): không tham số + ra lưới, có tham số mặc định, có tham số bắt buộc rỗng.
pub fn cong_cu() -> XemCongCu {
    let cc = |dung: &str, mo_ta: &str, tham_so: &[(&str, &str)], ra_luoi| CongCuXem {
        dung: dung.into(),
        mo_ta: mo_ta.into(),
        tham_so: tham_so.iter().map(|&(t, m)| (t.to_string(), m.to_string())).collect(),
        ra_luoi,
    };
    let ds = vec![
        cc("lam_min.chay", "Làm mịn lưới", &[], true),
        cc("do_dac.do", "Đo số đo cơ thể", &[("don_vi", "cm")], false),
        cc("doi_ten.xuong", "Đổi tên xương theo bảng", &[("bang", "")], false),
    ];
    XemCongCu { ds, dang_chay: None, ket_qua: None }
}
