//! Sửa sau kiểm đợt 3 (biên bản `kiem/bien_ban/DA-2.{2,5,6,7}.toml`):
//! - DA-2.6 (d): cờ chỉ-lắc ghi lúc THÊM khớp cầu; luật xoắn tuỳ chỉnh (UpperArm có `duoi`) → `tinh` = `nuong`.
//! - DA-2.5: `k_toi_da` của chuỗi chỉ cắt sau khớp cầu (bản lề không cắt) như Python `them_sua_khop(khop_cau=True)`.
//! - DA-2.7: `nuong_chuoi_kiem` báo lỗi khi xương chính không đứng đầu.
//! - DA-2.2: da Rust tính TỪ ĐẦU VÀO (không phải golden → golden) so golden.

mod chung_a;

use chung_a as c;
use xuong_kieu::kieu::{tu_the_khung, ChuyenDong, DQuat, DVec3, NhanVat, TuThe};
use xuong_phu::ban_le::BanLe;
use xuong_phu::chuoi::{ba_loai, nuong_chuoi_kiem, them_chuoi, tinh_ghi};
use xuong_phu::khop_cau::KhopCau;
use xuong_phu::khop_cau_tinh::KHOA_CHI_LAC;
use xuong_phu::kieu::{nuong, GhiPhu, LuatPhu, XuongPhu};
use xuong_phu::xoan::Xoan;
use xuong_vang::so::so_quat;

/// Chạy chuỗi với luật cho trước (ghi `ghi_chu` sau mỗi loại như `them_chuoi`).
fn chuoi_voi(nv: &NhanVat, buoc: &[(Box<dyn XuongPhu>, Option<Vec<LuatPhu>>)]) -> NhanVat {
    let mut cur = nv.clone();
    for (x, l) in buoc {
        let luat = l.clone().unwrap_or_else(|| x.luat_mac_dinh(&cur.khung));
        let (mut moi, ghi) = x.them(&cur, &luat).unwrap();
        let mut tat_ca = GhiPhu::doc_tu(&cur).unwrap();
        tat_ca.extend(ghi);
        GhiPhu::ghi_vao(&tat_ca, &mut moi);
        cur = moi;
    }
    cur
}

/// Lệch quaternion lớn nhất giữa `tinh_ghi` (1 khung) và `nuong` trên mọi khung của `cd`.
fn tinh_vs_nuong(nv: &NhanVat, np: &NhanVat, ghi: &[GhiPhu], cd: &ChuyenDong) -> f64 {
    let (ds, ra) = (ba_loai(), nuong(np, cd));
    let mut lq = 0.0f64;
    for f in 0..cd.so_khung {
        let (mut mong, mut tt) = (TuThe::default(), TuThe::default());
        tu_the_khung(np, &ra, f, &mut mong);
        tu_the_khung(nv, cd, f, &mut tt);
        tinh_ghi(&np.khung, ghi, &ds, &mut tt).unwrap();
        let r = |t: &TuThe| t.cuc_bo.iter().map(|x| x.r).collect::<Vec<_>>();
        lq = lq.max(so_quat("tinh", &r(&tt), &r(&mong), 1.0).lech_max);
    }
    lq
}

#[test]
fn chi_lac_luat_xoan_tuy_chinh() {
    let v = c::nap("phu_antonia");
    let nv = c::nv_goc(&v);
    let ten = |vrm: &str| nv.khung.xuong[nv.khung.vrm(vrm).unwrap()].ten.clone();
    let (ua, la) = (ten("leftUpperArm"), ten("leftLowerArm"));
    let mut lx = xuong_phu::luat::luat_xoan_mac_dinh(&nv.khung);
    lx.iter_mut().filter(|l| l.tren == ua).for_each(|l| l.duoi = Some(la.clone())); // xoắn tuỳ chỉnh: có `duoi`
    let buoc: Vec<(Box<dyn XuongPhu>, Option<Vec<LuatPhu>>)> = vec![
        (Box::new(Xoan::default()), Some(lx)), (Box::new(BanLe::default()), None), (Box::new(KhopCau::default()), None)];
    let np = chuoi_voi(&nv, &buoc);
    let ghi = GhiPhu::doc_tu(&np).unwrap();
    let co = |d: &str| ghi.iter().find(|g| g.loai == "khop_cau" && g.duoi.as_deref() == Some(d))
        .and_then(|g| g.bo_sung.get(KHOA_CHI_LAC).cloned());
    assert_eq!(co(&ua).as_deref(), Some("0"), "UpperArm có duoi → không chỉ-lắc");
    assert_eq!(co(&ten("rightUpperArm")).as_deref(), Some("1"), "luật mặc định → chỉ-lắc");
    // Tư thế: UpperArm trái lắc 0,6 rad quanh trục chéo rồi VẶN 0,9 rad quanh Y của nó.
    let mut cd = ChuyenDong::nghi(&nv.khung, 2, 30.0, "thu");
    let q = DQuat::from_axis_angle(DVec3::new(1.0, 0.0, 1.0).normalize(), 0.6) * DQuat::from_rotation_y(0.9);
    let iu = nv.khung.vi_tri(&ua).unwrap();
    let o = cd.o(1, iu);
    cd.xoay[o] = q.as_quat();
    let lq = tinh_vs_nuong(&nv, &np, &ghi, &cd);
    // Ghi cũ (bỏ cờ) → đoán theo khung → sai như biên bản DA-2.6 (d).
    let cu: Vec<GhiPhu> = ghi.iter().cloned().map(|mut g| { g.bo_sung.remove(KHOA_CHI_LAC); g }).collect();
    let lq_cu = tinh_vs_nuong(&nv, &np, &cu, &cd);
    println!("DO chi_lac: tinh vs nuong co co {lq:e}; ghi cu (doan) {lq_cu:e}");
    assert!(lq <= 1e-6, "tinh lệch nuong {lq:e}");
    assert!(lq_cu > 1e-2, "ca thử phải tái hiện lỗi cũ (lệch {lq_cu:e})");
}

#[test]
fn k_toi_da_chi_cat_sau_khop_cau() {
    let nv = c::nv_goc(&c::nap("phu_vai"));
    let ds: Vec<Box<dyn XuongPhu>> = vec![Box::new(Xoan::default()), Box::new(BanLe { k_toi_da: Some(4) }),
                                          Box::new(KhopCau { k_toi_da: Some(4) })];
    let a = them_chuoi(&nv, &ds).unwrap();
    let mong = chuoi_voi(&nv, &[(Box::new(Xoan::default()), None), (Box::new(BanLe::default()), None),
                                (Box::new(KhopCau { k_toi_da: Some(4) }), None)]);
    assert_eq!(a.da, mong.da, "bản lề không cắt khi còn khớp cầu sau");
    assert!(a.da.as_ref().unwrap().nhieu_nhat() <= 4);
    // Bản lề đứng cuối chuỗi thì vẫn cắt theo tham số của nó.
    let b = them_chuoi(&nv, &ds[..2]).unwrap();
    assert!(b.da.as_ref().unwrap().nhieu_nhat() <= 4);
}

#[test]
fn nuong_kiem_xuong_chinh_dau() {
    let v = c::nap("phu_vai");
    let nv = c::nv_goc(&v);
    let np = them_chuoi(&nv, &ba_loai()).unwrap();
    let cd = ChuyenDong::nghi(&nv.khung, 1, 30.0, "thu");
    assert!(nuong_chuoi_kiem(&np, &cd).is_ok());
    let thieu = ChuyenDong::nghi(&xuong_phu::chuoi::khung_goc(&np.khung, nv.khung.so_xuong() - 1), 1, 30.0, "t");
    assert!(nuong_chuoi_kiem(&np, &thieu).is_err(), "bộ gốc ngắn hơn số xương chính → lỗi");
}

/// DA-2.2: da Rust tính từ `vao.*` (cả chuỗi) so bộ ba golden `ra.da.*`. Ngưỡng 2e-6 như `tests/chuoi.rs`
/// (giả: ống/háng 6,6e-7, vai 1,73e-6; Rust trùng 0 với Python chạy đầu vào ép f32 — biên bản DA-2.5);
/// ngưỡng chính thức chờ phiên điều phối quyết.
#[test]
fn da_tinh_tu_dau_vao_so_golden() {
    for ca in ["phu_ong", "phu_vai", "phu_hang"] {
        let v = c::nap(ca);
        let nv = c::nv_goc(&v);
        let np = them_chuoi(&nv, &ba_loai()).unwrap();
        let da = np.da.as_ref().unwrap();
        let (lw, khac) = c::so_hang(&c::hang_da(da), &c::hang_vang(&v, nv.dinh.len()), None);
        println!("DO da tu dau vao {ca}: lech {lw:e}, khac tap {khac}, |Σw-1| {:e}", c::lech_tong(da));
        assert!(khac == 0 && lw <= 2e-6 && c::lech_tong(da) <= 1e-5, "{ca}: {lw:e} / {khac}");
    }
}
